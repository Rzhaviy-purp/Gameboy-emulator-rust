//! Картридж: ПЗУ, ОЗУ и контроллеры банков MBC1, MBC3, MBC5.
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
        }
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

    pub fn read_ram(&self, a: u16) -> u8 { self.ram_idx(a).map_or(0xFF, |i| self.ram[i]) }

    pub fn write_ram(&mut self, a: u16, v: u8) {
        if let Some(i) = self.ram_idx(a) {
            if self.ram[i] != v { self.ram[i] = v; self.dirty = true; }
        }
    }
}
