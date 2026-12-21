pub mod cpu;
pub mod types;

pub fn run() {
    let mut cpu = cpu::CPU::new();
    loop {
        // fetch, decode, exec loop
        let pc = cpu.fetch();
        let instruction = cpu.decode(pc);
        cpu.execute(instruction);
    }
}
