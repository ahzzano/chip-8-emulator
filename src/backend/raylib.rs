use ::raylib::{RaylibHandle, RaylibThread, drawing::RaylibDraw, ffi::Color};

use super::{Graphics, Input};
use crate::cpu::CPUState;

const PIXEL_SIZE: i32 = 10;

pub struct RaylibBackend {
    rl: RaylibHandle,
    thread: RaylibThread,
}

impl Default for RaylibBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl RaylibBackend {
    pub fn new() -> Self {
        let (rl, thread) = ::raylib::init()
            .size(640, 480)
            .title("Chip-8 Emulator")
            .build();
        RaylibBackend { rl, thread }
    }
}

impl Graphics for RaylibBackend {
    fn render(&mut self, state: &CPUState) {
        let mut d = self.rl.begin_drawing(&self.thread);
        d.clear_background(Color::BLACK);

        for (y, row) in state.display.iter().enumerate() {
            for (x, &lit) in row.iter().enumerate() {
                if lit {
                    d.draw_rectangle(
                        x as i32 * PIXEL_SIZE,
                        y as i32 * PIXEL_SIZE,
                        PIXEL_SIZE,
                        PIXEL_SIZE,
                        Color::WHITE,
                    );
                }
            }
        }
    }
}

impl Input for RaylibBackend {
    fn should_close(&self) -> bool {
        self.rl.window_should_close()
    }
}
