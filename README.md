<div align="center">

# Game Boy Emulator in Rust

**English** | [Русский](README.ru.md)

[![Play Online](https://img.shields.io/badge/Play_Online-GitHub_Pages-2ea44f?style=for-the-badge&logo=github&logoColor=white)](https://rzhaviy-purp.github.io/Gameboy-emulator-rust/)

<div align="center">
  
![Rust](https://img.shields.io/badge/Rust-%23000000.svg?e&logo=rust&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?logo=webassembly&logoColor=fff)
![MIT License](https://img.shields.io/badge/MIT%20License-FFFFFF)

</div>

A Game Boy (DMG) emulator written in Rust, compiled to WebAssembly and running directly in your browser on desktop and mobile.

</div>

> Early-stage project. It is tested with Blargg's CPU tests and dmg-acid2, but compatibility with real games has not been tested broadly.

## Features

- Sharp SM83 CPU with interrupts and timer. Passes all 11 Blargg `cpu_instrs` tests and the combined ROM.
- Graphics: background, window, sprites and palettes (renders `dmg-acid2` correctly).
- Cartridges: ROM only, MBC1, MBC3 and MBC5.
- Real-time clock for MBC3 cartridges (Pokémon Gold, Silver, Crystal). It keeps counting while the page is closed.
- Battery saves, stored in the browser and exportable as standard `.sav` files (the clock is stored in the same format as in BGB and VBA-M).
- Sound: a first version of the DMG audio unit (two square channels, wave and noise) through Web Audio. Expect imperfections.
- Touch controls for phones and keyboard controls for desktop.
- ROM library kept in the browser, so you do not have to pick the file again.
- Save states: an automatic snapshot every 30 seconds plus an older one, a previous-session one and a manual slot, so you can roll back if a game freezes or you forgot to save.
- Fast-forward (2×, 4×, or hold Space) and an optional FPS counter.
- Interface in English and Russian (switch in the side menu).
- Widescreen rendering support (e.g., for Pokémon Yellow).
> Widescreen emulation (currently only supported in Pokémon Yellow) is an ⚠️ experimental feature ⚠️. Visual artifacts may occur during camera movement. Use at your own risk, and please, I genuinely urge you to save your game at least every 15 minutes.

Not supported yet: Game Boy Color, Game Boy Advance, MBC2, accurate timing for tricky games.

## How to use

1. Open the page and the side menu (☰, or hover the left edge on desktop).
2. Press **Add ROMs** and choose one or more `.gb` files. They are stored in your browser and listed in the library.
3. Click a game in the list to start it.

Progress in games with a battery is saved automatically. Use **Download** and **Upload** in the menu to back up a save or move it to another device. Clearing the site data in your browser removes the library and the saves.

### Controls

| Game Boy | Keyboard | Touch |
| --- | --- | --- |
| D-pad | WASD or arrow keys | on-screen d-pad |
| A | E | A |
| B | Q | B |
| Select | Z | Select |
| Start | X | Start |

Keys are matched by physical position, so they work with any keyboard layout.

## ROMs and privacy

No games are included and none are downloaded. Use dumps of cartridges you own. Everything runs locally in your browser: ROMs, saves and settings are never uploaded anywhere.

## Build from source

You need Rust with the WebAssembly target.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/gameboy.wasm web/
python3 -m http.server -d web 8000   # open http://localhost:8000
```

Pushing to `main` builds and publishes the site with GitHub Actions (GitHub Pages, source set to GitHub Actions).

### Tests

```sh
cargo test --release
```

Includes automated tests in `tests/` (`blargg.rs`, `acid2.rs`, `widescreen.rs`, `state.rs`, `rtc.rs`).

Test ROMs are not stored in the repository:

- Put the ROMs from [retrio/gb-test-roms](https://github.com/retrio/gb-test-roms) (`cpu_instrs`) into `roms/`. The test runs each of them and checks for "Passed".
- Put [`dmg-acid2.gb`](https://github.com/mattcurrie/dmg-acid2) into `roms_visual/`. The test writes the final frame to `target/acid2.ppm` for visual comparison.

## Project layout

| Path | Contents |
| --- | --- |
| `src/cpu.rs` | CPU |
| `src/bus.rs` | memory map, timer, joypad |
| `src/ppu.rs` | graphics |
| `src/apu.rs` | sound |
| `src/cart.rs` | cartridges and bank controllers |
| `src/rtc.rs` | real-time clock (MBC3) |
| `src/state.rs` | save states (serialization) |
| `src/widescreen.rs` | widescreen rendering (Pokémon Yellow) |
| `src/lib.rs` | functions exported to the browser |
| `web/index.html` | the whole interface |
| `tests/` | Blargg, dmg-acid2, and widescreen tests |

## Acknowledgements

Documentation: [Pan Docs](https://gbdev.io/pandocs). Test ROMs: [Shay Green (Blargg)](https://github.com/retrio/gb-test-roms), [Matt Currie (dmg-acid2)](https://github.com/mattcurrie/dmg-acid2).

## [License](LICENSE)
