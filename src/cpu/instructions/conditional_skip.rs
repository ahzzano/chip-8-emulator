use crate::cpu;
use crate::cpu::CPURegister;
use crate::cpu::instructions::{DecodeError, Instruction};

// Conditional Instruction
pub enum Condition {
    Equal,
    NotEqual,
}

pub enum TargetComparison {
    Immediate(u8),
    Register(CPURegister),
}

pub struct ConditionalSkipInstruction {
    condition: Condition,
    reg_x: CPURegister,
    y: TargetComparison,
}

// Conditionals
impl Instruction for ConditionalSkipInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let x = ctx.state.v[self.reg_x.get() as usize];
        let y = match self.y {
            TargetComparison::Immediate(y) => y,
            TargetComparison::Register(reg_y) => ctx.state.v[reg_y.get() as usize],
        };

        let result = match self.condition {
            Condition::Equal => x == y,
            Condition::NotEqual => x != y,
        };

        if result {
            ctx.state.pc += 2;
        }

        Ok(())
    }
}

// 3XNN / 4XNN / 5XY0 / 9XY0: skip next instruction on VX ==/!= NN or VY
impl TryFrom<u16> for ConditionalSkipInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        let reg_y = CPURegister::new(((value >> 4) & 0xF) as u8).map_err(|_| unknown())?;
        let imm = TargetComparison::Immediate((value & 0xFF) as u8);
        let (condition, y) = match (value >> 12, value & 0xF) {
            (0x3, _) => (Condition::Equal, imm),
            (0x4, _) => (Condition::NotEqual, imm),
            (0x5, 0) => (Condition::Equal, TargetComparison::Register(reg_y)),
            (0x9, 0) => (Condition::NotEqual, TargetComparison::Register(reg_y)),
            _ => return Err(unknown()),
        };
        Ok(ConditionalSkipInstruction {
            condition,
            reg_x,
            y,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditional_skip_decodes_and_executes() {
        for (op, v1, v2, skips) in [
            (0x3142, 0x42, 0, true),
            (0x3142, 0x41, 0, false),
            (0x4142, 0x41, 0, true),
            (0x4142, 0x42, 0, false),
            (0x5120, 7, 7, true),
            (0x5120, 7, 8, false),
            (0x9120, 7, 8, true),
            (0x9120, 7, 7, false),
        ] {
            let skip = ConditionalSkipInstruction::try_from(op).unwrap();
            let mut cpu = cpu::CPU::new();
            let state = &mut *cpu.context().state;
            state.v[1] = v1;
            state.v[2] = v2;
            let pc = state.pc;
            skip.execute(&mut cpu.context()).unwrap();
            assert_eq!(
                cpu.context().state.pc,
                pc + if skips { 2 } else { 0 },
                "{op:#06X}"
            );
        }
        assert!(ConditionalSkipInstruction::try_from(0x5121).is_err());
        assert!(ConditionalSkipInstruction::try_from(0x9121).is_err());
        assert!(ConditionalSkipInstruction::try_from(0x6142).is_err());
    }
}
