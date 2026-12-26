<div align="center">

# Эмулятор Game Boy на Rust

[English](README.md) | **Русский**

[![Играть онлайн](https://img.shields.io/badge/Играть_онлайн-GitHub_Pages-2ea44f?style=for-the-badge&logo=github&logoColor=white)](https://rzhaviy-purp.github.io/Gameboy-emulator-rust/)

![Rust](https://img.shields.io/badge/Rust-%23000000.svg?e&logo=rust&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?logo=webassembly&logoColor=fff)
![MIT License](https://img.shields.io/badge/MIT%20License-FFFFFF)

Эмулятор Game Boy, написанный на Rust. Работает в браузере на компьютере и телефоне: ничего устанавливать не нужно и магазины приложений не требуются.

</div>

> **Проект на ранней стадии.** Процессор и графика проверены тестами сообщества, но совместимость с настоящими играми проверена на небольшом наборе. Сохраняйтесь почаще.

## Попробовать

Откройте **[онлайн-версию](https://rzhaviy-purp.github.io/Gameboy-emulator-rust/)** и нажмите **▶ Играть в демо**: запустится Tobu Tobu Girl, бесплатный платформер на homebrew. Или нажмите **Добавить ромки** и загрузите свои файлы `.gb`. Они остаются в вашем браузере.

## Скриншоты

<p align="center">
<a href='https://postimg.cc/94Ck5qQs' target='_blank'><img src='https://i.postimg.cc/94Ck5qQs/image.png' border='0' alt='Pokémon Yellow с широким экраном, в обычном окне'></a>
<a href='https://postimg.cc/qhXyfzzJ' target='_blank'><img src='https://i.postimg.cc/qhXyfzzJ/image.png' border='0' alt='Стартовый экран: кнопки демо и добавления своей ромки'></a>
<a href='https://postimg.cc/DJF4cnBK' target='_blank'><img src='https://i.postimg.cc/DJF4cnBK/image.png' border='0' alt='Pokémon Yellow с широким экраном, на весь экран'></a>
<a href='https://postimg.cc/wyTTvvwq' target='_blank'><img src='https://i.postimg.cc/wyTTvvwq/image.png' border='0' alt='Super Mario Land (World) 1-2'></a>
</p>
<p align="center">
<sub>1. Pokémon Yellow с широким экраном, в обычном окне</sub><br><sub>2. Стартовый экран: кнопки демо и добавления своей ромки</sub><br><sub>3. Pokémon Yellow с широким экраном, на весь экран</sub><br><sub>4. Super Mario Land (World) 1-2</sub>
</p>

## Что умеет

- **Процессор и тайминги.** Ядро Sharp SM83 с прерываниями, таймером и ошибкой HALT. Проходит все 11 тестов Blargg `cpu_instrs`, сводную ромку и тесты таймингов памяти и инструкций.
- **Графика.** Фон, окно, спрайты и палитры. `dmg-acid2` рисуется верно.
- **Картриджи.** Без банков, MBC1, MBC3 и MBC5. Этого хватает для большинства классических игр Game Boy, включая покемонов от Red до Crystal (с оговорками ниже).
- **Часы реального времени.** Игры с MBC3, например Pokémon Gold, Silver и Crystal, продолжают считать время, даже когда страница закрыта.
- **Сохранения.** Сохранения по батарейке пишутся автоматически и скачиваются как стандартные файлы `.sav`. Часы хранятся в том же формате, что в BGB и VBA-M.
- **Состояния игры.** Автоснимок каждые 30 секунд, плюс более старый, снимок прошлого сеанса и ручная ячейка. Удобно, если игра зависла или вы забыли сохраниться.
- **Звук.** Первая версия аудиоблока DMG: два прямоугольных канала, волновой и шумовой, через Web Audio. Регулятор громкости находится под кнопками управления.
- **Широкий экран для Pokémon Yellow.** Показывает больше карты вокруг обычной картинки: четыре пресета до 288×160 (почти 16:9). Бои и меню остаются обычными. Функция экспериментальная, см. предупреждение ниже.
- **Ускорение.** 2×, 4× или удержание пробела для временного ускорения. Необязательный счётчик FPS покажет, как идёт эмуляция.
- **Библиотека.** Ромки хранятся в браузере, файл каждый раз выбирать не нужно.
- **Телефон.** Сенсорное управление, горизонтальная раскладка и полный экран. На iPhone можно добавить страницу на домашний экран.
- **Языки.** Русский и английский, переключаются в настройках.

> Широкоформатная эмуляция (на данный момент работает только в Pokémon Yellow) — это ⚠️ экспериментальная функция ⚠️. При движении камеры могут возникать визуальные артефакты. Используйте её на свой страх и риск. И я настоятельно рекомендую сохранять игру как минимум каждые 15 минут.

## Пока не умеет

Game Boy Color, Game Boy Advance, MBC2, широкий экран для Red, Blue и Gold/Silver/Crystal, точные тайминги самых требовательных игр. План развития ведётся отдельно.

## Как пользоваться

1. Откройте страницу. Кнопка **⚙** в левом верхнем углу открывает настройки.
2. Нажмите **Добавить игру (.gb)** и выберите один или несколько файлов. Они сохранятся в браузере и появятся в разделе **Мои игры**.
3. Нажмите на игру, чтобы запустить.

Прогресс сохраняется автоматически. Чтобы перенести сохранение на другое устройство, откройте **Сохранить и вернуться** → **Перенести сохранение на другое устройство** и используйте кнопки **Скачать** и **Загрузить**. Если очистить данные сайта в браузере, пропадут библиотека и сохранения, поэтому для важной игры заранее скачайте копию.

### Управление

| Game Boy | Клавиатура | Сенсор |
| --- | --- | --- |
| Крестовина | WASD или стрелки | крестовина на экране |
| A | E | A |
| B | Q | B |
| Select | Z | Select |
| Start | X | Start |
| Ускорение (удержание) | Пробел | — |

Клавиши определяются по физическому положению, поэтому работают в любой раскладке.
Назначение клавиш можно изменить в настройках.

## Скриншоты
<p align="center">
 <a href='https://postimg.cc/94Ck5qQs' target='_blank'><img src='https://i.postimg.cc/94Ck5qQs/image.png' border='0' alt='image'></a>
 <a href='https://postimg.cc/qhXyfzzJ' target='_blank'><img src='https://i.postimg.cc/qhXyfzzJ/image.png' border='0' alt='image'></a>
 <a href='https://postimg.cc/DJF4cnBK' target='_blank'><img src='https://i.postimg.cc/DJF4cnBK/image.png' border='0' alt='image'></a>
 <a href='https://postimg.cc/wyTTvvwq' target='_blank'><img src='https://i.postimg.cc/wyTTvvwq/image.png' border='0' alt='image'></a>
</p>

## Ромки и приватность

В проекте нет коммерческих игр, и ничего не скачивается автоматически. Используйте дампы картриджей, которые вам принадлежат. Всё работает локально в браузере: ромки, сохранения и настройки никуда не отправляются.

Единственная поставляемая игра — Tobu Tobu Girl, бесплатный homebrew. Её авторство и лицензии описаны в [`CREDITS.txt`](CREDITS.txt).

## Сборка из исходников

Нужен Rust с целью WebAssembly.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/gameboy.wasm web/
python3 -m http.server -d web 8000   # откройте http://localhost:8000
```

При пуше в `main` сайт собирается и публикуется через GitHub Actions (GitHub Pages с источником GitHub Actions).

### Тесты

```sh
cargo test --release
```

Тесты лежат в `tests/`: Blargg, dmg-acid2, часы, состояния игры и широкий экран. Тестовые ромки в репозиторий не входят:

- Положите ромки из [retrio/gb-test-roms](https://github.com/retrio/gb-test-roms) (`cpu_instrs`) в папку `roms/`. Тесты запускают каждую и ищут «Passed».
- Положите [`dmg-acid2.gb`](https://github.com/mattcurrie/dmg-acid2) в `roms_visual/`. Тест сохранит последний кадр в `target/acid2.ppm`, его можно сравнить глазами.

## Устройство проекта

| Путь | Что внутри |
| --- | --- |
| `src/cpu.rs` | процессор |
| `src/bus.rs` | карта памяти, таймер, джойпад |
| `src/ppu.rs` | графика |
| `src/apu.rs` | звук |
| `src/cart.rs` | картриджи, контроллеры банков, часы реального времени |
| `src/state.rs` | состояния игры (сериализация) |
| `src/widescreen.rs` | широкий экран (Pokémon Yellow) |
| `src/lib.rs` | функции, доступные браузеру |
| `web/index.html` | весь интерфейс |
| `tests/` | тесты Blargg, dmg-acid2, часов, состояний и широкого экрана |

## Благодарности

Документация: [Pan Docs](https://gbdev.io/pandocs). Для широкого экрана Pokémon использованы открытые разборы из [pret](https://github.com/pret). Тестовые ромки: [Shay Green (Blargg)](https://github.com/retrio/gb-test-roms), [Matt Currie (dmg-acid2)](https://github.com/mattcurrie/dmg-acid2). Демо: Tobu Tobu Girl, [Tangram Games](https://github.com/SimonLarsen/tobutobugirl).

## [Лицензия](LICENSE)
