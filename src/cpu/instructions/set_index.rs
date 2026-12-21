use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct SetIndexInstruction {
    value: u16,
}

// ANNN: I = NNN
impl Instruction for SetIndexInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.i = self.value;
        Ok(())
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
    fn set_index_decodes_and_executes() {
        let set = SetIndexInstruction::try_from(0xA123).unwrap();
        assert_eq!(set.value, 0x123);
        assert!(SetIndexInstruction::try_from(0xB123).is_err());

        let mut cpu = cpu::CPU::new();
        set.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.i, 0x123);
    }
}
