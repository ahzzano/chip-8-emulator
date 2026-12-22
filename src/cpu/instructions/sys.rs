use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};

/// 0NNN: machine-language routine. Ignored, as on modern interpreters.
pub struct SysInstruction;

impl Instruction for SysInstruction {
    fn execute(&self, _ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        Ok(())
    }
}

impl TryFrom<u16> for SysInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 == 0x0000 {
            Ok(SysInstruction)
        } else {
            Err(DecodeError::UnknownOpcode(value))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sys_decodes_any_0nnn_and_does_nothing() {
        let sys = SysInstruction::try_from(0x0123).unwrap();
        assert!(SysInstruction::try_from(0x1123).is_err());

        let mut cpu = cpu::CPU::new();
        sys.execute(&mut cpu.context()).unwrap();
    }
}
