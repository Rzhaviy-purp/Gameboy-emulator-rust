// Снимок состояния должен давать тот же результат, что и непрерывная работа.
use gameboy::GameBoy;

fn fb_hash(gb: &GameBoy) -> u64 {
    gb.bus.fb.iter().fold(0xcbf29ce484222325u64, |h, &p| (h ^ p as u64).wrapping_mul(0x100000001b3))
}

fn check(path: &str, warmup: u32, after: u32) {
    let Ok(rom) = std::fs::read(path) else { return };
    let mut a = GameBoy::new(&rom);
    for _ in 0..warmup { a.run(17556); a.bus.clear_audio(); }
    let snap = a.save_state();
    let n0 = a.bus.serial.len();
    for _ in 0..after { a.run(17556); a.bus.clear_audio(); }

    let mut b = GameBoy::new(&rom);
    assert!(b.load_state(&snap), "{path}: снимок не загрузился");
    for _ in 0..after { b.run(17556); b.bus.clear_audio(); }

    assert_eq!(fb_hash(&a), fb_hash(&b), "{path}: кадр отличается после загрузки снимка");
    assert_eq!(a.bus.serial[n0..], b.bus.serial[..], "{path}: вывод serial отличается");
    assert_eq!(a.save_state(), b.save_state(), "{path}: состояние отличается");
}

#[test]
fn state_roundtrip() {
    check("roms/cpu_instrs.gb", 600, 600);
    check("roms_visual/dmg-acid2.gb", 30, 60);
}

#[test]
fn rejects_wrong_game_and_garbage() {
    let (Ok(a), Ok(b)) = (std::fs::read("roms/cpu_instrs.gb"), std::fs::read("roms_visual/dmg-acid2.gb")) else { return };
    let mut ga = GameBoy::new(&a);
    let mut gb = GameBoy::new(&b);
    let snap = ga.save_state();
    assert!(!gb.load_state(&snap), "снимок другой игры должен отклоняться");
    assert!(!ga.load_state(&snap[..snap.len() - 1]));
    assert!(!ga.load_state(b"hello"));
    assert!(ga.load_state(&snap));
}
