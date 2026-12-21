use chip_8_emulator::Emulator;

fn main() -> Result<(), chip_8_emulator::RunError> {
    let mut emu = Emulator::new()?;
    emu.run_loop();
    Ok(())
}
