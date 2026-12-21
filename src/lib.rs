pub mod cpu;
pub mod types;

use cpu::{CPUError, instructions::DecodeError};

#[derive(Debug)]
pub enum RunError {
    Decode(DecodeError),
    Cpu(CPUError),
}

impl From<DecodeError> for RunError {
    fn from(e: DecodeError) -> Self {
        Self::Decode(e)
    }
}

impl From<CPUError> for RunError {
    fn from(e: CPUError) -> Self {
        Self::Cpu(e)
    }
}

pub fn run() -> Result<(), RunError> {
    let mut cpu = cpu::CPU::new();
    loop {
        // fetch, decode, exec loop
        let pc = cpu.fetch();
        let instruction = cpu.decode(pc)?;
        cpu.execute(instruction)?;
    }
}
