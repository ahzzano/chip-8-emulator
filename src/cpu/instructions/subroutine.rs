use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct SubroutineInstruction {
    new_pc: u16,
}

// 2NNN => Push PC to Stack; PC = NNN;
impl Instruction for SubroutineInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.stack.push(ctx.state.pc);
        ctx.state.pc = self.new_pc;
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
