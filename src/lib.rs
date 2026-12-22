pub mod backend;
pub mod cpu;
pub mod types;

use std::{
    env, fs, io,
    path::PathBuf,
    process,
    thread::sleep,
    time::{Duration, Instant},
};

use cpu::{CPU, CPUError};

use backend::raylib::RaylibBackend;

use crate::backend::Backend;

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

pub struct Emulator<B: Backend> {
    cycles_per_tick: u32,
    tick: Duration,
    backend: B,
    cpu: CPU,
}

impl Emulator<RaylibBackend> {
    pub fn new() -> Result<Self, RunError> {
        let args: Vec<String> = env::args().collect();
        let file_path = match args.get(1) {
            Some(path) => PathBuf::from(path),
            None => match rfd::FileDialog::new()
                .set_title("Select a CHIP-8 ROM")
                .pick_file()
            {
                Some(path) => path,
                None => {
                    eprintln!("No ROM selected. Usage: {} <file_path>", args[0]);
                    process::exit(1);
                }
            },
        };

        let bytes: Vec<u8> = fs::read(&file_path).map_err(RunError::FileError)?;

        let mut cpu = cpu::CPU::new();
        let _ = cpu.load_program(&bytes);

        let backend = RaylibBackend::new();

        Ok(Self {
            cycles_per_tick: CYCLES_PER_TICK,
            tick: TICK,
            cpu,
            backend,
        })
    }
}

impl<B: Backend> Emulator<B> {
    pub fn run_frame(&mut self) -> Result<(), CPUError> {
        let keypad = self.backend.get_input();
        for _ in 0..self.cycles_per_tick {
            self.cpu.step(&keypad)?;
        }
        let _ = self.cpu.tick_timers();
        Ok(())
    }

    pub fn run_loop(&mut self) {
        let mut halted = false;
        while !self.backend.should_close() {
            let start = Instant::now();
            if !halted && let Err(e) = self.run_frame() {
                eprintln!("CPU halted: {e:?}");
                halted = true;
            }

            self.backend.render(self.cpu.state());
            sleep(self.tick.saturating_sub(start.elapsed()));
        }
    }
}

const CYCLES_PER_TICK: u32 = 10;
const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);

pub fn run_frame(cpu: &mut CPU) -> Result<(), CPUError> {
    for _ in 0..CYCLES_PER_TICK {
        cpu.step(&[false; 16])?;
    }
    let _ = cpu.tick_timers();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{Graphics, Input, Keypad};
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

    impl Keypad for FakeBackend {
        fn get_input(&self) -> [bool; 16] {
            [false; 16]
        }
    }

    fn emulator(cpu: CPU, backend: FakeBackend) -> Emulator<FakeBackend> {
        Emulator {
            cycles_per_tick: CYCLES_PER_TICK,
            tick: TICK,
            backend,
            cpu,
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
        let mut emu = emulator(cpu_with_add_program(), FakeBackend::closing_after(3));
        emu.run_loop();
        assert_eq!(emu.backend.v0_per_render.len(), 3);
    }

    #[test]
    fn loop_does_not_render_when_closed_from_start() {
        let mut emu = emulator(cpu_with_add_program(), FakeBackend::closing_after(0));
        emu.run_loop();
        assert!(emu.backend.v0_per_render.is_empty());
    }

    #[test]
    fn loop_shows_state_after_each_frame_of_steps() {
        let mut emu = emulator(cpu_with_add_program(), FakeBackend::closing_after(3));
        emu.run_loop();
        let per_frame = CYCLES_PER_TICK as u8;
        assert_eq!(
            emu.backend.v0_per_render,
            vec![per_frame, per_frame * 2, per_frame * 3]
        );
    }

    #[test]
    fn loop_keeps_rendering_after_cpu_error() {
        // Zeroed memory after the program decodes to an unknown opcode.
        let mut cpu = CPU::new();
        cpu.load_program(&[0x70, 0x01]).expect("program fits");
        let mut emu = emulator(cpu, FakeBackend::closing_after(3));
        emu.run_loop();
        assert_eq!(emu.backend.v0_per_render, vec![1, 1, 1]);
    }
}
