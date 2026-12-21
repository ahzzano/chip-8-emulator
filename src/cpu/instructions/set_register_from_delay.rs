use crate::cpu;
use crate::cpu::CPURegister;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct SetRegisterFromDelayInstruction {
    target: CPURegister,
}

// FX07 => Set VX to Delay Timer
impl Instruction for SetRegisterFromDelayInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.v[self.target.get() as usize] = ctx.state.delay_timer;
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
