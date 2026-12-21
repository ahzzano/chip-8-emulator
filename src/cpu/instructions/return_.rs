use crate::cpu;
use crate::cpu::CPUError;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct ReturnInstruction;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::instructions::SubroutineInstruction;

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
}
