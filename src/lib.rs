pub mod cpu;
pub mod graphics;
pub mod types;

use std::{
    env, fs, io, process,
    thread::sleep,
    time::{Duration, Instant},
};

use cpu::{CPU, CPUError};

use crate::graphics::Graphics;

#[derive(Debug)]
pub enum RunError {
    Cpu(CPUError),
    FileError(io::Error),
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
    let args: Vec<String> = env::args().collect();
    let file_path = match args.get(1) {
        Some(path) => path,
        None => {
            eprintln!("Usage: {} <file_path>", args[0]);
            process::exit(1);
        }
    };

    let bytes: Vec<u8> = fs::read(file_path.as_str()).map_err(RunError::FileError)?;

    let mut cpu = cpu::CPU::new();
    let _ = cpu.load_program(&bytes);

    let mut gfx = Graphics::new();

    let mut halted = false;
    while !gfx.should_close() {
        let start = Instant::now();
        if !halted && let Err(e) = run_frame(&mut cpu) {
            eprintln!("CPU halted: {e:?}");
            halted = true;
        }
        gfx.render(cpu.context());
        sleep(TICK.saturating_sub(start.elapsed()));
    }

    Ok(())
}
