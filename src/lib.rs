pub mod cpu;
pub mod graphics;
pub mod types;

use std::{
    thread::sleep,
    time::{Duration, Instant},
};

use cpu::{CPU, CPUError, instructions::DecodeError};

use crate::graphics::Graphics;

#[derive(Debug)]
pub enum RunError {
    Decode(DecodeError),
    Cpu(CPUError),
}

impl From<CPUError> for RunError {
    fn from(e: CPUError) -> Self {
        Self::Cpu(e)
    }
}

const CYCLES_PER_TICK: u32 = 10;
const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);

pub fn run_frame(cpu: &mut CPU) -> Result<(), CPUError> {
    for _ in 0..CYCLES_PER_TICK {
        cpu.step()?;
    }
    let _ = cpu.tick_timers();
    Ok(())
}

pub fn run() -> Result<(), RunError> {
    let mut cpu = cpu::CPU::new();
    let _ = cpu.load_rom(&[0x12, 0x00]);

    let mut gfx = Graphics::new();

    while !gfx.should_close() {
        let start = Instant::now();
        run_frame(&mut cpu)?;
        gfx.render(cpu.context());
        sleep(TICK.saturating_sub(start.elapsed()));
    }

    Ok(())
}
