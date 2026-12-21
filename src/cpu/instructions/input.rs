use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{CPUError, CPURegister};

pub enum Equality {
    Pressed,
    NotPressed,
}

pub struct SkipIfKeyInstruction {
    x_register: CPURegister,
    equality: Equality,
}

impl Instruction for SkipIfKeyInstruction {
    fn execute(&self, ctx: &mut crate::cpu::Context) -> Result<(), crate::cpu::CPUError> {
        let x = ctx.state.v[self.x_register.get() as usize];
        if x >= 16 {
            return Err(CPUError::MemoryOutOfBounds);
        }

        let key = ctx.keypad_state[x as usize];
        match self.equality {
            Equality::Pressed if key => ctx.state.pc += 2,
            Equality::NotPressed if !key => ctx.state.pc += 2,
            _ => (),
        }

        Ok(())
    }
}

// EX9E: skip if VX key pressed; EXA1: skip if VX key not pressed
impl TryFrom<u16> for SkipIfKeyInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        let equality = match value & 0xF0FF {
            0xE09E => Equality::Pressed,
            0xE0A1 => Equality::NotPressed,
            _ => return Err(unknown()),
        };
        let x_register = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(SkipIfKeyInstruction {
            x_register,
            equality,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu;

    fn pc_after(op: u16, vx: u8, pressed: bool) -> Result<usize, CPUError> {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[3] = vx;
        let before = cpu.context().state.pc;
        let mut keypad = [false; 16];
        keypad[(vx & 0xF) as usize] = pressed;
        let mut ctx = cpu.context();
        SkipIfKeyInstruction::try_from(op)
            .unwrap()
            .execute(ctx.with_keypad_state(&keypad))?;
        Ok((ctx.state.pc - before) as usize)
    }

    #[test]
    fn decodes_only_ex9e_and_exa1() {
        assert!(SkipIfKeyInstruction::try_from(0xE39E).is_ok());
        assert!(SkipIfKeyInstruction::try_from(0xE3A1).is_ok());
        assert!(SkipIfKeyInstruction::try_from(0xE39F).is_err());
        assert!(SkipIfKeyInstruction::try_from(0xF39E).is_err());
    }

    #[test]
    fn skips_according_to_key_state() {
        assert_eq!(pc_after(0xE39E, 5, true).unwrap(), 2);
        assert_eq!(pc_after(0xE39E, 5, false).unwrap(), 0);
        assert_eq!(pc_after(0xE3A1, 5, false).unwrap(), 2);
        assert_eq!(pc_after(0xE3A1, 5, true).unwrap(), 0);
    }

    #[test]
    fn invalid_key_errors() {
        assert!(pc_after(0xE39E, 16, false).is_err());
    }
}
