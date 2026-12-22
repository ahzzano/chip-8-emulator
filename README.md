# CHIP-8 Emulator in Rust

## Overview

A small CHIP-8 emulator written in Rust. It loads a `.ch8` ROM, runs it on a 64×32 display and maps the 16-key hex keypad to your keyboard, using [raylib](https://www.raylib.com/) for graphics, sound and input. Use it to play classic CHIP-8 games or as a compact, readable reference for building your own emulator: one file per instruction, tests next to the code, and the reasoning for each quirk choice written down. Don't use it if you need SUPER-CHIP/XO-CHIP extensions, a debugger, or configurable quirks, because none of those exist yet.

## Example

```sh
cargo run --release -- roms/2-ibm-logo.ch8
```

This opens a window and draws the IBM logo. Run it with no argument and a file picker opens instead.

## Getting Started

### Prerequisites

1. Install [Rust](https://www.rust-lang.org/tools/install) (the project uses the 2024 edition, so keep it up to date).
2. Install a C compiler and CMake, which raylib needs to build. On macOS, run `xcode-select --install` and `brew install cmake`.

### Install and run

```sh
git clone https://github.com/ahzzano/chip-8-emulator.git
cd chip-8-emulator
cargo run --release -- roms/2-ibm-logo.ch8
```

### Where things live

- Code: https://github.com/ahzzano/chip-8-emulator
- Issues and specs: [GitHub Issues](https://github.com/ahzzano/chip-8-emulator/issues)
- Design decisions: [`docs/adr/`](docs/adr)
- Terminology: [`GLOSSARY.md`](GLOSSARY.md)
- Test ROMs: [`roms/`](roms)

## Design Goals

- **Readable.** Each instruction is a small type in `src/cpu/instructions/`, and the decoder is a flat list.
- **Testable.** The CPU knows nothing about raylib. A `Backend` trait sits between them, so tests run the emulator with a fake backend.
- **Honest about quirks.** CHIP-8 interpreters disagree on edge cases. Each choice is recorded as an ADR.

## Detailed Usage

```sh
chip-8-emulator [ROM_PATH]
```

If `ROM_PATH` is omitted, a file picker asks for one.

### Keypad

The CHIP-8 keypad maps to the left side of a QWERTY keyboard:

```text
CHIP-8 keypad     Keyboard
1 2 3 C           1 2 3 4
4 5 6 D           Q W E R
7 8 9 E           A S D F
A 0 B F           Z X C V
```

### Behavior

- Runs 10 instructions per frame at 60 frames per second (about 600 instructions per second).
- The delay and sound timers tick once per frame.
- On a CPU error (for example an unknown opcode), the emulator prints `CPU halted: ...` to stderr and freezes the program. The window stays open.
- Opcode `0NNN` (machine-language call) is ignored, as in most modern interpreters.
- `BXNN` jumps to `XNN + VX` (SUPER-CHIP behavior), wrapped to the 4K address space.
- Shift and memory-instruction quirks are explained in [`docs/adr/`](docs/adr).

### Important components

- `Emulator` (`src/lib.rs`): the frame loop. It reads the keypad, steps the CPU, ticks the timers and renders.
- `CPU` (`src/cpu.rs`): registers, memory, stack, timers and display.
- `Decoder` (`src/cpu/decoder.rs`): turns an opcode into an `Instruction`. The first matching decoder wins, so `0NNN` must stay last.
- `Backend` (`src/backend.rs`, `src/backend/raylib.rs`): the platform adapter for graphics, input and sound.

### Code layout

```text
src/
  lib.rs            Emulator and frame loop
  main.rs           entry point
  cpu.rs            CPU state and step
  cpu/decoder.rs    opcode → instruction
  cpu/instructions/ one file per instruction
  backend/          Backend trait and raylib implementation
tests/              ROM-based integration tests
roms/               test ROMs
docs/adr/           architecture decision records
```

### Adding an instruction

1. Implement `TryFrom<u16>` and `Instruction` in `src/cpu/instructions/`.
2. Register it in `Decoder::default`.
3. Add one of its opcodes to the test in `src/cpu/decoder.rs`.

### Checks

```sh
git config core.hooksPath .githooks   # once per clone
.githooks/pre-commit                  # fmt, clippy -D warnings, tests
```

### Limitations and known issues

- Only the original CHIP-8 instruction set is supported (no SUPER-CHIP or XO-CHIP).
- Quirks are fixed, not configurable.
- Instruction speed is a constant and can't be changed at runtime.
- A ROM that fails to load into memory isn't reported to the user.
- Blank memory now executes as `0NNN` no-ops, so a program that runs off its end won't raise an error.
