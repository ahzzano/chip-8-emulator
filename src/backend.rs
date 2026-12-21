pub mod raylib;

use crate::cpu::CPUState;

/// Shows the CPU's display to the player.
pub trait Graphics {
    fn render(&mut self, state: &CPUState);
}

/// Reads what the player wants from the Backend.
pub trait Input {
    fn should_close(&self) -> bool;
}
