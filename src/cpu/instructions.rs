use crate::cpu::CPUError;

#[derive(Debug)]
pub enum DecodeError {
    UnknownOpcode(u16),
}

impl From<DecodeError> for CPUError {
    fn from(e: DecodeError) -> Self {
        CPUError::DecoderError(e)
    }
}

// Chip 8
pub trait Instruction {
    fn execute(&self, ctx: &mut crate::cpu::Context) -> Result<(), crate::cpu::CPUError>;
}

pub trait Decodable: Instruction + TryFrom<u16, Error = DecodeError> {}
impl<T: Instruction + TryFrom<u16, Error = DecodeError>> Decodable for T {}

pub type DecodeFn = fn(u16) -> Result<Box<dyn Instruction>, DecodeError>;
pub fn decode_as<I: Decodable + 'static>(op: u16) -> Result<Box<dyn Instruction>, DecodeError> {
    Ok(Box::new(I::try_from(op)?))
}

mod add;
mod add_index;
mod arithmetic;
mod bcd;
mod clear_screen;
mod conditional_skip;
mod draw;
mod font;
mod input;
mod jump;
mod memory;
mod random;
mod return_;
mod set;
mod set_index;
mod set_register_from_delay;
mod set_timer;
mod subroutine;

pub use add::AddInstruction;
pub use add_index::AddIndexInstruction;
pub use arithmetic::{ArithmeticInstruction, ArithmeticOp};
pub use bcd::BCDInstruction;
pub use clear_screen::ClearScreenInstruction;
pub use conditional_skip::{Condition, ConditionalSkipInstruction, TargetComparison};
pub use draw::DrawInstruction;
pub use font::FontInstruction;
pub use input::SkipIfKeyInstruction;
pub use jump::JumpInstruction;
pub use memory::{MemoryInstruction, MemoryOp};
pub use random::RandomInstruction;
pub use return_::ReturnInstruction;
pub use set::SetInstruction;
pub use set_index::SetIndexInstruction;
pub use set_register_from_delay::SetRegisterFromDelayInstruction;
pub use set_timer::SetTimerInstruction;
pub use subroutine::SubroutineInstruction;
