# 8XY6 / 8XYE shift VX in place

`ArithmeticInstruction` right/left shifts operate on VX and ignore VY, with VF set to the bit shifted out (CHIP-48 / SUPER-CHIP behaviour).

The original COSMAC VIP copied VY into VX before shifting. Some ROMs depend on that; most modern ROMs and test suites expect the in-place behaviour. Revisit if a ROM misbehaves around shifts.
