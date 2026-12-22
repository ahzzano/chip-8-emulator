use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct JumpOffsetInstruction {
    x: usize,
    base: u16,
}

// BXNN = PC = XNN + VX (SUPER-CHIP behaviour), wrapped to the 4K address space
impl Instruction for JumpOffsetInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        ctx.state.pc = (self.base + ctx.state.v[self.x] as u16) & 0x0FFF;
        Ok(())
    }
}

impl TryFrom<u16> for JumpOffsetInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0xB000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        Ok(JumpOffsetInstruction {
            x: ((value & 0x0F00) >> 8) as usize,
            base: value & 0x0FFF,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_offset_adds_vx_to_xnn() {
        let jump = JumpOffsetInstruction::try_from(0xBE00).unwrap();
        assert!(JumpOffsetInstruction::try_from(0xA123).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0xE] = 0x10;
        jump.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.pc, 0xE10);
    }

    #[test]
    fn jump_offset_wraps_to_address_space() {
        let jump = JumpOffsetInstruction::try_from(0xBFFF).unwrap();
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0xF] = 0x02;
        jump.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.pc, 0x001);
    }
}
