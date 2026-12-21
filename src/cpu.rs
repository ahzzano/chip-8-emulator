use crate::cpu::instructions::{DecodeError, Instruction};

pub mod decoder;
pub mod instructions;

/// CHIP-8 programs are loaded at 0x200.
const PROGRAM_START: u16 = 0x200;

pub const MEMORY_SIZE: usize = 4096;
pub const DISPLAY_WIDTH: usize = 64;
pub const DISPLAY_HEIGHT: usize = 32;

#[derive(Debug)]
pub enum CPUError {
    DivisionByZero,
    StackUnderflow,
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
    pub memory: [u8; MEMORY_SIZE],
    /// Row-major, `true` = pixel on.
    pub display: [[bool; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
}

/// Mutable view of the CPU's state, handed to instructions.
pub struct Context<'a> {
    pub state: &'a mut CPUState,
}

pub struct CPU {
    #[allow(dead_code)] // not used until decoding is wired in
    decoder: decoder::Decoder,
    state: CPUState,
}

impl CPU {
    pub fn new() -> Self {
        Self {
            decoder: decoder::Decoder::default(),
            state: CPUState {
                stack: Vec::new(),
                pc: PROGRAM_START,
                i: 0,
                v: [0; 16],
                memory: [0; MEMORY_SIZE],
                display: [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
            },
        }
    }

    /// Borrows the CPU's state; the CPU is usable again once the Context is dropped.
    pub fn context(&mut self) -> Context<'_> {
        Context {
            state: &mut self.state,
        }
    }

    pub fn fetch(&self) -> u16 {
        let high = self.state.memory[self.state.pc as usize];
        let low = self.state.memory[(self.state.pc + 1) as usize];

        u16::from_le_bytes([low, high])
    }

    pub fn decode(&self, value: u16) -> Result<Box<dyn Instruction>, DecodeError> {
        self.decoder.decode(value)
    }

    pub fn execute(&mut self, instruction: Box<dyn Instruction>) -> Result<(), CPUError> {
        instruction.execute(&mut self.context())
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
