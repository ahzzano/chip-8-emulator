# Spec: Playable CHIP-8 emulator with a raylib frontend

Triage label (when published to a tracker): `ready-for-agent`

## Problem Statement

The emulator has a CPU, a decoder and instructions, but nothing a person can run. `main` just loops forever with no ROM, no window, no keyboard input and no sound. The user cannot load a CHIP-8 game, see its output, play it, or inspect what the CPU is doing.

## Solution

A Mac-only desktop app. It opens a window that shows the 64x32 display scaled up, with a read-only register panel beside it. The user picks a ROM at startup (command-line argument) or at any time (native file dialog), plays it with the keyboard, and hears the beep when the sound timer is active. If the CPU hits an error, the emulator freezes and shows the error in the window, and the user can open another ROM without restarting.

The CPU core stays independent of any graphics library. The frontend only reads state from the core and writes key state into it.

## User Stories

1. As a player, I want to start the emulator with a ROM path on the command line, so that I can launch a game directly.
2. As a player, I want to start the emulator with no arguments and still get a working window, so that I can choose a ROM afterwards.
3. As a player, I want to press a key to open a native macOS file dialog, so that I can pick a ROM without typing a path.
4. As a player, I want the file dialog to load the chosen ROM and reset the emulator, so that a new game starts from a clean state.
5. As a player, I want cancelling the file dialog to leave the current game untouched, so that I don't lose progress by accident.
6. As a player, I want to see the 64x32 display scaled up so each CHIP-8 pixel is clearly visible, so that I can actually read the game.
7. As a player, I want lit pixels and unlit pixels to have clearly different colours, so that sprites are easy to see.
8. As a player, I want the display to update every frame, so that animation looks smooth.
9. As a player, I want the standard `1234 / QWER / ASDF / ZXCV` keys mapped to the CHIP-8 keypad, so that games are playable with muscle memory from other emulators.
10. As a player, I want a key to count as pressed only while it is held down, so that games see accurate input.
11. As a player, I want multiple keys to work at the same time, so that games using two or more keys are playable.
12. As a player, I want to hear a beep while the sound timer is above zero, so that games with audio cues work.
13. As a player, I want the beep to stop when the sound timer reaches zero, so that it doesn't drone on.
14. As a player, I want the game to run at a consistent speed regardless of how fast my Mac is, so that gameplay feels right.
15. As a player, I want the delay and sound timers to tick at 60 Hz, so that timing-based games behave correctly.
16. As a player, I want the emulator to run about 10 CPU steps per frame by default, so that most ROMs run at a playable speed.
17. As a player, I want a clear red error message in the window when the CPU hits an unknown opcode or other error, so that I know why the game stopped.
18. As a player, I want the emulator to freeze (not crash) on a CPU error, so that I can still use the window afterwards.
19. As a player, I want to open a different ROM after an error, so that I don't need to restart the app.
20. As a player, I want a bad ROM path on the command line to show a clear message, so that I can tell it was a typo.
21. As a player, I want a ROM that is too large for CHIP-8 memory to be rejected with a clear message, so that it doesn't corrupt state or panic.
22. As a developer, I want a read-only register panel showing V0–VF, so that I can watch the general-purpose registers.
23. As a developer, I want the panel to show I, PC and SP, so that I can follow control flow and memory access.
24. As a developer, I want the panel to show the delay and sound timers, so that I can debug timing issues.
25. As a developer, I want the register values shown in hexadecimal, so that they match how CHIP-8 programs are written.
26. As a developer, I want the panel to update live every frame, so that I see state as the program runs.
27. As a developer, I want the core to expose its state through a read-only accessor, so that the frontend can draw it without being able to corrupt it.
28. As a developer, I want the core to have no dependency on raylib or the file-dialog crate, so that I can recompile for Windows or Linux, or swap the frontend, later.
29. As a developer, I want a single-step API on the core, so that tests and the frontend both drive the CPU the same way.
30. As a developer, I want a ROM loader on the core that places the program at the standard start address, so that programs run exactly as CHIP-8 expects.
31. As a developer, I want a separate timer tick on the core, so that timer speed is decoupled from instruction speed.
32. As a developer, I want key state stored in the core, so that the key-skip and key-wait instructions can read it.
33. As a developer, I want the core testable end-to-end with no window, so that CI and local tests run headless.
34. As a developer, I want the registers to be editable from the panel (stretch goal), so that I can experiment and debug by poking state.
35. As a developer, I want editing to be click-to-select, then type hex, so that it is quick to use. (stretch goal)
36. As a developer, I want the emulator to build with a plain `cargo build` on macOS, so that setup is easy. (needs cmake, which is installed)

## Implementation Decisions

- **Frontend library:** raylib, through the `raylib` crate (6.x). It covers windowing, pixel drawing, keyboard input and audio with very little code. GPUI was considered and rejected: a retained-mode UI framework is heavy for a pixel grid, adds compile time and API churn, and has no audio.
- **File picker:** the `rfd` crate for the native macOS open dialog.
- **Platform:** macOS only for now. No platform-specific code is written, so a Windows or Linux recompile should work later.
- **Core and frontend boundary:** the core library has no graphics, audio or dialog types. The frontend binary is the only code that uses raylib and `rfd`. The frontend reads display, registers and timers from the core and writes key state into it.
- **Core additions:**
  - delay timer and sound timer on the CPU state
  - a 16-entry key-state array on the CPU state
  - a ROM loader that copies bytes to the program start address and resets state
  - a single-step operation (fetch, decode, execute one instruction)
  - a timer-tick operation (decrements both timers if above zero)
  - a read-only state accessor
  - the existing infinite `run()` loop is removed or reduced to a thin wrapper, because the frontend now drives execution
- **Main loop:** fixed 60 FPS. Each frame: read keys into the core, run about 10 steps (tunable constant), tick timers once, draw the display and the panel, play or stop the beep from the sound timer.
- **Window layout:** the display is drawn at 10x (640x320). The register panel sits on the right. The window is about 900x320.
- **Register panel:** read-only live text in hexadecimal: V0–VF, I, PC, SP, delay timer, sound timer. No widget library.
- **ROM selection:** pressing `O` opens the native dialog. A command-line argument loads a ROM at startup. Cancelling the dialog changes nothing.
- **Keypad mapping:** `1 2 3 4 / Q W E R / A S D F / Z X C V` maps to the CHIP-8 keys `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`.
- **Error handling:** an unknown opcode, a stack error or any CPU error freezes execution and shows the error in red text in the window. Pressing `O` still works and starts a fresh ROM. File-read errors and oversized ROMs are reported in the window or on stderr (not a panic).
- **Stretch goal (separate, later):** editable registers through click-to-select and hex typing. It is not required for the first working version and must not block it.
- **Sequencing note:** the core additions are planned for the next coding session, before the frontend work.
- **Existing quirk, noted not changed:** `fetch` does not advance `pc`. This should be settled when the instructions are wired into `step`.

## Testing Decisions

- **What makes a good test:** it checks external behaviour only. It loads a program, drives the core through its public API, and asserts on observable state (registers, display, timers). It never asserts on internal fields or implementation details.
- **One seam:** the public core API (load ROM, step, tick timers, set keys, read state). No test touches raylib, `rfd`, the window, the audio device or the keymap.
- **What gets tested:**
  - loading a ROM puts its bytes at the program start address and resets state
  - stepping a small hand-assembled program produces the expected register, display and timer state
  - an end-to-end program (for example one that draws a sprite) produces the expected display
  - timers decrement on tick, stop at zero and never underflow
  - key state is visible to the key-skip and key-wait instructions
  - an unknown opcode returns an error and does not corrupt state
  - an oversized ROM is rejected
- **Not tested (glue):** pixel drawing, the beep, the file dialog, the key mapping and the register-panel layout. These are verified by running the app.
- **Prior art:** the codebase has unit tests alongside the code (`#[cfg(test)]` modules in the CPU, instructions and types modules). New tests follow the same style. There is no `tests/` directory yet, and the end-to-end tests can live there as the first integration tests.

## Out of Scope

- Windows and Linux builds (a recompile later, but not tested or supported now)
- Editable registers (stretch goal, after the first ROM runs)
- Pause, step and breakpoint controls, memory viewer, disassembler
- Save states, rewind, ROM library or recent-files list
- In-window ROM browser (the native dialog only)
- Configurable key mappings, colours, scaling or speed in the UI
- Quirk toggles for the different CHIP-8 variants (SUPER-CHIP, XO-CHIP)
- Adding GPUI or any second frontend

## Further Notes

- There is no domain glossary or ADR in the repo, so the vocabulary follows the code: CPU, CPUState, Instruction, Display.
- Unverified assumption: `rfd` and raylib both need the main thread on macOS. The expected approach is raylib on the main thread with the dialog blocking while it is open, but it should be confirmed when building.
- Unverified assumption: raylib 6.0 audio needs no extra setup beyond initialising the audio device.
- The spec has not been published to an issue tracker. The repo has no git remote, and the tracker setup (`/setup-matt-pocock-skills`) has not been run.
