use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{CPUError, CPURegister};

pub enum MemoryOp {
    Store,
    Load,
}

pub struct MemoryInstruction {
    operation: MemoryOp,
    reg_x: CPURegister,
}

// FX55 / FX65: store / load V0..=VX at I. I is left unchanged (modern behaviour;
// COSMAC VIP incremented it).
impl Instruction for MemoryInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let start = ctx.state.i as usize;
        let end = start + self.reg_x.get() as usize + 1;
        if end > ctx.state.memory.len() {
            return Err(CPUError::MemoryOutOfBounds);
        }
        let regs = &mut ctx.state.v[..end - start];
        let mem = &mut ctx.state.memory[start..end];
        match self.operation {
            MemoryOp::Store => mem.copy_from_slice(regs),
            MemoryOp::Load => regs.copy_from_slice(mem),
        }
        Ok(())
    }
}

// FX55 / FX65: register store / load
impl TryFrom<u16> for MemoryInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        let operation = match value & 0xF0FF {
            0xF055 => MemoryOp::Store,
            0xF065 => MemoryOp::Load,
            _ => return Err(unknown()),
        };
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(MemoryInstruction { operation, reg_x })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_and_load() {
        let mut cpu = cpu::CPU::new();
        let state = &mut *cpu.context().state;
        state.i = 0x300;
        state.v[..4].copy_from_slice(&[1, 2, 3, 4]);
        MemoryInstruction::try_from(0xF255)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        let state = cpu.context().state;
        // V0..=V2 stored, V3 not; I unchanged.
        assert_eq!(state.memory[0x300..0x304], [1, 2, 3, 0]);
        assert_eq!(state.i, 0x300);

        state.v = [0; 16];
        MemoryInstruction::try_from(0xF165)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.v[..3], [1, 2, 0]);
    }

    #[test]
    fn memory_rejects_bad_opcodes_and_out_of_bounds() {
        assert!(MemoryInstruction::try_from(0xF207).is_err());
        assert!(MemoryInstruction::try_from(0xE255).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.i = 0xFFF;
        let r = MemoryInstruction::try_from(0xF155)
            .unwrap()
            .execute(&mut cpu.context());
        assert!(matches!(r, Err(cpu::CPUError::MemoryOutOfBounds)));
        // X = 0 at the last byte is still fine.
        MemoryInstruction::try_from(0xF055)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
    }
}
