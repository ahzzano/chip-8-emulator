use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct JumpInstruction {
    new_pc: u16,
}

// 1NNN = PC = NNN
impl Instruction for JumpInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.pc = self.new_pc;
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_decodes_and_sets_pc() {
        let jump = JumpInstruction::try_from(0x1234).unwrap();
        assert_eq!(jump.new_pc, 0x234);
        assert!(JumpInstruction::try_from(0x2234).is_err());

        let mut cpu = cpu::CPU::new();
        jump.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.pc, 0x234);
    }
}
