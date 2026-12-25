<div align="center">

# Эмулятор Game Boy на Rust

[English](README.md) | **Русский**

[![Play Online](https://img.shields.io/badge/Play_Online-GitHub_Pages-2ea44f?style=for-the-badge&logo=github&logoColor=white)](https://rzhaviy-purp.github.io/Gameboy-emulator-rust/)

<div align="center">
  
![Rust](https://img.shields.io/badge/Rust-%23000000.svg?e&logo=rust&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?logo=webassembly&logoColor=fff)
![MIT License](https://img.shields.io/badge/MIT%20License-FFFFFF)

</div>

A Game Boy (DMG) emulator written in Rust, compiled to WebAssembly and running directly in your browser on desktop and mobile.

</div>

> Проект на ранней стадии. Он проверен тестами Blargg и dmg-acid2, но совместимость с настоящими играми проверена мало.

## Возможности

- Процессор Sharp SM83 с прерываниями и таймером. Проходит все 11 тестов Blargg `cpu_instrs` и сводную ромку.
- Графика: фон, окно, спрайты, палитры (`dmg-acid2` рисуется верно).
- Картриджи: без банков, MBC1, MBC3 и MBC5.
- Часы реального времени для картриджей MBC3 (Pokémon Gold, Silver, Crystal). Идут и пока страница закрыта.
- Сохранения по батарейке: хранятся в браузере и экспортируются в стандартные файлы `.sav` (часы хранятся в том же формате, что в BGB и VBA-M).
- Звук: первая версия аудиоблока DMG (два прямоугольных канала, волновой и шумовой) через Web Audio. Возможны неточности.
- Сенсорное управление для телефона и клавиатура для компьютера.
- Библиотека ромок в браузере, чтобы не выбирать файл каждый раз.
- Состояния игры: автоснимок каждые 30 секунд, ещё один постарше, «прошлый сеанс» и ручная ячейка. Можно откатиться, если игра зависла или ты забыл сохраниться.
- Ускорение (2×, 4× или пробел) и необязательный счётчик FPS.
- Интерфейс на русском и английском (переключатель в боковом меню).
- Поддержка широкоформатного режима (например, для Pokémon Yellow).
>Ширик пока что не работает из-за недостатка пары файлов

Пока нет: Game Boy Color, Game Boy Advance, MBC2, точных таймингов для капризных игр.
## Как пользоваться

1. Открой страницу и боковое меню (☰, на ПК можно навести мышь на левый край).
2. Нажми **Добавить ромки** и выбери один или несколько файлов `.gb`. Они сохранятся в браузере и появятся в библиотеке.
3. Нажми на игру в списке, чтобы запустить.

Прогресс в играх с батарейкой сохраняется сам. Кнопки **Скачать** и **Загрузить** в меню нужны для резервной копии или переноса сохранения на другое устройство. Если очистить данные сайта в браузере, пропадут и библиотека, и сохранения.

### Управление

| Game Boy | Клавиатура | Сенсор |
| --- | --- | --- |
| Крестовина | WASD или стрелки | крестовина на экране |
| A | E | A |
| B | Q | B |
| Select | Z | Select |
| Start | X | Start |

Клавиши определяются по физическому положению, так что работают в любой раскладке.

## Ромки и приватность

Игр в проекте нет, и ничего не скачивается. Используй дампы своих картриджей. Всё работает локально в браузере: ромки, сохранения и настройки никуда не отправляются.

## Сборка из исходников

Нужен Rust с целью WebAssembly.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/gameboy.wasm web/
python3 -m http.server -d web 8000   # открой http://localhost:8000
```

При пуше в `main` сайт собирается и публикуется через GitHub Actions (GitHub Pages, источник GitHub Actions).

### Тесты

```sh
cargo test --release
```

Включает автотесты в `tests/` (`blargg.rs`, `acid2.rs`, `widescreen.rs`). Тестовых ромок в репозитории нет:

Тестовых ромок в репозитории нет:

- Положи ромки из [retrio/gb-test-roms](https://github.com/retrio/gb-test-roms) (`cpu_instrs`) в папку `roms/`. Тест запускает каждую и ищет «Passed».
- Положи [`dmg-acid2.gb`](https://github.com/mattcurrie/dmg-acid2) в `roms_visual/`. Тест сохранит последний кадр в `target/acid2.ppm` для визуального сравнения.

## Устройство проекта

| Путь | Что внутри |
| --- | --- |
| `src/cpu.rs` | процессор |
| `src/bus.rs` | карта памяти, таймер, джойпад |
| `src/ppu.rs` | графика |
| `src/apu.rs` | звук |
| `src/cart.rs` | картриджи и контроллеры банков |
| `src/rtc.rs` | часы реального времени (MBC3) |
| `src/state.rs` | состояния игры (сериализация) |
| `src/widescreen.rs` | широкоформатный рендеринг (Pokémon Yellow) |
| `src/lib.rs` | функции, доступные браузеру |
| `web/index.html` | весь интерфейс |
| `tests/` | тесты Blargg, dmg-acid2 и widescreen |

## Благодарности

Документация: [Pan Docs](https://gbdev.io/pandocs). Тестовые ромки: [Shay Green (Blargg)](https://github.com/retrio/gb-test-roms), [Matt Currie (dmg-acid2)](https://github.com/mattcurrie/dmg-acid2).

## [Лицензия](LICENSE)
