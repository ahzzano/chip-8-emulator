use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{CPUError, CPURegister};

pub struct BCDInstruction {
    reg_x: CPURegister,
}

// FX33: store the decimal digits of VX at I (hundreds), I+1 (tens), I+2 (ones)
impl Instruction for BCDInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let x = ctx.state.v[self.reg_x.get() as usize];
        let i = ctx.state.i as usize;
        if i + 2 >= ctx.state.memory.len() {
            return Err(CPUError::MemoryOutOfBounds);
        }
        ctx.state.memory[i..=i + 2].copy_from_slice(&[x / 100, x / 10 % 10, x % 10]);

        Ok(())
    }
}

// FX33: BCD of VX
impl TryFrom<u16> for BCDInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value & 0xF0FF != 0xF033 {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(BCDInstruction { reg_x })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bcd_decodes_fx33() {
        let bcd = BCDInstruction::try_from(0xF533).unwrap();
        assert_eq!(bcd.reg_x.get(), 0x5);
        assert!(BCDInstruction::try_from(0xF555).is_err());
        assert!(BCDInstruction::try_from(0xE533).is_err());
        assert!(BCDInstruction::try_from(0xF534).is_err());
    }

    #[test]
    fn bcd_writes_hundreds_tens_ones_at_i() {
        for (vx, digits) in [
            (0u8, [0, 0, 0]),
            (7, [0, 0, 7]),
            (42, [0, 4, 2]),
            (100, [1, 0, 0]),
            (156, [1, 5, 6]),
            (255, [2, 5, 5]),
        ] {
            let mut cpu = cpu::CPU::new();
            let state = &mut *cpu.context().state;
            state.v[3] = vx;
            state.i = 0x300;
            state.memory[0x303] = 0xAA;
            BCDInstruction::try_from(0xF333)
                .unwrap()
                .execute(&mut cpu.context())
                .unwrap();
            let state = cpu.context().state;
            assert_eq!(state.memory[0x300..0x303], digits, "VX={vx}");
            assert_eq!(state.memory[0x303], 0xAA, "wrote past I+2 for VX={vx}");
            assert_eq!((state.v[3], state.i), (vx, 0x300), "VX/I changed");
        }
    }

    #[test]
    fn bcd_out_of_bounds_is_an_error() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.i = 0xFFE; // needs I..=I+2
        let r = BCDInstruction::try_from(0xF033)
            .unwrap()
            .execute(&mut cpu.context());
        assert!(matches!(r, Err(cpu::CPUError::MemoryOutOfBounds)));
    }
}
