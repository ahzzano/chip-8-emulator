use crate::cpu;
use crate::cpu::CPURegister;
use crate::cpu::instructions::{DecodeError, Instruction};

pub enum ArithmeticOp {
    Set,
    Or,
    And,
    Xor,
    Add,
    XYSubtract,
    YXSubtract,
    RightShift,
    LeftShift,
}

pub struct ArithmeticInstruction {
    reg_x: CPURegister,
    reg_y: CPURegister,
    operation: ArithmeticOp,
}

// 8XY0-8XY7, 8XYE: ALU ops on VX/VY. VF is written last so it wins when X == F.
// Shifts operate on VX in place (CHIP-48/SUPER-CHIP behaviour; COSMAC VIP used VY).
impl Instruction for ArithmeticInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let v = &mut ctx.state.v;
        let (xi, x, y) = (
            self.reg_x.get() as usize,
            v[self.reg_x.get() as usize],
            v[self.reg_y.get() as usize],
        );
        let (result, flag) = match self.operation {
            ArithmeticOp::Set => (y, None),
            ArithmeticOp::Or => (x | y, None),
            ArithmeticOp::And => (x & y, None),
            ArithmeticOp::Xor => (x ^ y, None),
            ArithmeticOp::Add => {
                let (r, carry) = x.overflowing_add(y);
                (r, Some(carry as u8))
            }
            ArithmeticOp::XYSubtract => (x.wrapping_sub(y), Some((x >= y) as u8)),
            ArithmeticOp::YXSubtract => (y.wrapping_sub(x), Some((y >= x) as u8)),
            ArithmeticOp::RightShift => (x >> 1, Some(x & 1)),
            ArithmeticOp::LeftShift => (x << 1, Some(x >> 7)),
        };
        v[xi] = result;
        if let Some(f) = flag {
            v[0xF] = f;
        }
        Ok(())
    }
}

// 8XYN: arithmetic / logic
impl TryFrom<u16> for ArithmeticInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value >> 12 != 0x8 {
            return Err(unknown());
        }
        let operation = match value & 0xF {
            0x0 => ArithmeticOp::Set,
            0x1 => ArithmeticOp::Or,
            0x2 => ArithmeticOp::And,
            0x3 => ArithmeticOp::Xor,
            0x4 => ArithmeticOp::Add,
            0x5 => ArithmeticOp::XYSubtract,
            0x6 => ArithmeticOp::RightShift,
            0x7 => ArithmeticOp::YXSubtract,
            0xE => ArithmeticOp::LeftShift,
            _ => return Err(unknown()),
        };
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        let reg_y = CPURegister::new(((value >> 4) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(ArithmeticInstruction {
            reg_x,
            reg_y,
            operation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_decodes_and_executes() {
        // (opcode, Vx, Vy, expected Vx, expected VF or None if untouched)
        let cases: [(u16, u8, u8, u8, Option<u8>); 14] = [
            (0x8120, 1, 2, 2, None),
            (0x8121, 0b1100, 0b1010, 0b1110, None),
            (0x8122, 0b1100, 0b1010, 0b1000, None),
            (0x8123, 0b1100, 0b1010, 0b0110, None),
            (0x8124, 200, 100, 44, Some(1)),
            (0x8124, 1, 2, 3, Some(0)),
            (0x8125, 5, 3, 2, Some(1)),
            (0x8125, 3, 5, 254, Some(0)),
            (0x8127, 3, 5, 2, Some(1)),
            (0x8127, 5, 3, 254, Some(0)),
            (0x8126, 0b101, 0, 0b10, Some(1)),
            (0x8126, 0b100, 0, 0b10, Some(0)),
            (0x812E, 0b1000_0001, 0, 0b10, Some(1)),
            (0x812E, 0b0100_0001, 0, 0b1000_0010, Some(0)),
        ];
        for (op, x, y, want, vf) in cases {
            let mut cpu = cpu::CPU::new();
            let state = &mut *cpu.context().state;
            state.v[1] = x;
            state.v[2] = y;
            state.v[0xF] = 0xAA;
            ArithmeticInstruction::try_from(op)
                .unwrap()
                .execute(&mut cpu.context())
                .unwrap();
            let state = cpu.context().state;
            assert_eq!(state.v[1], want, "{op:#06X}");
            assert_eq!(state.v[0xF], vf.unwrap_or(0xAA), "{op:#06X} VF");
        }
        assert!(ArithmeticInstruction::try_from(0x8128).is_err());
        assert!(ArithmeticInstruction::try_from(0x9120).is_err());
    }

    #[test]
    fn arithmetic_flag_wins_when_x_is_vf() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0xF] = 0xFF;
        cpu.context().state.v[1] = 1;
        ArithmeticInstruction::try_from(0x8F14)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        assert_eq!(cpu.context().state.v[0xF], 1);
    }
}
