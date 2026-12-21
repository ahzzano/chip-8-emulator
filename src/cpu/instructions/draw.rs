use std::ops::Add;

use crate::cpu;
use crate::cpu::CPURegister;
use crate::cpu::instructions::{DecodeError, Instruction};
use crate::types::Bitmap8;

pub struct DrawInstruction {
    x_register: CPURegister,
    y_register: CPURegister,
    rows: u8,
}

impl Instruction for DrawInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let x = ctx.state.v[self.x_register.get() as usize] & 63;
        let y = ctx.state.v[self.y_register.get() as usize] & 31;
        ctx.state.v[0xF] = 0;

        let i = ctx.state.i;

        if self.rows == 0 {
            return Ok(());
        }

        for row in 0..self.rows {
            let sprite_loc = ctx.state.memory[(i + row as u16) as usize];
            let bitmap = Bitmap8::from(sprite_loc);

            for (idx, value) in bitmap.into_iter().enumerate() {
                let px = x.add(idx as u8) as usize;
                let py = y.add(row) as usize;

                if px >= 64 || py >= 32 {
                    continue;
                }

                let curr_value = &mut ctx.state.display[py][px];

                if *curr_value && value {
                    ctx.state.v[0xF] = 1;
                }

                *curr_value ^= value;

                if x.add(idx as u8) == 64 {
                    break;
                }
            }
            if y.add(row) == 32 {
                break;
            }
        }

        Ok(())
    }
}

// DXYN: draw N rows of the sprite at I to (Vx, Vy)
impl TryFrom<u16> for DrawInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 != 0xD000 {
            return Err(DecodeError::UnknownOpcode(value));
        }
        let x_register = CPURegister::new(((value >> 8) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        let y_register = CPURegister::new(((value >> 4) & 0xF) as u8)
            .map_err(|_| DecodeError::UnknownOpcode(value))?;
        Ok(DrawInstruction {
            x_register,
            y_register,
            rows: (value & 0xF) as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- DXYN (draw) ---------------------------------------------------

    const SPRITE_ADDR: u16 = 0x300;

    /// Loads `sprite` into memory at I, puts (vx, vy) in V1/V2 and runs DXYN with V1, V2.
    fn draw(cpu: &mut cpu::CPU, vx: u8, vy: u8, sprite: &[u8]) {
        let state = &mut *cpu.context().state;
        state.i = SPRITE_ADDR;
        state.v[1] = vx;
        state.v[2] = vy;
        for (offset, byte) in sprite.iter().enumerate() {
            state.memory[SPRITE_ADDR as usize + offset] = *byte;
        }
        let draw = DrawInstruction {
            x_register: CPURegister::new(1).unwrap(),
            y_register: CPURegister::new(2).unwrap(),
            rows: sprite.len() as u8,
        };
        draw.execute(&mut cpu.context()).unwrap();
    }

    fn lit_pixels(cpu: &mut cpu::CPU) -> Vec<(usize, usize)> {
        let display = cpu.context().state.display;
        let mut lit = Vec::new();
        for (y, row) in display.iter().enumerate() {
            for (x, &on) in row.iter().enumerate() {
                if on {
                    lit.push((x, y));
                }
            }
        }
        lit
    }

    #[test]
    fn draw_happy_path_draws_sprite_at_position() {
        let mut cpu = cpu::CPU::new();
        // XXXX
        // X..X
        draw(&mut cpu, 4, 2, &[0b1111_0000, 0b1001_0000]);

        assert_eq!(
            lit_pixels(&mut cpu),
            vec![(4, 2), (5, 2), (6, 2), (7, 2), (4, 3), (7, 3)]
        );
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_does_not_modify_vx_vy_or_i() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 4, 2, &[0xFF]);
        let state = cpu.context().state;
        assert_eq!((state.v[1], state.v[2], state.i), (4, 2, SPRITE_ADDR));
    }

    #[test]
    fn draw_same_sprite_twice_erases_it_and_sets_vf() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 10, 5, &[0b1010_1010]);
        draw(&mut cpu, 10, 5, &[0b1010_1010]);

        assert!(lit_pixels(&mut cpu).is_empty());
        assert_eq!(cpu.context().state.v[0xF], 1);
    }

    #[test]
    fn draw_xors_over_existing_pixels_without_collision() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 0, 0, &[0b1000_0000]);
        draw(&mut cpu, 0, 0, &[0b0100_0000]);

        assert_eq!(lit_pixels(&mut cpu), vec![(0, 0), (1, 0)]);
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_resets_vf_when_there_is_no_collision() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[0xF] = 1;
        draw(&mut cpu, 0, 0, &[0xFF]);
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_with_zero_rows_does_nothing() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 0, 0, &[]);
        assert!(lit_pixels(&mut cpu).is_empty());
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_start_position_wraps_modulo_screen_size() {
        let mut cpu = cpu::CPU::new();
        // x = 64 + 3 -> 3, y = 32 + 1 -> 1
        draw(&mut cpu, 64 + 3, 32 + 1, &[0b1000_0000]);
        assert_eq!(lit_pixels(&mut cpu), vec![(3, 1)]);
    }

    #[test]
    fn draw_clips_at_right_edge_instead_of_wrapping() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 60, 0, &[0xFF]);

        assert_eq!(
            lit_pixels(&mut cpu),
            vec![(60, 0), (61, 0), (62, 0), (63, 0)]
        );
    }

    #[test]
    fn draw_clips_at_bottom_edge_instead_of_wrapping() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 0, 30, &[0b1000_0000; 4]);

        assert_eq!(lit_pixels(&mut cpu), vec![(0, 30), (0, 31)]);
    }

    #[test]
    fn draw_clips_at_bottom_right_corner() {
        let mut cpu = cpu::CPU::new();
        draw(&mut cpu, 63, 31, &[0xFF, 0xFF]);

        assert_eq!(lit_pixels(&mut cpu), vec![(63, 31)]);
    }

    #[test]
    fn draw_clipped_pixels_do_not_count_as_collisions() {
        let mut cpu = cpu::CPU::new();
        // Pixel (0, 0) is lit; a sprite hanging off the right edge must not "hit" it.
        draw(&mut cpu, 0, 0, &[0b1000_0000]);
        draw(&mut cpu, 62, 10, &[0xFF]);
        assert_eq!(cpu.context().state.v[0xF], 0);
    }

    #[test]
    fn draw_decodes_dxyn() {
        let draw = DrawInstruction::try_from(0xD1A5).unwrap();
        assert_eq!(draw.x_register.get(), 0x1);
        assert_eq!(draw.y_register.get(), 0xA);
        assert_eq!(draw.rows, 5);
        assert!(DrawInstruction::try_from(0xC1A5).is_err());
    }
}
