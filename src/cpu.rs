use crate::cpu::instructions::{DecodeError, Instruction};

pub mod decoder;
pub mod instructions;

/// CHIP-8 programs are loaded at 0x200.
const PROGRAM_START: u16 = 0x200;

/// Built-in hex digit sprites (0-F), 5 bytes each, stored at `FONT_START`.
pub const FONT_START: usize = 0x50;
pub const FONT_GLYPH_SIZE: usize = 5;
const FONT: [u8; 16 * FONT_GLYPH_SIZE] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

fn clock_seed() -> u32 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    nanos | 1
}

pub const MEMORY_SIZE: usize = 4096;
pub const DISPLAY_WIDTH: usize = 64;
pub const DISPLAY_HEIGHT: usize = 32;

#[derive(Debug)]
pub enum CPUError {
    DivisionByZero,
    StackUnderflow,
    DecoderError(DecodeError),
    PCOutOfBounds,
    MemoryOutOfBounds,
    LoadError,
}

pub enum CPUTimer {
    SoundTimer,
    DelayTimer,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnknownRegisterError(pub u8);

#[derive(Clone, Copy)]
pub struct CPURegister(u8);
impl CPURegister {
    pub fn new(value: u8) -> Result<Self, UnknownRegisterError> {
        if value > 0xF {
            Err(UnknownRegisterError(value))
        } else {
            Ok(Self(value))
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

pub struct CPUState {
    pub stack: Vec<u16>,
    pub pc: u16,
    pub i: u16,
    pub v: [u8; 16],
    pub blocked: bool,
    pub memory: [u8; MEMORY_SIZE],
    pub delay_timer: u8,
    pub sound_timer: u8,
    /// xorshift32 state for CXNN; must never be 0.
    pub rng: u32,
    /// Row-major, `true` = pixel on.
    pub display: [[bool; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
}

/// Mutable view of the CPU's state, handed to instructions.
pub struct Context<'a> {
    pub state: &'a mut CPUState,
    pub keypad_state: &'a [bool; 16],
}

impl<'a> Context<'a> {
    pub fn with_keypad_state(&mut self, keypad: &'a [bool; 16]) -> &mut Self {
        self.keypad_state = keypad;
        self
    }
}

pub struct CPU {
    #[allow(dead_code)] // not used until decoding is wired in
    decoder: decoder::Decoder,
    state: CPUState,
}

impl CPU {
    pub fn new() -> Self {
        let mut memory = [0; MEMORY_SIZE];
        memory[FONT_START..FONT_START + FONT.len()].copy_from_slice(&FONT);
        Self {
            decoder: decoder::Decoder::default(),
            state: CPUState {
                stack: Vec::new(),
                pc: PROGRAM_START,
                blocked: false,
                i: 0,
                v: [0; 16],
                delay_timer: 0,
                sound_timer: 0,
                rng: clock_seed(),
                memory,
                display: [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
            },
        }
    }

    /// Borrows the CPU's state; the CPU is usable again once the Context is dropped.
    pub fn context<'a>(&'a mut self) -> Context<'a> {
        Context {
            state: &mut self.state,
            keypad_state: &[false; 16],
        }
    }

    /// Read-only view of the CPU's state, for presentation.
    pub fn state(&self) -> &CPUState {
        &self.state
    }

    fn fetch(&self) -> Result<u16, CPUError> {
        if self.state.pc as usize + 2 > MEMORY_SIZE {
            return Err(CPUError::PCOutOfBounds);
        }

        let high = self.state.memory[self.state.pc as usize];
        let low = self.state.memory[(self.state.pc + 1) as usize];

        Ok(u16::from_le_bytes([low, high]))
    }

    pub fn load_program(&mut self, file: &[u8]) -> Result<(), CPUError> {
        let n = PROGRAM_START as usize;
        self.state.memory[n..n + file.len()].copy_from_slice(file);
        Ok(())
    }

    fn decode(&self, value: u16) -> Result<Box<dyn Instruction>, DecodeError> {
        self.decoder.decode(value)
    }

    fn execute(
        &mut self,
        instruction: Box<dyn Instruction>,
        keypad: &[bool; 16],
    ) -> Result<(), CPUError> {
        instruction.execute(self.context().with_keypad_state(keypad))
    }

    pub fn step(&mut self, keypad: &[bool; 16]) -> Result<(), CPUError> {
        let op = self.fetch()?;
        self.state.pc += 2;
        let instruction = self.decode(op)?;
        self.execute(instruction, keypad)
    }

    pub fn tick_timers(&mut self) -> Result<(), CPUError> {
        self.state.delay_timer = self.state.delay_timer.saturating_sub(1);
        self.state.sound_timer = self.state.sound_timer.saturating_sub(1);
        Ok(())
    }
}

impl Default for CPU {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CYCLES_PER_TICK, run_frame};

    /// `7001` (V0 += 1) filling memory from the program start, so every step is
    /// valid and observable whether or not PC advances.
    fn cpu_with_add_program() -> CPU {
        let mut cpu = CPU::new();
        for addr in (PROGRAM_START as usize..PROGRAM_START as usize + 64).step_by(2) {
            cpu.state.memory[addr] = 0x70;
            cpu.state.memory[addr + 1] = 0x01;
        }
        cpu
    }

    #[test]
    fn new_cpu_timers_start_at_zero() {
        let cpu = CPU::new();
        assert_eq!((cpu.state.delay_timer, cpu.state.sound_timer), (0, 0));
    }

    #[test]
    fn step_advances_pc_by_two() {
        let mut cpu = cpu_with_add_program();
        cpu.step(&[false; 16]).expect("step runs");
        assert_eq!(cpu.state.pc, PROGRAM_START + 2);
    }

    #[test]
    fn step_jump_overrides_pc_advance() {
        let mut cpu = CPU::new();
        cpu.state.memory[PROGRAM_START as usize] = 0x13; // 1300: jump to 0x300
        cpu.state.memory[PROGRAM_START as usize + 1] = 0x00;
        cpu.step(&[false; 16]).expect("step runs");
        assert_eq!(cpu.state.pc, 0x300);
    }

    #[test]
    fn step_call_pushes_next_instruction_address() {
        let mut cpu = CPU::new();
        cpu.state.memory[PROGRAM_START as usize] = 0x23; // 2300: call 0x300
        cpu.state.memory[PROGRAM_START as usize + 1] = 0x00;
        cpu.step(&[false; 16]).expect("step runs");
        assert_eq!(cpu.state.stack, vec![PROGRAM_START + 2]);
    }

    #[test]
    fn frame_decrements_timers_once() {
        let mut cpu = cpu_with_add_program();
        cpu.state.delay_timer = 5;
        cpu.state.sound_timer = 9;
        run_frame(&mut cpu).expect("frame runs");
        assert_eq!((cpu.state.delay_timer, cpu.state.sound_timer), (4, 8));
    }

    #[test]
    fn timers_stop_at_zero() {
        let mut cpu = cpu_with_add_program();
        cpu.state.delay_timer = 0;
        cpu.state.sound_timer = 0;
        run_frame(&mut cpu).expect("frame runs");
        assert_eq!((cpu.state.delay_timer, cpu.state.sound_timer), (0, 0));
    }

    #[test]
    fn timers_are_independent() {
        let mut cpu = cpu_with_add_program();
        cpu.state.delay_timer = 3;
        cpu.state.sound_timer = 1;
        run_frame(&mut cpu).expect("frame runs");
        run_frame(&mut cpu).expect("frame runs");
        assert_eq!((cpu.state.delay_timer, cpu.state.sound_timer), (1, 0));
    }

    #[test]
    fn frame_runs_exactly_cycles_per_tick_steps() {
        let mut cpu = cpu_with_add_program();
        run_frame(&mut cpu).expect("frame runs");
        assert_eq!(cpu.state.v[0] as u32, CYCLES_PER_TICK);
    }

    #[test]
    fn frame_error_propagates_and_skips_timer_tick() {
        let mut cpu = CPU::new();
        let pc = cpu.state.pc as usize;
        cpu.state.memory[pc..pc + 2].copy_from_slice(&[0xFF, 0xFF]); // 0xFFFF is not a valid opcode
        cpu.state.delay_timer = 5;
        cpu.state.sound_timer = 5;
        assert!(run_frame(&mut cpu).is_err());
        assert_eq!((cpu.state.delay_timer, cpu.state.sound_timer), (5, 5));
    }

    #[test]
    fn context_mutates_cpu_state() {
        let mut cpu = CPU::new();
        {
            let ctx = cpu.context();
            ctx.state.stack.push(0x300);
            ctx.state.i = 0x123;
            ctx.state.v[0xF] = 7;
        }
        assert_eq!(cpu.state.stack, vec![0x300]);
        assert_eq!(cpu.state.pc, PROGRAM_START);
        assert_eq!(cpu.state.i, 0x123);
        assert_eq!(cpu.state.v[0xF], 7);
    }
}
