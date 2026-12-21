use ::raylib::{
    RaylibHandle, RaylibThread,
    drawing::RaylibDraw,
    ffi::{Color, KeyboardKey},
};

use super::{Graphics, Input};
use crate::{backend::Keypad, cpu::CPUState};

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

/// Physical key for each CHIP-8 key, indexed by CHIP-8 key value (0x0-0xF).
/// Layout: 1234 / QWER / ASDF / ZXCV maps to 123C / 456D / 789E / A0BF.
const KEY_MAP: [KeyboardKey; 16] = [
    KeyboardKey::KEY_X,     // 0
    KeyboardKey::KEY_ONE,   // 1
    KeyboardKey::KEY_TWO,   // 2
    KeyboardKey::KEY_THREE, // 3
    KeyboardKey::KEY_Q,     // 4
    KeyboardKey::KEY_W,     // 5
    KeyboardKey::KEY_E,     // 6
    KeyboardKey::KEY_A,     // 7
    KeyboardKey::KEY_S,     // 8
    KeyboardKey::KEY_D,     // 9
    KeyboardKey::KEY_Z,     // A
    KeyboardKey::KEY_C,     // B
    KeyboardKey::KEY_FOUR,  // C
    KeyboardKey::KEY_R,     // D
    KeyboardKey::KEY_F,     // E
    KeyboardKey::KEY_V,     // F
];

impl Keypad for RaylibBackend {
    fn get_input(&self) -> [bool; 16] {
        KEY_MAP.map(|key| self.rl.is_key_down(key))
    }
}
