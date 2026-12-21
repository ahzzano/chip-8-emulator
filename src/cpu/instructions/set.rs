use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{self, CPURegister};

pub struct SetInstruction {
    register: CPURegister,
    value: u8,
}

// 6XNN: Vx = NN
impl Instruction for SetInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.v[self.register.get() as usize] = self.value;
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
