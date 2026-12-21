use crate::cpu;
use crate::cpu::CPURegister;
use crate::cpu::instructions::{DecodeError, Instruction};

pub struct RandomInstruction {
    reg_x: CPURegister,
    mask: u8,
}

// CXNN: VX = random byte & NN (xorshift32; not cryptographic)
impl Instruction for RandomInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let mut r = ctx.state.rng;
        r ^= r << 13;
        r ^= r >> 17;
        r ^= r << 5;
        ctx.state.rng = r;
        ctx.state.v[self.reg_x.get() as usize] = (r >> 24) as u8 & self.mask;
        Ok(())
    }
}

// CXNN: VX = random & NN
impl TryFrom<u16> for RandomInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value >> 12 != 0xC {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(RandomInstruction {
            reg_x,
            mask: (value & 0xFF) as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_decodes_cxnn() {
        let rnd = RandomInstruction::try_from(0xC3A5).unwrap();
        assert_eq!((rnd.reg_x.get(), rnd.mask), (0x3, 0xA5));
        assert!(RandomInstruction::try_from(0xD3A5).is_err());
    }

    #[test]
    fn random_respects_mask_and_varies() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.rng = 0x1234_5678;
        let mask_f0 = RandomInstruction::try_from(0xC2F0).unwrap();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..64 {
            mask_f0.execute(&mut cpu.context()).unwrap();
            let v = cpu.context().state.v[2];
            assert_eq!(v & 0x0F, 0, "bits outside the mask leaked: {v:#04X}");
            seen.insert(v);
        }
        assert!(seen.len() > 4, "output is not varying: {seen:?}");

        RandomInstruction::try_from(0xC200)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.v[2], 0);
    }

    #[test]
    fn random_is_deterministic_for_a_given_seed() {
        let run = || {
            let mut cpu = cpu::CPU::new();
            cpu.context().state.rng = 42;
            RandomInstruction::try_from(0xC1FF)
                .unwrap()
                .execute(&mut cpu.context())
                .unwrap();
            cpu.context().state.v[1]
        };
        assert_eq!(run(), run());
    }
}
