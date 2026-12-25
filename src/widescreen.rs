use gameboy::widescreen::{detect, PRESETS};
use gameboy::GameBoy;

fn fake_yellow() -> Vec<u8> {
    let mut rom = vec![0u8; 0x8000];
    rom[0x134..0x142].copy_from_slice(b"POKEMON YELLOW");
    rom[0x14E] = 0x04; rom[0x14F] = 0x7C;
    rom
}

#[test]
fn detects_only_known_game() {
    assert!(detect(&fake_yellow()).is_some());
    let mut other = fake_yellow(); other[0x14F] = 0x00;
    assert!(detect(&other).is_none(), "другая сборка не должна опознаваться");
    assert!(detect(&vec![0u8; 0x8000]).is_none());
    assert!(detect(&[0u8; 16]).is_none());
}

#[test]
fn unsupported_game_stays_standard() {
    let mut gb = GameBoy::new(&vec![0u8; 0x8000]);
    assert_eq!(gb.bus.wide_set(3), 0);
    assert_eq!(gb.bus.wide.size(), (160, 144));
    for _ in 0..3 { gb.run(17556); }
}

#[test]
fn presets_are_consistent() {
    let mut gb = GameBoy::new(&fake_yellow());
    for (i, &(w, h)) in PRESETS.iter().enumerate() {
        assert_eq!(gb.bus.wide_set(i as u8), i as u8);
        assert_eq!(gb.bus.wide.size(), (w, h));
        assert_eq!(gb.bus.wide.buf.len(), w * h);
        assert!(w >= 160 && h >= 144 && (w - 160) % 2 == 0 && (h - 144) % 2 == 0);
    }
    assert_eq!(gb.bus.wide_set(9), 0, "неизвестный пресет отклоняется");
    // кадры с включённым пресетом на «не карте» не должны падать
    gb.bus.wide_set(3);
    for _ in 0..5 { gb.run(17556); }
}
