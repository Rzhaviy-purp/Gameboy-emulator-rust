use gameboy::cart::Cart;

fn cart() -> Cart {
    let mut rom = vec![0u8; 0x8000];
    rom[0x147] = 0x10; // MBC3 + таймер + ОЗУ + батарейка
    rom[0x149] = 3;
    let mut c = Cart::new(&rom);
    c.init_clock(1_000_000);
    c.write_rom(0x0000, 0x0A); // включить ОЗУ и часы
    c
}
fn latch(c: &mut Cart) { c.write_rom(0x6000, 0); c.write_rom(0x6000, 1); }
fn reg(c: &mut Cart, r: u8) -> u8 { c.write_rom(0x4000, 8 + r); c.read_ram(0xA000) }
fn set(c: &mut Cart, r: u8, v: u8) { c.write_rom(0x4000, 8 + r); c.write_ram(0xA000, v); }

#[test]
fn clock_runs_and_sets() {
    let mut c = cart();
    set(&mut c, 3, 1); set(&mut c, 2, 2); set(&mut c, 1, 3); set(&mut c, 0, 4); // 1 день 02:03:04
    latch(&mut c);
    assert_eq!([reg(&mut c, 0), reg(&mut c, 1), reg(&mut c, 2), reg(&mut c, 3)], [4, 3, 2, 1]);
    c.set_now(1_000_000 + 3600 + 56);
    assert_eq!(reg(&mut c, 2), 2, "без защёлки значения не меняются");
    latch(&mut c);
    assert_eq!([reg(&mut c, 0), reg(&mut c, 1), reg(&mut c, 2)], [0, 4, 3]); // 02:03:04 + 1:00:56 = 03:04:00
}

#[test]
fn halt_and_carry() {
    let mut c = cart();
    set(&mut c, 2, 5);
    set(&mut c, 4, 0x40); // остановить
    c.set_now(1_000_000 + 99_999);
    latch(&mut c);
    assert_eq!(reg(&mut c, 2), 5, "остановленные часы стоят");
    assert_eq!(reg(&mut c, 4) & 0x40, 0x40);
    set(&mut c, 4, 0); // запустить
    c.set_now(1_000_000 + 99_999 + 3600);
    latch(&mut c);
    assert_eq!(reg(&mut c, 2), 6);
    // переполнение 512 суток
    set(&mut c, 3, 0xFF); set(&mut c, 4, 0x01); // 511 дней
    c.set_now(1_000_000 + 99_999 + 3600 + 86_400);
    latch(&mut c);
    assert_eq!(reg(&mut c, 4) & 0x80, 0x80, "флаг переноса");
    assert_eq!(reg(&mut c, 3), 0);
}

#[test]
fn save_roundtrip_counts_closed_time() {
    let mut c = cart();
    set(&mut c, 3, 2); // 2 дня
    c.write_rom(0x4000, 0); c.write_ram(0xA123, 0x77); // обычное ОЗУ
    let data = c.save_data();
    assert_eq!(data.len(), 32 * 1024 + 48);
    let mut d = cart();
    d.set_now(1_000_000 + 7200); // прошло два часа
    assert!(d.load_data(&data));
    latch(&mut d);
    assert_eq!([reg(&mut d, 3), reg(&mut d, 2)], [2, 2]);
    d.write_rom(0x4000, 0);
    assert_eq!(d.read_ram(0xA123), 0x77);
    assert!(d.load_data(&data[..32 * 1024]), "сохранение без блока часов тоже принимается");
    assert!(!d.load_data(&data[..100]));
}
