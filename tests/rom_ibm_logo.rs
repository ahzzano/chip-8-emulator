use chip_8_emulator::{
    cpu::{CPU, DISPLAY_HEIGHT, DISPLAY_WIDTH},
    run_frame,
};

const FRAMES: usize = 10;

fn render_ascii(display: &[[bool; DISPLAY_WIDTH]; DISPLAY_HEIGHT]) -> String {
    display
        .iter()
        .map(|row| {
            row.iter()
                .map(|&lit| if lit { '#' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn ibm_logo_rom_draws_the_logo() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/roms/2-ibm-logo.ch8"))
        .expect("rom is readable");
    let mut cpu = CPU::new();
    cpu.load_program(&rom).expect("rom fits");

    for _ in 0..FRAMES {
        run_frame(&mut cpu).expect("rom runs without a CPU error");
    }

    let expected = include_str!("golden/ibm_logo.txt").trim_end();
    assert_eq!(render_ascii(&cpu.state().display), expected);
}
