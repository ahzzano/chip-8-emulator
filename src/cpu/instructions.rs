use crate::cpu::{self, CPURegister, DISPLAY_HEIGHT, DISPLAY_WIDTH};

#[derive(Debug)]
pub enum DecodeError {
    UnknownOpcode(u16),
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

// Instruction Implementations
impl Instruction for ClearScreenInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.display = [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT];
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
}
