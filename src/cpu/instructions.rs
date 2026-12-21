use std::ops::Add;

use crate::{
    cpu::{
        self, CPUError, CPURegister, CPUTimer, DISPLAY_HEIGHT, DISPLAY_WIDTH, FONT_GLYPH_SIZE,
        FONT_START,
    },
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

// Conditional Instruction
pub enum Condition {
    Equal,
    NotEqual,
}

pub enum TargetComparison {
    Immediate(u8),
    Register(CPURegister),
}

pub struct ConditionalSkipInstruction {
    condition: Condition,
    reg_x: CPURegister,
    y: TargetComparison,
}

pub enum ArithmeticOp {
    Set,
    Or,
    And,
    Xor,
    Add,
    XYSubtract,
    YXSubtract,
    RightShift,
    LeftShift,
}

pub struct ArithmeticInstruction {
    reg_x: CPURegister,
    reg_y: CPURegister,
    operation: ArithmeticOp,
}

pub enum MemoryOp {
    Store,
    Load,
}

pub struct MemoryInstruction {
    operation: MemoryOp,
    reg_x: CPURegister,
}

pub struct BCDInstruction {
    reg_x: CPURegister,
}

pub struct AddIndexInstruction {
    reg_x: CPURegister,
}

pub struct FontInstruction {
    reg_x: CPURegister,
}

pub struct RandomInstruction {
    reg_x: CPURegister,
    mask: u8,
}

// Instruction Implementations
impl Instruction for ClearScreenInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.display = [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT];
        Ok(())
    }
}

// CXNN: VX = random byte & NN (xorshift32; not cryptographic)
impl Instruction for RandomInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let mut r = ctx.state.rng;
        r ^= r << 13;
        r ^= r >> 17;
        r ^= r << 5;
        ctx.state.rng = r;
        ctx.state.v[self.reg_x.get() as usize] = (r >> 24) as u8 & self.mask;
        Ok(())
    }
}

// FX29: I = address of the font sprite for the low nibble of VX
impl Instruction for FontInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let digit = (ctx.state.v[self.reg_x.get() as usize] & 0xF) as usize;
        ctx.state.i = (FONT_START + digit * FONT_GLYPH_SIZE) as u16;
        Ok(())
    }
}

// FX1E: I += VX. VF is untouched (no Amiga-style overflow flag).
impl Instruction for AddIndexInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let vx = ctx.state.v[self.reg_x.get() as usize] as u16;
        ctx.state.i = ctx.state.i.wrapping_add(vx);
        Ok(())
    }
}

// FX33: store the decimal digits of VX at I (hundreds), I+1 (tens), I+2 (ones)
impl Instruction for BCDInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let x = ctx.state.v[self.reg_x.get() as usize];
        let i = ctx.state.i as usize;
        if i + 2 >= ctx.state.memory.len() {
            return Err(CPUError::MemoryOutOfBounds);
        }
        ctx.state.memory[i..=i + 2].copy_from_slice(&[x / 100, x / 10 % 10, x % 10]);

        Ok(())
    }
}

// FX55 / FX65: store / load V0..=VX at I. I is left unchanged (modern behaviour;
// COSMAC VIP incremented it).
impl Instruction for MemoryInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let start = ctx.state.i as usize;
        let end = start + self.reg_x.get() as usize + 1;
        if end > ctx.state.memory.len() {
            return Err(CPUError::MemoryOutOfBounds);
        }
        let regs = &mut ctx.state.v[..end - start];
        let mem = &mut ctx.state.memory[start..end];
        match self.operation {
            MemoryOp::Store => mem.copy_from_slice(regs),
            MemoryOp::Load => regs.copy_from_slice(mem),
        }
        Ok(())
    }
}

// 8XY0-8XY7, 8XYE: ALU ops on VX/VY. VF is written last so it wins when X == F.
// Shifts operate on VX in place (CHIP-48/SUPER-CHIP behaviour; COSMAC VIP used VY).
impl Instruction for ArithmeticInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let v = &mut ctx.state.v;
        let (xi, x, y) = (
            self.reg_x.get() as usize,
            v[self.reg_x.get() as usize],
            v[self.reg_y.get() as usize],
        );
        let (result, flag) = match self.operation {
            ArithmeticOp::Set => (y, None),
            ArithmeticOp::Or => (x | y, None),
            ArithmeticOp::And => (x & y, None),
            ArithmeticOp::Xor => (x ^ y, None),
            ArithmeticOp::Add => {
                let (r, carry) = x.overflowing_add(y);
                (r, Some(carry as u8))
            }
            ArithmeticOp::XYSubtract => (x.wrapping_sub(y), Some((x >= y) as u8)),
            ArithmeticOp::YXSubtract => (y.wrapping_sub(x), Some((y >= x) as u8)),
            ArithmeticOp::RightShift => (x >> 1, Some(x & 1)),
            ArithmeticOp::LeftShift => (x << 1, Some(x >> 7)),
        };
        v[xi] = result;
        if let Some(f) = flag {
            v[0xF] = f;
        }
        Ok(())
    }
}

// Conditionals
impl Instruction for ConditionalSkipInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let x = ctx.state.v[self.reg_x.get() as usize];
        let y = match self.y {
            TargetComparison::Immediate(y) => y,
            TargetComparison::Register(reg_y) => ctx.state.v[reg_y.get() as usize],
        };

        let result = match self.condition {
            Condition::Equal => x == y,
            Condition::NotEqual => x != y,
        };

        if result {
            ctx.state.pc += 2;
        }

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

// 3XNN / 4XNN / 5XY0 / 9XY0: skip next instruction on VX ==/!= NN or VY
impl TryFrom<u16> for ConditionalSkipInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        let reg_y = CPURegister::new(((value >> 4) & 0xF) as u8).map_err(|_| unknown())?;
        let imm = TargetComparison::Immediate((value & 0xFF) as u8);
        let (condition, y) = match (value >> 12, value & 0xF) {
            (0x3, _) => (Condition::Equal, imm),
            (0x4, _) => (Condition::NotEqual, imm),
            (0x5, 0) => (Condition::Equal, TargetComparison::Register(reg_y)),
            (0x9, 0) => (Condition::NotEqual, TargetComparison::Register(reg_y)),
            _ => return Err(unknown()),
        };
        Ok(ConditionalSkipInstruction {
            condition,
            reg_x,
            y,
        })
    }
}

// CXNN: VX = random & NN
impl TryFrom<u16> for RandomInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value >> 12 != 0xC {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(RandomInstruction {
            reg_x,
            mask: (value & 0xFF) as u8,
        })
    }
}

// FX29: I = font sprite for VX
impl TryFrom<u16> for FontInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value & 0xF0FF != 0xF029 {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(FontInstruction { reg_x })
    }
}

// FX1E: I += VX
impl TryFrom<u16> for AddIndexInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value & 0xF0FF != 0xF01E {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(AddIndexInstruction { reg_x })
    }
}

// FX33: BCD of VX
impl TryFrom<u16> for BCDInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value & 0xF0FF != 0xF033 {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(BCDInstruction { reg_x })
    }
}

// FX55 / FX65: register store / load
impl TryFrom<u16> for MemoryInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        let operation = match value & 0xF0FF {
            0xF055 => MemoryOp::Store,
            0xF065 => MemoryOp::Load,
            _ => return Err(unknown()),
        };
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(MemoryInstruction { operation, reg_x })
    }
}

// 8XYN: arithmetic / logic
impl TryFrom<u16> for ArithmeticInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value >> 12 != 0x8 {
            return Err(unknown());
        }
        let operation = match value & 0xF {
            0x0 => ArithmeticOp::Set,
            0x1 => ArithmeticOp::Or,
            0x2 => ArithmeticOp::And,
            0x3 => ArithmeticOp::Xor,
            0x4 => ArithmeticOp::Add,
            0x5 => ArithmeticOp::XYSubtract,
            0x6 => ArithmeticOp::RightShift,
            0x7 => ArithmeticOp::YXSubtract,
            0xE => ArithmeticOp::LeftShift,
            _ => return Err(unknown()),
        };
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        let reg_y = CPURegister::new(((value >> 4) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(ArithmeticInstruction {
            reg_x,
            reg_y,
            operation,
        })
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

    #[test]
    fn conditional_skip_decodes_and_executes() {
        for (op, v1, v2, skips) in [
            (0x3142, 0x42, 0, true),
            (0x3142, 0x41, 0, false),
            (0x4142, 0x41, 0, true),
            (0x4142, 0x42, 0, false),
            (0x5120, 7, 7, true),
            (0x5120, 7, 8, false),
            (0x9120, 7, 8, true),
            (0x9120, 7, 7, false),
        ] {
            let skip = ConditionalSkipInstruction::try_from(op).unwrap();
            let mut cpu = cpu::CPU::new();
            let state = &mut *cpu.context().state;
            state.v[1] = v1;
            state.v[2] = v2;
            let pc = state.pc;
            skip.execute(&mut cpu.context()).unwrap();
            assert_eq!(
                cpu.context().state.pc,
                pc + if skips { 2 } else { 0 },
                "{op:#06X}"
            );
        }
        assert!(ConditionalSkipInstruction::try_from(0x5121).is_err());
        assert!(ConditionalSkipInstruction::try_from(0x9121).is_err());
        assert!(ConditionalSkipInstruction::try_from(0x6142).is_err());
    }

    #[test]
    fn arithmetic_decodes_and_executes() {
        // (opcode, Vx, Vy, expected Vx, expected VF or None if untouched)
        let cases: [(u16, u8, u8, u8, Option<u8>); 14] = [
            (0x8120, 1, 2, 2, None),
            (0x8121, 0b1100, 0b1010, 0b1110, None),
            (0x8122, 0b1100, 0b1010, 0b1000, None),
            (0x8123, 0b1100, 0b1010, 0b0110, None),
            (0x8124, 200, 100, 44, Some(1)),
            (0x8124, 1, 2, 3, Some(0)),
            (0x8125, 5, 3, 2, Some(1)),
            (0x8125, 3, 5, 254, Some(0)),
            (0x8127, 3, 5, 2, Some(1)),
            (0x8127, 5, 3, 254, Some(0)),
            (0x8126, 0b101, 0, 0b10, Some(1)),
            (0x8126, 0b100, 0, 0b10, Some(0)),
            (0x812E, 0b1000_0001, 0, 0b10, Some(1)),
            (0x812E, 0b0100_0001, 0, 0b1000_0010, Some(0)),
        ];
        for (op, x, y, want, vf) in cases {
            let mut cpu = cpu::CPU::new();
            let state = &mut *cpu.context().state;
            state.v[1] = x;
            state.v[2] = y;
            state.v[0xF] = 0xAA;
            ArithmeticInstruction::try_from(op)
                .unwrap()
                .execute(&mut cpu.context())
                .unwrap();
            let state = cpu.context().state;
            assert_eq!(state.v[1], want, "{op:#06X}");
            assert_eq!(state.v[0xF], vf.unwrap_or(0xAA), "{op:#06X} VF");
        }
        assert!(ArithmeticInstruction::try_from(0x8128).is_err());
        assert!(ArithmeticInstruction::try_from(0x9120).is_err());
    }

    #[test]
    fn arithmetic_flag_wins_when_x_is_vf() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0xF] = 0xFF;
        cpu.context().state.v[1] = 1;
        ArithmeticInstruction::try_from(0x8F14)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.v[0xF], 1);
    }

    #[test]
    fn memory_store_and_load() {
        let mut cpu = cpu::CPU::new();
        let state = &mut *cpu.context().state;
        state.i = 0x300;
        state.v[..4].copy_from_slice(&[1, 2, 3, 4]);
        MemoryInstruction::try_from(0xF255)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        let state = cpu.context().state;
        // V0..=V2 stored, V3 not; I unchanged.
        assert_eq!(state.memory[0x300..0x304], [1, 2, 3, 0]);
        assert_eq!(state.i, 0x300);

        state.v = [0; 16];
        MemoryInstruction::try_from(0xF165)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.v[..3], [1, 2, 0]);
    }

    #[test]
    fn memory_rejects_bad_opcodes_and_out_of_bounds() {
        assert!(MemoryInstruction::try_from(0xF207).is_err());
        assert!(MemoryInstruction::try_from(0xE255).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.i = 0xFFF;
        let r = MemoryInstruction::try_from(0xF155)
            .unwrap()
            .execute(&mut cpu.context());
        assert!(matches!(r, Err(cpu::CPUError::MemoryOutOfBounds)));
        // X = 0 at the last byte is still fine.
        MemoryInstruction::try_from(0xF055)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
    }

    #[test]
    fn bcd_decodes_fx33() {
        let bcd = BCDInstruction::try_from(0xF533).unwrap();
        assert_eq!(bcd.reg_x.get(), 0x5);
        assert!(BCDInstruction::try_from(0xF555).is_err());
        assert!(BCDInstruction::try_from(0xE533).is_err());
        assert!(BCDInstruction::try_from(0xF534).is_err());
    }

    #[test]
    fn bcd_writes_hundreds_tens_ones_at_i() {
        for (vx, digits) in [
            (0u8, [0, 0, 0]),
            (7, [0, 0, 7]),
            (42, [0, 4, 2]),
            (100, [1, 0, 0]),
            (156, [1, 5, 6]),
            (255, [2, 5, 5]),
        ] {
            let mut cpu = cpu::CPU::new();
            let state = &mut *cpu.context().state;
            state.v[3] = vx;
            state.i = 0x300;
            state.memory[0x303] = 0xAA;
            BCDInstruction::try_from(0xF333)
                .unwrap()
                .execute(&mut cpu.context())
                .unwrap();
            let state = cpu.context().state;
            assert_eq!(state.memory[0x300..0x303], digits, "VX={vx}");
            assert_eq!(state.memory[0x303], 0xAA, "wrote past I+2 for VX={vx}");
            assert_eq!((state.v[3], state.i), (vx, 0x300), "VX/I changed");
        }
    }

    #[test]
    fn bcd_out_of_bounds_is_an_error() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.i = 0xFFE; // needs I..=I+2
        let r = BCDInstruction::try_from(0xF033)
            .unwrap()
            .execute(&mut cpu.context());
        assert!(matches!(r, Err(cpu::CPUError::MemoryOutOfBounds)));
    }

    #[test]
    fn add_index_decodes_and_adds_vx_to_i() {
        let add = AddIndexInstruction::try_from(0xF41E).unwrap();
        assert_eq!(add.reg_x.get(), 0x4);
        assert!(AddIndexInstruction::try_from(0xF41F).is_err());
        assert!(AddIndexInstruction::try_from(0xE41E).is_err());

        let mut cpu = cpu::CPU::new();
        let state = &mut *cpu.context().state;
        state.i = 0x300;
        state.v[4] = 0x20;
        state.v[0xF] = 0xAA;
        add.execute(&mut cpu.context()).unwrap();
        let state = cpu.context().state;
        assert_eq!((state.i, state.v[4], state.v[0xF]), (0x320, 0x20, 0xAA));
    }

    #[test]
    fn add_index_wraps_at_u16_without_panicking() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.i = 0xFFFF;
        cpu.context().state.v[1] = 2;
        AddIndexInstruction::try_from(0xF11E)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.i, 1);
    }

    #[test]
    fn font_is_loaded_at_font_start() {
        let mut cpu = cpu::CPU::new();
        let mem = &cpu.context().state.memory;
        assert_eq!(
            mem[FONT_START..FONT_START + 5],
            [0xF0, 0x90, 0x90, 0x90, 0xF0]
        ); // 0
        let f = FONT_START + 0xF * FONT_GLYPH_SIZE;
        assert_eq!(mem[f..f + 5], [0xF0, 0x80, 0xF0, 0x80, 0x80]); // F
    }

    #[test]
    fn font_decodes_fx29_and_points_i_at_glyph() {
        let font = FontInstruction::try_from(0xF329).unwrap();
        assert_eq!(font.reg_x.get(), 0x3);
        assert!(FontInstruction::try_from(0xF32A).is_err());
        assert!(FontInstruction::try_from(0xE329).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[3] = 0xA;
        font.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.i as usize, FONT_START + 0xA * 5);

        // only the low nibble counts
        cpu.context().state.v[3] = 0x1B;
        font.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.i as usize, FONT_START + 0xB * 5);
    }

    #[test]
    fn font_sprite_draws_the_digit() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[1] = 0;
        FontInstruction::try_from(0xF129)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        // DXY5 with V0, V0 draws glyph "0" at the origin
        DrawInstruction::try_from(0xD005)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        let d = cpu.context().state.display;
        assert!(d[0][0] && d[0][3] && !d[1][1] && d[4][0]);
    }

    #[test]
    fn random_decodes_cxnn() {
        let rnd = RandomInstruction::try_from(0xC3A5).unwrap();
        assert_eq!((rnd.reg_x.get(), rnd.mask), (0x3, 0xA5));
        assert!(RandomInstruction::try_from(0xD3A5).is_err());
    }

    #[test]
    fn random_respects_mask_and_varies() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.rng = 0x1234_5678;
        let mask_f0 = RandomInstruction::try_from(0xC2F0).unwrap();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..64 {
            mask_f0.execute(&mut cpu.context()).unwrap();
            let v = cpu.context().state.v[2];
            assert_eq!(v & 0x0F, 0, "bits outside the mask leaked: {v:#04X}");
            seen.insert(v);
        }
        assert!(seen.len() > 4, "output is not varying: {seen:?}");

        RandomInstruction::try_from(0xC200)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.v[2], 0);
    }

    #[test]
    fn random_is_deterministic_for_a_given_seed() {
        let run = || {
            let mut cpu = cpu::CPU::new();
            cpu.context().state.rng = 42;
            RandomInstruction::try_from(0xC1FF)
                .unwrap()
                .execute(&mut cpu.context())
                .unwrap();
            cpu.context().state.v[1]
        };
        assert_eq!(run(), run());
    }
}
