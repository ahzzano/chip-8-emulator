use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{self, CPURegister};

pub struct AddInstruction {
    register: CPURegister,
    value: u8,
}

// 7XNN: Vx += NN (wraps, VF untouched)
impl Instruction for AddInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let vx = &mut ctx.state.v[self.register.get() as usize];
        *vx = vx.wrapping_add(self.value);
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
