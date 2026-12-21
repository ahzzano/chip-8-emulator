use raylib::{RaylibHandle, RaylibThread, drawing::RaylibDraw, ffi::Color};

use crate::cpu;

const PIXEL_SIZE: i32 = 10;

pub struct Graphics {
    rl: RaylibHandle,
    thread: RaylibThread,
}

impl Default for Graphics {
    fn default() -> Self {
        Self::new()
    }
}

impl Graphics {
    pub fn new() -> Self {
        let (rl, thread) = raylib::init()
            .size(640, 480)
            .title("Chip-8 Emulator")
            .build();
        Graphics { rl, thread }
    }

    pub fn render(&mut self, ctx: cpu::Context) {
        let mut d = self.rl.begin_drawing(&self.thread);
        d.clear_background(Color::BLACK);

        for (y, row) in ctx.state.display.iter().enumerate() {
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

    pub fn should_close(&self) -> bool {
        self.rl.window_should_close()
    }
}
