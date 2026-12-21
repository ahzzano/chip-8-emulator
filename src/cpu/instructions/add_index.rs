use crate::cpu;
use crate::cpu::CPURegister;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct AddIndexInstruction {
    reg_x: CPURegister,
}

// FX1E: I += VX. VF is untouched (no Amiga-style overflow flag).
impl Instruction for AddIndexInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let vx = ctx.state.v[self.reg_x.get() as usize] as u16;
        ctx.state.i = ctx.state.i.wrapping_add(vx);
        Ok(())
    }
}

// FX1E: I += VX
impl TryFrom<u16> for AddIndexInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value & 0xF0FF != 0xF01E {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(AddIndexInstruction { reg_x })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_index_decodes_and_adds_vx_to_i() {
        let add = AddIndexInstruction::try_from(0xF41E).unwrap();
        assert_eq!(add.reg_x.get(), 0x4);
        assert!(AddIndexInstruction::try_from(0xF41F).is_err());
        assert!(AddIndexInstruction::try_from(0xE41E).is_err());

        let mut cpu = cpu::CPU::new();
        let state = &mut *cpu.context().state;
        state.i = 0x300;
        state.v[4] = 0x20;
        state.v[0xF] = 0xAA;
        add.execute(&mut cpu.context()).unwrap();
        let state = cpu.context().state;
        assert_eq!((state.i, state.v[4], state.v[0xF]), (0x320, 0x20, 0xAA));
    }

    #[test]
    fn add_index_wraps_at_u16_without_panicking() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.i = 0xFFFF;
        cpu.context().state.v[1] = 2;
        AddIndexInstruction::try_from(0xF11E)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.i, 1);
    }
}
