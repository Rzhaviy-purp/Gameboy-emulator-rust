# Gameboy-emulator-rust
## Audio

The emulator includes a first-pass DMG APU implementation with the four Game Boy sound channels (two pulse channels, wave, and noise). The APU is clocked from the emulated 4.194304 MHz clock and emits 48 kHz interleaved stereo PCM samples to the browser. The web frontend plays them through the Web Audio API and includes a sound toggle in the side menu.

This is an initial implementation rather than cycle-perfect audio hardware emulation. Some edge cases (including exact wave-RAM access behavior, analog filtering, and subtle frame-sequencer timing quirks) are not modeled yet.
