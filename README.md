<div align="center">

# Game Boy Emulator in Rust

**English** | [Русский](README.ru.md)

[![Play Online](https://img.shields.io/badge/Play_Online-GitHub_Pages-2ea44f?style=for-the-badge&logo=github&logoColor=white)](https://rzhaviy-purp.github.io/Gameboy-emulator-rust/)

![Rust](https://img.shields.io/badge/Rust-%23000000.svg?e&logo=rust&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?logo=webassembly&logoColor=fff)
![MIT License](https://img.shields.io/badge/MIT%20License-FFFFFF)

A Game Boy emulator written in Rust. It runs in the browser on desktop and phones, with no install and no app store.

</div>

> **Early-stage project.** CPU and graphics are checked against community test ROMs, but compatibility with real games has been tested only on a handful of titles. Save frequently.

## Try it

Open the **[online version](https://rzhaviy-purp.github.io/Gameboy-emulator-rust/)** and press **▶ Play the demo** to start Tobu Tobu Girl (a free homebrew platformer). Or press **Add ROMs** and load your own `.gb` or `.gbc` files. They stay in your browser.

## Screenshots

<p align="center">
<a href='https://postimg.cc/94Ck5qQs' target='_blank'><img src='https://i.postimg.cc/94Ck5qQs/image.png' border='0' alt='Pokémon Yellow in widescreen, windowed'></a>
<a href='https://postimg.cc/qhXyfzzJ' target='_blank'><img src='https://i.postimg.cc/qhXyfzzJ/image.png' border='0' alt='Start screen: demo and add-your-own-ROM buttons'></a>
<a href='https://postimg.cc/DJF4cnBK' target='_blank'><img src='https://i.postimg.cc/DJF4cnBK/image.png' border='0' alt='Pokémon Yellow in widescreen, fullscreen'></a>
<a href='https://postimg.cc/wyTTvvwq' target='_blank'><img src='https://i.postimg.cc/wyTTvvwq/image.png' border='0' alt='Super Mario Land (World) 1-2'></a>
</p>
<p align="center">
<sub>1. Pokémon Yellow in widescreen, windowed</sub><br><sub>2. Start screen: demo and add-your-own-ROM buttons</sub><br><sub>3. Pokémon Yellow in widescreen, fullscreen</sub><br><sub>4. Super Mario Land (World) 1-2</sub>
</p>

## What it can do

- **CPU and timing.** A Sharp SM83 core with interrupts, the timer, and the HALT bug. It passes all 11 Blargg `cpu_instrs` tests, the combined ROM, and the instruction and memory timing tests.
- **Graphics.** Background, window, sprites, and palettes. `dmg-acid2` renders correctly.
- **Cartridges.** ROM only, MBC1, MBC3, and MBC5. That covers most classic Game Boy titles, including the Pokémon games from Red to Crystal (with some caveats, see below).
- **Real-time clock.** MBC3 games such as Pokémon Gold, Silver, and Crystal keep counting while the page is closed.
- **Saves.** Battery saves are written automatically and can be downloaded as standard `.sav` files. The clock is stored in the same format as BGB and VBA-M.
- **Save states.** An automatic snapshot every 30 seconds, plus an older one, one from the previous session, and a manual slot. Handy when a game freezes or you forgot to save.
- **Sound.** A first version of the DMG audio unit: two square channels, wave, and noise, played through Web Audio. A volume slider sits below the controls.
- **Game Boy Color.** `.gbc` games run in colour; for `.gb` games that support colour (such as Pokémon Yellow) it is a setting. Colours are corrected to look closer to the real screen. Support is new and not every game has been tested. Save states made in colour and in classic mode are not interchangeable.
- **Widescreen for Pokémon Yellow and Crystal.** Shows more of the map around the normal picture, with four presets up to 288×160 (almost 16:9). Yellow works in classic mode; Crystal (English 1.1) in colour, where characters outside the normal screen are not drawn yet. Experimental: see the warning below.
- **Speed.** 0.5×, 2×, 4×, hold Space to fast-forward or Shift for slow motion. An optional FPS counter shows how the emulator is doing.
- **Slots with previews.** Three manual save-state slots; they and the automatic snapshots show a thumbnail.
- **Gamepad.** D-pad, left stick, A, B, Select, Start; the right trigger fast-forwards.
- **LCD effects.** Ghosting and a pixel grid, turned on in the settings, off by default.
- **Offline.** After the first visit the site opens without a connection and can be installed as an app.
- **Flicker smoothing.** F8 keeps a sprite hidden by the game in place for up to 3 frames; off by default.
- **Library.** Your ROMs are kept in the browser, so you don't pick the file every time.
- **Mobile.** Touch controls, landscape layout, and fullscreen. On iPhone, add the page to your home screen.
- **Languages.** English and Russian, switchable in the settings.

> Widescreen emulation (currently only in Pokémon Yellow and Crystal) is an ⚠️ experimental feature ⚠️. Visual artifacts may occur during camera movement. Use at your own risk, and please, I genuinely urge you to save your game at least every 15 minutes.

## Not yet

Game Boy Advance, MBC2, widescreen for Red, Blue, Gold and Silver, and exact timing for the most demanding games. The plan is in the roadmap.

## How to use

1. Open the page. Use the **⚙** button in the top left to open settings.
2. Press **Add a game (.gb)** and choose one or more files. They are saved in your browser and appear in **My games**.
3. Click a game to start it.

Progress is saved automatically. To move a save to another device, open **Save and go back** → **Move your save to another device** and use **Download** and **Upload**. Clearing the site data in your browser also removes your library and saves, so download a backup first if a game matters to you.

### Controls

| Game Boy | Keyboard | Touch |
| --- | --- | --- |
| D-pad | WASD or arrow keys | on-screen D-pad |
| A | E | A |
| B | Q | B |
| Select | Z | Select |
| Start | X | Start |
| Fast-forward (hold) | Space | — |
| Slow motion (hold) | Shift | — |

Keys follow their physical position, so they work with any keyboard layout.
You can change keybinds in settings.

## ROMs and privacy

The project contains no commercial games and downloads none. Use dumps of cartridges you own. Everything runs locally in your browser: ROMs, saves, and settings are never uploaded anywhere.

The only bundled game is Tobu Tobu Girl, a free homebrew title. Its credits are in [`CREDITS.txt`](CREDITS.txt).

## Build from source

You need Rust with the WebAssembly target.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/gameboy.wasm web/
python3 -m http.server -d web 8000   # open http://localhost:8000
```

Pushing to `main` builds and publishes the site through GitHub Actions (GitHub Pages with source set to GitHub Actions).

### Tests

```sh
cargo test --release
```

The test suite lives in `tests/`: Blargg, dmg-acid2, the clock, save states, and widescreen. Test ROMs are not stored in the repository:

- Put the ROMs from [retrio/gb-test-roms](https://github.com/retrio/gb-test-roms) (`cpu_instrs`) into `roms/`. The tests run each one and look for "Passed".
- Put [`dmg-acid2.gb`](https://github.com/mattcurrie/dmg-acid2) into `roms_visual/`. The test writes the final frame to `target/acid2.ppm` so you can compare it by eye.

## Project layout

| Path | Contents |
| --- | --- |
| `src/cpu.rs` | CPU |
| `src/bus.rs` | memory map, timer, joypad |
| `src/ppu.rs` | graphics |
| `src/apu.rs` | sound |
| `src/cart.rs` | cartridges, bank controllers, real-time clock |
| `src/state.rs` | save states (serialization) |
| `src/widescreen.rs` | widescreen rendering (Pokémon Yellow) |
| `src/wide2.rs` | widescreen rendering (Pokémon Crystal) |
| `src/cgb.rs` | Game Boy Color |
| `src/lib.rs` | functions exported to the browser |
| `web/index.html` | the whole interface |
| `tests/` | Blargg, dmg-acid2, clock, save state, and widescreen tests |

## Acknowledgements

Documentation: [Pan Docs](https://gbdev.io/pandocs). The Pokémon widescreen work relies on the community disassemblies from [pret](https://github.com/pret). Test ROMs: [Shay Green (Blargg)](https://github.com/retrio/gb-test-roms), [Matt Currie (dmg-acid2)](https://github.com/mattcurrie/dmg-acid2). Demo: Tobu Tobu Girl by [Tangram Games](https://github.com/SimonLarsen/tobutobugirl).

## [License](LICENSE)
