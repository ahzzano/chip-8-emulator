pub mod backend;
pub mod cpu;
pub mod input;
pub mod types;

use std::{
    env, fs, io, process,
    thread::sleep,
    time::{Duration, Instant},
};

use cpu::{CPU, CPUError};

use backend::{Graphics, Input, raylib::RaylibBackend};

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

pub fn run_loop<B: Graphics + Input>(cpu: &mut CPU, backend: &mut B) {
    let mut halted = false;
    while !backend.should_close() {
        let start = Instant::now();
        if !halted && let Err(e) = run_frame(cpu) {
            eprintln!("CPU halted: {e:?}");
            halted = true;
        }
        backend.render(cpu.state());
        sleep(TICK.saturating_sub(start.elapsed()));
    }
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

    let mut backend = RaylibBackend::new();
    run_loop(&mut cpu, &mut backend);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::CPUState;

    /// Reports closed after `frames` renders and records V0 at each render.
    struct FakeBackend {
        frames: usize,
        v0_per_render: Vec<u8>,
    }

    impl FakeBackend {
        fn closing_after(frames: usize) -> Self {
            Self {
                frames,
                v0_per_render: Vec::new(),
            }
        }
    }

    impl Graphics for FakeBackend {
        fn render(&mut self, state: &CPUState) {
            self.v0_per_render.push(state.v[0]);
        }
    }

    impl Input for FakeBackend {
        fn should_close(&self) -> bool {
            self.v0_per_render.len() >= self.frames
        }
    }

    /// 64 copies of `7001` (V0 += 1): valid for several frames of steps.
    fn cpu_with_add_program() -> CPU {
        let mut cpu = CPU::new();
        let program: Vec<u8> = [0x70, 0x01].repeat(64);
        cpu.load_program(&program).expect("program fits");
        cpu
    }

    #[test]
    fn loop_renders_once_per_frame_until_close() {
        let mut cpu = cpu_with_add_program();
        let mut backend = FakeBackend::closing_after(3);
        run_loop(&mut cpu, &mut backend);
        assert_eq!(backend.v0_per_render.len(), 3);
    }

    #[test]
    fn loop_does_not_render_when_closed_from_start() {
        let mut cpu = cpu_with_add_program();
        let mut backend = FakeBackend::closing_after(0);
        run_loop(&mut cpu, &mut backend);
        assert!(backend.v0_per_render.is_empty());
    }

    #[test]
    fn loop_shows_state_after_each_frame_of_steps() {
        let mut cpu = cpu_with_add_program();
        let mut backend = FakeBackend::closing_after(3);
        run_loop(&mut cpu, &mut backend);
        let per_frame = CYCLES_PER_TICK as u8;
        assert_eq!(
            backend.v0_per_render,
            vec![per_frame, per_frame * 2, per_frame * 3]
        );
    }

    #[test]
    fn loop_keeps_rendering_after_cpu_error() {
        // Zeroed memory after the program decodes to an unknown opcode.
        let mut cpu = CPU::new();
        cpu.load_program(&[0x70, 0x01]).expect("program fits");
        let mut backend = FakeBackend::closing_after(3);
        run_loop(&mut cpu, &mut backend);
        assert_eq!(backend.v0_per_render, vec![1, 1, 1]);
    }
}
