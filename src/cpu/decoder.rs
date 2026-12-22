use crate::cpu::instructions::{
    AddIndexInstruction, AddInstruction, ArithmeticInstruction, BCDInstruction,
    ClearScreenInstruction, ConditionalSkipInstruction, DecodeError, DecodeFn, DrawInstruction,
    FontInstruction, Instruction, JumpInstruction, JumpOffsetInstruction, MemoryInstruction,
    RandomInstruction, ReturnInstruction, SetIndexInstruction, SetInstruction,
    SetRegisterFromDelayInstruction, SetTimerInstruction, SkipIfKeyInstruction,
    SubroutineInstruction, SysInstruction, decode_as,
};

pub struct Decoder {
    decoders: Vec<DecodeFn>,
}

impl Decoder {
    pub fn new(decoders: Vec<DecodeFn>) -> Self {
        Self { decoders }
    }

    pub fn decode(&self, op: u16) -> Result<Box<dyn Instruction>, DecodeError> {
        self.decoders
            .iter()
            .find_map(|d| d(op).ok())
            .ok_or(DecodeError::UnknownOpcode(op))
    }
}

impl Default for Decoder {
    fn default() -> Self {
        Self {
            decoders: vec![
                decode_as::<ClearScreenInstruction>,
                decode_as::<SetInstruction>,
                decode_as::<AddInstruction>,
                decode_as::<SetIndexInstruction>,
                decode_as::<DrawInstruction>,
                decode_as::<JumpInstruction>,
                decode_as::<JumpOffsetInstruction>,
                decode_as::<SubroutineInstruction>,
                decode_as::<ReturnInstruction>,
                decode_as::<SetTimerInstruction>,
                decode_as::<SetRegisterFromDelayInstruction>,
                decode_as::<ConditionalSkipInstruction>,
                decode_as::<ArithmeticInstruction>,
                decode_as::<MemoryInstruction>,
                decode_as::<BCDInstruction>,
                decode_as::<AddIndexInstruction>,
                decode_as::<FontInstruction>,
                decode_as::<RandomInstruction>,
                decode_as::<SkipIfKeyInstruction>,
                // Must stay last: 0NNN also matches 00E0/00EE.
                decode_as::<SysInstruction>,
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One representative opcode per instruction. Add a row when you add an instruction.
    #[test]
    fn default_decoder_knows_every_instruction() {
        let decoder = Decoder::default();
        for op in [
            0x00E0, 0x00EE, 0x1234, 0x2234, 0x6A42, 0x7A42, 0xA123, 0xD123, 0xF307, 0xF315, 0xF318,
            0x3142, 0x4142, 0x5120, 0x9120, 0x8124, 0xF255, 0xF365, 0xF333, 0xF41E, 0xF529, 0xC3A5,
            0xE39E, 0xE3A1, 0x0123, 0xBE00,
        ] {
            assert!(
                decoder.decode(op).is_ok(),
                "opcode {op:#06X} not registered"
            );
        }
    }

    #[test]
    fn sys_does_not_shadow_00e0_and_00ee() {
        let decoder = Decoder::default();
        let clear = decoder.decode(0x00E0).unwrap();
        let mut cpu = crate::cpu::CPU::new();
        cpu.context().state.display[0][0] = true;
        clear.execute(&mut cpu.context()).unwrap();
        assert!(!cpu.context().state.display[0][0]);
    }
}
