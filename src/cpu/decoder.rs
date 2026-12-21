use crate::cpu::instructions::{
    AddInstruction, ClearScreenInstruction, DecodeError, DecodeFn, DrawInstruction, Instruction,
    JumpInstruction, ReturnInstruction, SetIndexInstruction, SetInstruction, SubroutineInstruction,
    decode_as,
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
                decode_as::<SubroutineInstruction>,
                decode_as::<ReturnInstruction>,
            ],
        }
    }
}
