//! Картридж: ПЗУ, ОЗУ, контроллеры банков MBC1, MBC3, MBC5 и часы реального времени (RTC) MBC3.
pub struct Cart {
    rom: Vec<u8>,
    pub ram: Vec<u8>,
    mbc: u8,
    pub battery: bool,
    pub dirty: bool,
    rom_bank: usize,
    ram_bank: usize,
    ram_en: bool,
    mode1: bool,
    // Часы реального времени (MBC3 с таймером).
    has_rtc: bool,
    now: u64,                // текущее время, секунды Unix (задаёт браузер)
    rtc_start: i64,          // момент, когда игровые часы показывали 0 дней 00:00:00
    rtc_halt: Option<u64>,   // если часы остановлены: показание в секундах
    rtc_carry: bool,         // переполнение счётчика дней (512 суток)
    rtc_latch: [u8; 5],      // защёлкнутые регистры: секунды, минуты, часы, дни (мл.), дни (ст.) + флаги
    latch_prev: u8,
}

impl Cart {
    pub fn supported(rom: &[u8]) -> bool {
        rom.len() >= 0x150 && matches!(rom[0x147], 0 | 1 | 2 | 3 | 8 | 9 | 0x0F..=0x13 | 0x19..=0x1E)
    }

    pub fn new(rom: &[u8]) -> Self {
        let t = rom.get(0x147).copied().unwrap_or(0);
        let mbc = match t { 1..=3 => 1, 0x0F..=0x13 => 3, 0x19..=0x1E => 5, _ => 0 };
        let ram_kb = match rom.get(0x149).copied().unwrap_or(0) { 2 => 8, 3 => 32, 4 => 128, 5 => 64, _ => 0 };
        Cart {
            rom: if rom.is_empty() { vec![0; 0x8000] } else { rom.to_vec() },
            ram: vec![0; ram_kb * 1024],
            mbc,
            battery: matches!(t, 3 | 9 | 0x0F | 0x10 | 0x13 | 0x1B | 0x1E),
            dirty: false,
            rom_bank: 1, ram_bank: 0, ram_en: false, mode1: false,
            has_rtc: matches!(t, 0x0F | 0x10),
            now: 0, rtc_start: 0, rtc_halt: None, rtc_carry: false, rtc_latch: [0; 5], latch_prev: 0xFF,
        }
    }

    /// Байт ПЗУ по номеру банка и адресу в окне 0x4000..0x7FFF (или 0x0000..0x3FFF).
    pub fn rom_byte(&self, bank: usize, addr: u16) -> u8 { self.rom[(bank * 0x4000 + (addr as usize & 0x3FFF)) % self.rom.len()] }

    pub fn has_rtc(&self) -> bool { self.has_rtc }

    /// Первый запуск: часы начинают с нуля в момент `now`.
    pub fn init_clock(&mut self, now: u64) { self.now = now; self.rtc_start = now as i64; }
    pub fn set_now(&mut self, now: u64) { self.now = now; }

    fn rtc_total(&self) -> u64 {
        self.rtc_halt.unwrap_or_else(|| (self.now as i64 - self.rtc_start).max(0) as u64)
    }

    /// Текущие регистры часов: секунды, минуты, часы, дни (младший байт) и старший бит дней с флагами остановки и переноса.
    fn rtc_regs(&mut self) -> [u8; 5] {
        let mut total = self.rtc_total();
        if total / 86400 >= 512 {
            self.rtc_carry = true;
            total %= 512 * 86400;
            match self.rtc_halt { Some(_) => self.rtc_halt = Some(total), None => self.rtc_start = self.now as i64 - total as i64 }
        }
        let d = total / 86400;
        [(total % 60) as u8, ((total / 60) % 60) as u8, ((total / 3600) % 24) as u8, d as u8,
         ((d >> 8) as u8 & 1) | if self.rtc_halt.is_some() { 0x40 } else { 0 } | if self.rtc_carry { 0x80 } else { 0 }]
    }

    fn rtc_write(&mut self, reg: usize, v: u8) {
        let r = self.rtc_regs();
        let (mut sec, mut min, mut hour, mut day) = (r[0] as u64, r[1] as u64, r[2] as u64, r[3] as u64 | ((r[4] as u64 & 1) << 8));
        let mut halt = r[4] & 0x40 != 0;
        match reg {
            0 => sec = (v & 0x3F) as u64,
            1 => min = (v & 0x3F) as u64,
            2 => hour = (v & 0x1F) as u64,
            3 => day = (day & 0x100) | v as u64,
            _ => { day = (day & 0xFF) | ((v as u64 & 1) << 8); halt = v & 0x40 != 0; self.rtc_carry = v & 0x80 != 0; }
        }
        let total = day * 86400 + hour * 3600 + min * 60 + sec;
        if halt { self.rtc_halt = Some(total); } else { self.rtc_halt = None; self.rtc_start = self.now as i64 - total as i64; }
        self.dirty = true;
    }

    /// Данные для файла сохранения: ОЗУ и (для картриджей с часами) 48 байт RTC в общепринятом формате (как в BGB и VBA-M).
    pub fn save_data(&mut self) -> Vec<u8> {
        let mut v = self.ram.clone();
        if self.has_rtc {
            let live = self.rtc_regs();
            for b in live.iter().chain(self.rtc_latch.iter()) { v.extend_from_slice(&(*b as u32).to_le_bytes()); }
            v.extend_from_slice(&self.now.to_le_bytes());
        }
        v
    }

    /// Загружает сохранение. Принимает «чистое» ОЗУ и ОЗУ с блоком часов в 44 или 48 байт.
    pub fn load_data(&mut self, d: &[u8]) -> bool {
        let n = self.ram.len();
        let ok = d.len() == n || (self.has_rtc && (d.len() == n + 44 || d.len() == n + 48));
        if !ok { return false; }
        self.ram.copy_from_slice(&d[..n]);
        if self.has_rtc && d.len() > n {
            let r = &d[n..];
            let word = |i: usize| u32::from_le_bytes([r[i * 4], r[i * 4 + 1], r[i * 4 + 2], r[i * 4 + 3]]) as u64;
            let ts = if r.len() == 48 { u64::from_le_bytes(r[40..48].try_into().unwrap()) } else { word(10) };
            let dh = word(4);
            let total = word(3) * 86400 + ((dh & 1) << 8) * 86400 + word(2) * 3600 + word(1) * 60 + word(0);
            self.rtc_carry = dh & 0x80 != 0;
            self.rtc_latch = [word(5) as u8, word(6) as u8, word(7) as u8, word(8) as u8, word(9) as u8];
            if dh & 0x40 != 0 { self.rtc_halt = Some(total); }
            else {
                // Часы шли и пока игра была закрыта: добавляем прошедшее время.
                let elapsed = if ts > 0 { self.now.saturating_sub(ts) } else { 0 };
                self.rtc_halt = None;
                self.rtc_start = self.now as i64 - (total + elapsed) as i64;
            }
        }
        true
    }

    fn rtc_reg_selected(&self) -> Option<usize> {
        if self.mbc == 3 && self.has_rtc && self.ram_en && (8..=0xC).contains(&self.ram_bank) { Some(self.ram_bank - 8) } else { None }
    }

    fn rom_bank_eff(&self) -> usize {
        match self.mbc { 0 => 1, 1 => (self.ram_bank << 5) | self.rom_bank, _ => self.rom_bank }
    }

    pub fn read_rom(&self, a: u16) -> u8 {
        let a = a as usize;
        let bank = if a < 0x4000 {
            if self.mbc == 1 && self.mode1 { self.ram_bank << 5 } else { 0 }
        } else { self.rom_bank_eff() };
        self.rom[(bank * 0x4000 + (a & 0x3FFF)) % self.rom.len()]
    }

    pub fn write_rom(&mut self, a: u16, v: u8) {
        let ram_on = v & 0xF == 0xA;
        match (self.mbc, a) {
            (1..=5, 0..=0x1FFF) => self.ram_en = ram_on,
            (1, 0x2000..=0x3FFF) => self.rom_bank = (v & 0x1F).max(1) as usize,
            (1, 0x4000..=0x5FFF) => self.ram_bank = (v & 3) as usize,
            (1, _) => self.mode1 = v & 1 == 1,
            (3, 0x2000..=0x3FFF) => self.rom_bank = (v & 0x7F).max(1) as usize,
            (3, 0x4000..=0x5FFF) => self.ram_bank = (v & 0xF) as usize,
            (3, 0x6000..=0x7FFF) => {
                // Запись 0, затем 1 фиксирует текущее время в читаемых регистрах.
                if self.has_rtc && self.latch_prev == 0 && v == 1 { self.rtc_latch = self.rtc_regs(); }
                self.latch_prev = v;
            }
            (5, 0x2000..=0x2FFF) => self.rom_bank = (self.rom_bank & 0x100) | v as usize,
            (5, 0x3000..=0x3FFF) => self.rom_bank = (self.rom_bank & 0xFF) | ((v as usize & 1) << 8),
            (5, 0x4000..=0x5FFF) => self.ram_bank = (v & 0xF) as usize,
            _ => {}
        }
    }

    fn ram_idx(&self, a: u16) -> Option<usize> {
        if !self.ram_en || self.ram.is_empty() { return None; }
        let bank = match self.mbc {
            1 => if self.mode1 { self.ram_bank } else { 0 },
            3 => if self.ram_bank > 3 { return None } else { self.ram_bank }, // часы (RTC) пока не поддержаны
            5 => self.ram_bank,
            _ => 0,
        };
        Some((bank * 0x2000 + (a as usize - 0xA000)) % self.ram.len())
    }

    pub fn read_ram(&self, a: u16) -> u8 {
        if let Some(r) = self.rtc_reg_selected() { return self.rtc_latch[r]; }
        self.ram_idx(a).map_or(0xFF, |i| self.ram[i])
    }

    pub fn write_ram(&mut self, a: u16, v: u8) {
        if let Some(r) = self.rtc_reg_selected() { self.rtc_write(r, v); return; }
        if let Some(i) = self.ram_idx(a) {
            if self.ram[i] != v { self.ram[i] = v; self.dirty = true; }
        }
    }
}

crate::impl_state!(Cart; ram, rom_bank, ram_bank, ram_en, mode1, rtc_start, rtc_halt, rtc_carry, rtc_latch, latch_prev);

impl Cart {
    /// Короткий отпечаток ромки: чтобы снимок не загружался в другую игру.
    pub fn rom_id(&self) -> u32 {
        let mut h: u32 = 0x811C9DC5;
        for &b in self.rom.iter().skip(0x134).take(0x1C).chain(&(self.rom.len() as u32).to_le_bytes()) { h = (h ^ b as u32).wrapping_mul(16777619); }
        h
    }
}
