use ::raylib::{
    RaylibHandle, RaylibThread,
    drawing::RaylibDraw,
    ffi::{Color, KeyboardKey},
};
use raylib::prelude::*;

use super::{Graphics, Input};
use crate::{backend::Keypad, cpu::CPUState};

pub struct RaylibBackend {
    rl: RaylibHandle,
    thread: RaylibThread,
    texture: RenderTexture2D,
}

impl Default for RaylibBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl RaylibBackend {
    pub fn new() -> Self {
        let (mut rl, thread) = ::raylib::init()
            .size(640, 480)
            .title("Chip-8 Emulator")
            .build();
        let texture = rl
            .load_render_texture(&thread, 64, 32)
            .expect("Failed to create render texture");

        RaylibBackend {
            rl,
            thread,
            texture,
        }
    }
}

impl Graphics for RaylibBackend {
    fn render(&mut self, state: &CPUState) {
        let mut d = self.rl.begin_drawing(&self.thread);
        d.clear_background(Color::BLACK);
        let copy: Vec<[u8; 4]> = state
            .display
            .iter()
            .flatten()
            .map(|v| if *v { Color::WHITE } else { Color::BLACK })
            .map(|p| [p.r, p.g, p.b, p.a])
            .collect();

        let _ = self.texture.update_texture(copy.as_flattened());
        d.draw_texture_ex(&self.texture, Vector2::ZERO, 0.0, 10.0, Color::WHITE);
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
