## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues (`ahzzano/chip-8-emulator`), through the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Verification

Before finishing or committing, run `.githooks/pre-commit` (fmt, clippy `-D warnings`, tests). Enable it once per clone with `git config core.hooksPath .githooks`.

## Adding an instruction

Implement `TryFrom<u16>` and `Instruction` in `src/cpu/instructions.rs`, register it in `Decoder::default` (`src/cpu/decoder.rs`), and add its opcode to the test there.
