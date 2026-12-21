use std::ops::Add;

use crate::{
    cpu::{self, CPUError, CPURegister, CPUTimer, DISPLAY_HEIGHT, DISPLAY_WIDTH},
    types::Bitmap8,
};

#[derive(Debug)]
pub enum DecodeError {
    UnknownOpcode(u16),
}

impl From<DecodeError> for CPUError {
    fn from(e: DecodeError) -> Self {
        CPUError::DecoderError(e)
    }
}

// Chip 8
pub trait Instruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError>;
}

pub trait Decodable: Instruction + TryFrom<u16, Error = DecodeError> {}
impl<T: Instruction + TryFrom<u16, Error = DecodeError>> Decodable for T {}

pub type DecodeFn = fn(u16) -> Result<Box<dyn Instruction>, DecodeError>;
pub fn decode_as<I: Decodable + 'static>(op: u16) -> Result<Box<dyn Instruction>, DecodeError> {
    Ok(Box::new(I::try_from(op)?))
}

// Instructions
pub struct ClearScreenInstruction;
pub struct SetInstruction {
    register: CPURegister,
    value: u8,
}
pub struct AddInstruction {
    register: CPURegister,
    value: u8,
}
pub struct SetIndexInstruction {
    value: u16,
}

pub struct DrawInstruction {
    x_register: CPURegister,
    y_register: CPURegister,
    rows: u8,
}

pub struct JumpInstruction {
    new_pc: u16,
}

pub struct SubroutineInstruction {
    new_pc: u16,
}

pub struct ReturnInstruction;

pub struct SetTimerInstruction {
    timer: CPUTimer,
    value: CPURegister,
}

pub struct SetRegisterFromDelayInstruction {
    target: CPURegister,
}

// Instruction Implementations
impl Instruction for ClearScreenInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.display = [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT];
        Ok(())
    }
}

// FX07 => Set VX to Delay Timer
impl Instruction for SetRegisterFromDelayInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.v[self.target.get() as usize] = ctx.state.delay_timer;
        Ok(())
    }
}

// FX15 (FX18) => Set Delay (Sound) Timer to VX
impl Instruction for SetTimerInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        match self.timer {
            CPUTimer::SoundTimer => {
                ctx.state.sound_timer = ctx.state.v[self.value.get() as usize];
                Ok(())
            }
            CPUTimer::DelayTimer => {
                ctx.state.delay_timer = ctx.state.v[self.value.get() as usize];
                Ok(())
            }
        }
    }
}

// 2NNN => Push PC to Stack; PC = NNN;
impl Instruction for SubroutineInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.stack.push(ctx.state.pc);
        ctx.state.pc = self.new_pc;
        Ok(())
    }
}

// 00EE => Pop PC from Stack; PC = popped
impl Instruction for ReturnInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let popped = ctx.state.stack.pop();
        if let Some(v) = popped {
            ctx.state.pc = v;
            Ok(())
        } else {
            Err(CPUError::StackUnderflow)
        }
    }
}

// 1NNN = PC = NNN
impl Instruction for JumpInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.pc = self.new_pc;
        Ok(())
    }
}

// 6XNN: Vx = NN
impl Instruction for SetInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.v[self.register.get() as usize] = self.value;
        Ok(())
    }
}

// 7XNN: Vx += NN (wraps, VF untouched)
impl Instruction for AddInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let vx = &mut ctx.state.v[self.register.get() as usize];
        *vx = vx.wrapping_add(self.value);
        Ok(())
    }
}

// ANNN: I = NNN
impl Instruction for SetIndexInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.i = self.value;
        Ok(())
    }
}

impl Instruction for DrawInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let x = ctx.state.v[self.x_register.get() as usize] & 63;
        let y = ctx.state.v[self.y_register.get() as usize] & 31;
        ctx.state.v[0xF] = 0;

        let i = ctx.state.i;

        if self.rows == 0 {
            return Ok(());
        }

        for row in 0..self.rows {
            let sprite_loc = ctx.state.memory[(i + row as u16) as usize];
            let bitmap = Bitmap8::from(sprite_loc);

            for (idx, value) in bitmap.into_iter().enumerate() {
                let px = x.add(idx as u8) as usize;
                let py = y.add(row) as usize;

                if px >= 64 || py >= 32 {
                    continue;
                }

                let curr_value = &mut ctx.state.display[py][px];

                if *curr_value && value {
                    ctx.state.v[0xF] = 1;
                }

                *curr_value ^= value;

                if x.add(idx as u8) == 64 {
                    break;
                }
            }
            if y.add(row) == 32 {
                break;
            }
        }

        Ok(())
    }
}

impl TryFrom<u16> for ClearScreenInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value == 0x00E0 {
            Ok(ClearScreenInstruction)
        } else {
            Err(DecodeError::UnknownOpcode(value))
        }
    }
}

impl TryFrom<u16> for SetInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0x6000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        // The nibble is always <= 0xF, so this map_err is only a safety net.
        let register = CPURegister::new(((value >> 8) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        Ok(SetInstruction {
            register,
            value: (value & 0xFF) as u8,
        })
    }
}

impl TryFrom<u16> for AddInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0x7000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        let register = CPURegister::new(((value >> 8) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        Ok(AddInstruction {
            register,
            value: (value & 0xFF) as u8,
        })
    }
}

impl TryFrom<u16> for SetIndexInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0xA000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        Ok(SetIndexInstruction {
            value: value & 0x0FFF,
        })
    }
}

impl TryFrom<u16> for JumpInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0x1000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        Ok(JumpInstruction {
            new_pc: value & 0x0FFF,
        })
    }
}

impl TryFrom<u16> for SubroutineInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0x2000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        Ok(SubroutineInstruction {
            new_pc: value & 0x0FFF,
        })
    }
}

impl TryFrom<u16> for ReturnInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value == 0x00EE {
            Ok(ReturnInstruction)
        } else {
            Err(DecodeError::UnknownOpcode(value))
        }
    }
}

// DXYN: draw N rows of the sprite at I to (Vx, Vy)
impl TryFrom<u16> for DrawInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0xD000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        let x_register = CPURegister::new(((value >> 8) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        let y_register = CPURegister::new(((value >> 4) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        Ok(DrawInstruction {
            x_register,
            y_register,
            rows: (value & 0xF) as u8,
        })
    }
}

// FX15 / FX18: set delay / sound timer from VX
impl TryFrom<u16> for SetTimerInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let timer = match value & 0xF0FF {
            0xF015 => CPUTimer::DelayTimer,
            0xF018 => CPUTimer::SoundTimer,
            _ => return Err(DecodeError::UnknownOpcode(value)),
        };
        let register = CPURegister::new(((value >> 8) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        Ok(SetTimerInstruction {
            timer,
            value: register,
        })
    }
}

// FX07: VX = delay timer
impl TryFrom<u16> for SetRegisterFromDelayInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF0FF != 0xF007 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        let target = CPURegister::new(((value >> 8) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        Ok(SetRegisterFromDelayInstruction { target })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_screen_decodes_and_clears() {
        let clear = ClearScreenInstruction::try_from(0x00E0).unwrap();
        assert!(ClearScreenInstruction::try_from(0x00EE).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.display[31][63] = true;
        clear.execute(&mut cpu.context()).unwrap();
        assert!(cpu.context().state.display.iter().flatten().all(|&p| !p));
    }

    #[test]
    fn set_instruction_writes_register() {
        let mut cpu = cpu::CPU::new();
        let set = SetInstruction {
            register: CPURegister::new(0xA).unwrap(),
            value: 0x42,
        };
        set.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.v[0xA], 0x42);
    }

    #[test]
    fn set_instruction_decodes_6xnn() {
        let set = SetInstruction::try_from(0x6A42).unwrap();
        assert_eq!(set.register.get(), 0xA);
        assert_eq!(set.value, 0x42);
        assert!(SetInstruction::try_from(0x7A42).is_err());
    }

    #[test]
    fn add_instruction_decodes_and_wraps() {
        let add = AddInstruction::try_from(0x7B02).unwrap();
        assert_eq!(add.register.get(), 0xB);
        assert_eq!(add.value, 0x02);
        assert!(AddInstruction::try_from(0x6B02).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0xB] = 0xFF;
        add.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.v[0xB], 0x01);
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn set_index_decodes_and_executes() {
        let set = SetIndexInstruction::try_from(0xA123).unwrap();
        assert_eq!(set.value, 0x123);
        assert!(SetIndexInstruction::try_from(0xB123).is_err());

        let mut cpu = cpu::CPU::new();
        set.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.i, 0x123);
    }

    // --- DXYN (draw) ---------------------------------------------------

    const SPRITE_ADDR: u16 = 0x300;

    /// Loads `sprite` into memory at I, puts (vx, vy) in V1/V2 and runs DXYN with V1, V2.
    fn draw(cpu: &mut cpu::CPU, vx: u8, vy: u8, sprite: &[u8]) {
        let state = &mut *cpu.context().state;
        state.i = SPRITE_ADDR;
        state.v[1] = vx;
        state.v[2] = vy;
        for (offset, byte) in sprite.iter().enumerate() {
            state.memory[SPRITE_ADDR as usize + offset] = *byte;
        }
        let draw = DrawInstruction {
            x_register: CPURegister::new(1).unwrap(),
            y_register: CPURegister::new(2).unwrap(),
            rows: sprite.len() as u8,
        };
        draw.execute(&mut cpu.context()).unwrap();
    }

    fn lit_pixels(cpu: &mut cpu::CPU) -> Vec<(usize, usize)> {
        let display = cpu.context().state.display;
        let mut lit = Vec::new();
        for (y, row) in display.iter().enumerate() {
            for (x, &on) in row.iter().enumerate() {
                if on {
                    lit.push((x, y));
                }
            }
        }
        lit
    }

    #[test]
    fn draw_happy_path_draws_sprite_at_position() {
        let mut cpu = cpu::CPU::new();
        // XXXX
        // X..X
        draw(&mut cpu, 4, 2, &[0b1111_0000, 0b1001_0000]);

        assert_eq!(
            lit_pixels(&mut cpu),
            vec![(4, 2), (5, 2), (6, 2), (7, 2), (4, 3), (7, 3)]
        );
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_does_not_modify_vx_vy_or_i() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 4, 2, &[0xFF]);
        let state = cpu.context().state;
        assert_eq!((state.v[1], state.v[2], state.i), (4, 2, SPRITE_ADDR));
    }

    #[test]
    fn draw_same_sprite_twice_erases_it_and_sets_vf() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 10, 5, &[0b1010_1010]);
        draw(&mut cpu, 10, 5, &[0b1010_1010]);

        assert!(lit_pixels(&mut cpu).is_empty());
        assert_eq!(cpu.context().state.v[0xF], 1);
    }

    #[test]
    fn draw_xors_over_existing_pixels_without_collision() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 0, 0, &[0b1000_0000]);
        draw(&mut cpu, 0, 0, &[0b0100_0000]);

        assert_eq!(lit_pixels(&mut cpu), vec![(0, 0), (1, 0)]);
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_resets_vf_when_there_is_no_collision() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0xF] = 1;
        draw(&mut cpu, 0, 0, &[0xFF]);
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_with_zero_rows_does_nothing() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 0, 0, &[]);
        assert!(lit_pixels(&mut cpu).is_empty());
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_start_position_wraps_modulo_screen_size() {
        let mut cpu = cpu::CPU::new();
        // x = 64 + 3 -> 3, y = 32 + 1 -> 1
        draw(&mut cpu, 64 + 3, 32 + 1, &[0b1000_0000]);
        assert_eq!(lit_pixels(&mut cpu), vec![(3, 1)]);
    }

    #[test]
    fn draw_clips_at_right_edge_instead_of_wrapping() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 60, 0, &[0xFF]);

        assert_eq!(
            lit_pixels(&mut cpu),
            vec![(60, 0), (61, 0), (62, 0), (63, 0)]
        );
    }

    #[test]
    fn draw_clips_at_bottom_edge_instead_of_wrapping() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 0, 30, &[0b1000_0000; 4]);

        assert_eq!(lit_pixels(&mut cpu), vec![(0, 30), (0, 31)]);
    }

    #[test]
    fn draw_clips_at_bottom_right_corner() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 63, 31, &[0xFF, 0xFF]);

        assert_eq!(lit_pixels(&mut cpu), vec![(63, 31)]);
    }

    #[test]
    fn draw_clipped_pixels_do_not_count_as_collisions() {
        let mut cpu = cpu::CPU::new();
        // Pixel (0, 0) is lit; a sprite hanging off the right edge must not "hit" it.
        draw(&mut cpu, 0, 0, &[0b1000_0000]);
        draw(&mut cpu, 62, 10, &[0xFF]);
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_decodes_dxyn() {
        let draw = DrawInstruction::try_from(0xD1A5).unwrap();
        assert_eq!(draw.x_register.get(), 0x1);
        assert_eq!(draw.y_register.get(), 0xA);
        assert_eq!(draw.rows, 5);
        assert!(DrawInstruction::try_from(0xC1A5).is_err());
    }

    #[test]
    fn jump_decodes_and_sets_pc() {
        let jump = JumpInstruction::try_from(0x1234).unwrap();
        assert_eq!(jump.new_pc, 0x234);
        assert!(JumpInstruction::try_from(0x2234).is_err());

        let mut cpu = cpu::CPU::new();
        jump.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.pc, 0x234);
    }

    #[test]
    fn subroutine_decodes_and_pushes_return_address() {
        let call = SubroutineInstruction::try_from(0x2456).unwrap();
        assert_eq!(call.new_pc, 0x456);
        assert!(SubroutineInstruction::try_from(0x1456).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.pc = 0x202;
        call.execute(&mut cpu.context()).unwrap();
        let state = cpu.context().state;
        assert_eq!(state.pc, 0x456);
        assert_eq!(state.stack, vec![0x202]);
    }

    #[test]
    fn return_decodes_and_pops_pc() {
        let ret = ReturnInstruction::try_from(0x00EE).unwrap();
        assert!(ReturnInstruction::try_from(0x00E0).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.stack.push(0x202);
        ret.execute(&mut cpu.context()).unwrap();
        let state = cpu.context().state;
        assert_eq!(state.pc, 0x202);
        assert!(state.stack.is_empty());
    }

    #[test]
    fn return_on_empty_stack_is_underflow() {
        let mut cpu = cpu::CPU::new();
        let result = ReturnInstruction.execute(&mut cpu.context());
        assert!(matches!(result, Err(cpu::CPUError::StackUnderflow)));
    }

    #[test]
    fn call_then_return_restores_pc() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.pc = 0x202;
        SubroutineInstruction::try_from(0x2456)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        ReturnInstruction.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.pc, 0x202);
    }

    #[test]
    fn set_timer_decodes_fx15_and_fx18() {
        let delay = SetTimerInstruction::try_from(0xF315).unwrap();
        assert!(matches!(delay.timer, CPUTimer::DelayTimer));
        assert_eq!(delay.value.get(), 0x3);

        let sound = SetTimerInstruction::try_from(0xFA18).unwrap();
        assert!(matches!(sound.timer, CPUTimer::SoundTimer));
        assert_eq!(sound.value.get(), 0xA);

        assert!(SetTimerInstruction::try_from(0xF307).is_err());
        assert!(SetTimerInstruction::try_from(0xE315).is_err());
    }

    #[test]
    fn set_timer_executes() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0x3] = 0x20;
        cpu.context().state.v[0x4] = 0x07;
        SetTimerInstruction::try_from(0xF315)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        SetTimerInstruction::try_from(0xF418)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.delay_timer, 0x20);
        assert_eq!(cpu.context().state.sound_timer, 0x07);
    }

    #[test]
    fn set_register_from_delay_decodes_and_executes() {
        let get = SetRegisterFromDelayInstruction::try_from(0xF207).unwrap();
        assert_eq!(get.target.get(), 0x2);
        assert!(SetRegisterFromDelayInstruction::try_from(0xF215).is_err());
        assert!(SetRegisterFromDelayInstruction::try_from(0xE207).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.delay_timer = 0x55;
        get.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.v[0x2], 0x55);
    }
}
