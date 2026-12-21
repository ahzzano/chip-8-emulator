use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{self, DISPLAY_HEIGHT, DISPLAY_WIDTH};

pub struct ClearScreenInstruction;

impl Instruction for ClearScreenInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.display = [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT];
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
}
