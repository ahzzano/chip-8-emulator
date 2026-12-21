# FX55 / FX65 leave I unchanged

`MemoryInstruction` stores/loads V0..=VX at I without modifying I (modern behaviour).

The original COSMAC VIP incremented I by X+1. Some older ROMs depend on that. Accesses past the end of memory return `CPUError::MemoryOutOfBounds` rather than wrapping or panicking.
