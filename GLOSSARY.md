# CHIP-8 Emulator

A CHIP-8 virtual machine that runs ROMs and presents them to a person through a platform library.

## Language

**Backend**:
The platform adapter that shows the **CPU**'s display, plays its sound and reads the player's input. Raylib is the only Backend today.
_Avoid_: Frontend, UI, platform layer

**Keypad**:
The 16 CHIP-8 keys and which of them are held down right now. The **Backend** produces it from physical keys; the **CPU** only reads it.
_Avoid_: Keyboard, key state
