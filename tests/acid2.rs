// Кладёт dmg-acid2.gb в roms_visual/ и пишет кадр в target/acid2.ppm
#[test]
fn acid2() {
    let Ok(rom) = std::fs::read("roms_visual/dmg-acid2.gb") else { return };
    let mut gb = gameboy::GameBoy::new(&rom);
    for _ in 0..120 { gb.run(17556); }
    let mut ppm = b"P6\n160 144\n255\n".to_vec();
    for p in &gb.bus.fb { ppm.extend_from_slice(&p.to_le_bytes()[..3]); }
    std::fs::write("target/acid2.ppm", ppm).unwrap();
}
