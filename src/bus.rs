//! Память, таймер, джойпад. Адреса ПЗУ и внешнего ОЗУ обслуживает картридж.
use crate::apu::Apu;
use crate::cart::Cart;
use crate::widescreen::Wide;
use crate::ppu::{Ppu, SHADES};

pub struct Bus {
    pub(crate) mem: Box<[u8; 0x10000]>,
    pub ppu: Ppu,
    pub cart: Cart,
    pub wide: Wide,
    pub bg_idx: Vec<u8>,
    pub(crate) line_pal: Vec<[u8; 3]>, // палитры BGP, OBP0, OBP1 для каждой строки кадра
    pub(crate) apu: Apu,
    pub ie: u8,
    pub iflag: u8,
    pub serial: Vec<u8>,
    pub fb: Vec<u32>,
    /// Биты: 0 вправо, 1 влево, 2 вверх, 3 вниз, 4 A, 5 B, 6 Select, 7 Start.
    pub buttons: u8,
    div: u16,
    pub(crate) ticked: u64,
    /// Есть только в режиме GBC; в обычном режиме всё работает как раньше.
    pub cgb: Option<Box<crate::cgb::Cgb>>,
}

impl Bus {
    pub fn new(rom: &[u8]) -> Self {
        let mut mem = Box::new([0; 0x10000]);
        mem[0xFF00] = 0x30; mem[0xFF40] = 0x91; mem[0xFF47] = 0xFC; mem[0xFF48] = 0xFF; mem[0xFF49] = 0xFF;
        Bus { mem, cart: Cart::new(rom), wide: Wide::new(rom), bg_idx: vec![0; 160 * 144], line_pal: vec![[0xE4, 0xFF, 0xFF]; 144], apu: Apu::new(), ppu: Ppu::default(), ie: 0, iflag: 1, serial: Vec::new(), fb: vec![SHADES[0]; 160 * 144], buttons: 0, div: 0, ticked: 0, cgb: None }
    }
    pub fn clear_audio(&mut self) { self.apu.clear_samples() }
    pub fn set_buttons(&mut self, b: u8) {
        if b & !self.buttons != 0 { self.iflag |= 0x10; }
        self.buttons = b;
    }
    pub fn read(&mut self, a: u16) -> u8 {
        if (0xFF4D..=0xFF70).contains(&a) { if let Some(v) = self.cgb_read(a) { return v; } }
        match a {
            0..=0x7FFF => self.cart.read_rom(a),
            0xA000..=0xBFFF => self.cart.read_ram(a),
            0xE000..=0xFDFF => self.mem[a as usize - 0x2000],
            0xFF00 => {
                let sel = self.mem[0xFF00] & 0x30;
                let mut lo = 0x0F;
                if sel & 0x10 == 0 { lo &= !(self.buttons & 0x0F); }
                if sel & 0x20 == 0 { lo &= !(self.buttons >> 4); }
                0xC0 | sel | lo
            }
            0xFF04 => (self.div >> 8) as u8,
            0xFF10..=0xFF3F => self.apu.read(a),
            0xFF0F => self.iflag | 0xE0,
            0xFF41 => self.stat(),
            0xFF44 => self.ppu.ly,
            0xFFFF => self.ie,
            _ => self.mem[a as usize],
        }
    }
    pub fn write(&mut self, a: u16, v: u8) {
        if (0xFF4D..=0xFF70).contains(&a) && self.cgb_write(a, v) { return; }
        match a {
            0..=0x7FFF => self.cart.write_rom(a, v),
            0xA000..=0xBFFF => self.cart.write_ram(a, v),
            0xE000..=0xFDFF => self.mem[a as usize - 0x2000] = v,
            0xFF02 => if v == 0x81 { self.serial.push(self.mem[0xFF01]) },
            0xFF04 => self.div = 0,
            0xFF10..=0xFF3F => self.apu.write(a, v),
            0xFF0F => self.iflag = v & 0x1F,
            0xFF40 => {
                self.mem[0xFF40] = v;
                if v & 0x80 == 0 { self.ppu = Ppu::default(); }
            }
            0xFF44 => {}
            0xFF46 => {
                let src = (v as u16) << 8;
                for i in 0..160u16 { let b = self.read(src + i); self.mem[0xFE00 + i as usize] = b; }
            }
            0xFFFF => self.ie = v,
            _ => self.mem[a as usize] = v,
        }
    }
    /// Обращения процессора к памяти: каждое занимает один M-цикл.
    pub fn rd(&mut self, a: u16) -> u8 { self.tick(1); self.read(a) }
    pub fn wr(&mut self, a: u16, v: u8) { self.tick(1); self.write(a, v) }
    pub fn tick(&mut self, mcycles: u32) {
        self.ticked += mcycles as u64;
        let tac = self.mem[0xFF07];
        let shift = [10, 4, 6, 8][(tac & 3) as usize];
        let double = self.double_speed();
        for _ in 0..mcycles * 4 {
            let old = self.div;
            self.div = old.wrapping_add(1);
            if tac & 4 != 0 && (old >> (shift - 1)) & 1 == 1 && (self.div >> (shift - 1)) & 1 == 0 {
                let (t, over) = self.mem[0xFF05].overflowing_add(1);
                self.mem[0xFF05] = if over { self.iflag |= 4; self.mem[0xFF06] } else { t };
            }
            // на двойной скорости графика и звук идут вдвое медленнее процессора
            if !double || self.div & 1 == 0 {
                self.ppu_dot();
                self.apu.tick(1);
            }
        }
    }
}

crate::impl_state!(Bus; mem, ie, iflag, div, ppu, apu, cart);
