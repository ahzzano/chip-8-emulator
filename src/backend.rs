pub mod raylib;

use crate::cpu::CPUState;

pub trait Graphics {
    fn render(&mut self, state: &CPUState);
}

pub trait Input {
    fn should_close(&self) -> bool;
}

pub trait Keypad {
    fn get_input(&self) -> [bool; 16];
}

pub trait Sound {
    fn toggle_beep(&mut self) -> bool;
}

pub trait Backend: Graphics + Input + Keypad {}
impl<T: Graphics + Input + Keypad> Backend for T {}
