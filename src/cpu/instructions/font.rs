use crate::cpu;
use crate::cpu::instructions::{DecodeError, Instruction};
use crate::cpu::{CPURegister, FONT_GLYPH_SIZE, FONT_START};

pub struct FontInstruction {
    reg_x: CPURegister,
}

// FX29: I = address of the font sprite for the low nibble of VX
impl Instruction for FontInstruction {
    fn execute(&self, ctx: &mut cpu::Context) -> Result<(), cpu::CPUError> {
        let digit = (ctx.state.v[self.reg_x.get() as usize] & 0xF) as usize;
        ctx.state.i = (FONT_START + digit * FONT_GLYPH_SIZE) as u16;
        Ok(())
    }
}

// FX29: I = font sprite for VX
impl TryFrom<u16> for FontInstruction {
    type Error = DecodeError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        let unknown = || DecodeError::UnknownOpcode(value);
        if value & 0xF0FF != 0xF029 {
            return Err(unknown());
        }
        let reg_x = CPURegister::new(((value >> 8) & 0xF) as u8).map_err(|_| unknown())?;
        Ok(FontInstruction { reg_x })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::instructions::DrawInstruction;

    #[test]
    fn font_is_loaded_at_font_start() {
        let mut cpu = cpu::CPU::new();
        let mem = &cpu.context().state.memory;
        assert_eq!(
            mem[FONT_START..FONT_START + 5],
            [0xF0, 0x90, 0x90, 0x90, 0xF0]
        ); // 0
        let f = FONT_START + 0xF * FONT_GLYPH_SIZE;
        assert_eq!(mem[f..f + 5], [0xF0, 0x80, 0xF0, 0x80, 0x80]); // F
    }

    #[test]
    fn font_decodes_fx29_and_points_i_at_glyph() {
        let font = FontInstruction::try_from(0xF329).unwrap();
        assert_eq!(font.reg_x.get(), 0x3);
        assert!(FontInstruction::try_from(0xF32A).is_err());
        assert!(FontInstruction::try_from(0xE329).is_err());

        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[3] = 0xA;
        font.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.i as usize, FONT_START + 0xA * 5);

        // only the low nibble counts
        cpu.context().state.v[3] = 0x1B;
        font.execute(&mut cpu.context()).unwrap();
        assert_eq!(cpu.context().state.i as usize, FONT_START + 0xB * 5);
    }

    #[test]
    fn font_sprite_draws_the_digit() {
        let mut cpu = cpu::CPU::new();
        cpu.context().state.v[1] = 0;
        FontInstruction::try_from(0xF129)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        // DXY5 with V0, V0 draws glyph "0" at the origin
        DrawInstruction::try_from(0xD005)
            .unwrap()
            .execute(&mut cpu.context())
            .unwrap();
        let d = cpu.context().state.display;
        assert!(d[0][0] && d[0][3] && !d[1][1] && d[4][0]);
    }
}
