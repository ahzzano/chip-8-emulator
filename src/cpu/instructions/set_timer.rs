use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{CPURegister, CPUTimer};

pub struct SetTimerInstruction {
    timer: CPUTimer,
    value: CPURegister,
}

// FX15 (FX18) => Set Delay (Sound) Timer to VX
impl Instruction for SetTimerInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        match self.timer {
            CPUTimer::SoundTimer => {
                ctx.state.sound_timer = ctx.state.v[self.value.get() as usize];
                Ok(())
            }
            CPUTimer::DelayTimer => {
                ctx.state.delay_timer = ctx.state.v[self.value.get() as usize];
                Ok(())
            }
        }
    }
}

// FX15 / FX18: set delay / sound timer from VX
impl TryFrom<u16> for SetTimerInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let timer = match value & 0xF0FF {
            0xF015 => CPUTimer::DelayTimer,
            0xF018 => CPUTimer::SoundTimer,
            _ => return Err(DecodeError::UnknownOpcode(value)),
        };
        let register = CPURegister::new(((value >> 8) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        Ok(SetTimerInstruction {
            timer,
            value: register,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_timer_decodes_fx15_and_fx18() {
        let delay = SetTimerInstruction::try_from(0xF315).unwrap();
        assert!(matches!(delay.timer, CPUTimer::DelayTimer));
        assert_eq!(delay.value.get(), 0x3);

        let sound = SetTimerInstruction::try_from(0xFA18).unwrap();
        assert!(matches!(sound.timer, CPUTimer::SoundTimer));
        assert_eq!(sound.value.get(), 0xA);

        assert!(SetTimerInstruction::try_from(0xF307).is_err());
        assert!(SetTimerInstruction::try_from(0xE315).is_err());
    }

    #[test]
    fn set_timer_executes() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0x3] = 0x20;
        cpu.context().state.v[0x4] = 0x07;
        SetTimerInstruction::try_from(0xF315)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        SetTimerInstruction::try_from(0xF418)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.delay_timer, 0x20);
        assert_eq!(cpu.context().state.sound_timer, 0x07);
    }
}
