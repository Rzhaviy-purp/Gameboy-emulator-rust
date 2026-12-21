// cargo test --release -- --nocapture  (положи тестовые .gb в папку roms/)
#[test]
fn blargg() {
    let Ok(dir) = std::fs::read_dir("roms") else { return };
    let mut failed = Vec::new();
    for f in dir.flatten() {
        let mut gb = gameboy::GameBoy::new(&std::fs::read(f.path()).unwrap());
        let mut out = String::new();
        for _ in 0..2000 {
            gb.run(100_000);
            out = String::from_utf8_lossy(&gb.bus.serial).into_owned();
            if out.contains("Passed") || out.contains("Failed") { break; }
        }
        println!("{:?}: {}", f.file_name(), out.contains("Passed"));
        if !out.contains("Passed") { failed.push(f.file_name()); }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
