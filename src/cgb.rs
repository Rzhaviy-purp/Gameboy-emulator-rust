//! Game Boy Color, этап 1: банки видеопамяти и рабочей памяти, цветные палитры, копирование HDMA.
//! Активный банк лежит прямо в `mem`, неактивные здесь; при переключении они меняются местами.
//! Тайминг HDMA упрощён: процессор на время копирования не останавливается.
use crate::bus::Bus;
use crate::ppu::SPRITES_PER_LINE;
use std::sync::OnceLock;

pub struct Cgb {
    vbk: u8, vram: [u8; 0x2000],
    svbk: u8, wram: [[u8; 0x1000]; 8],
    bcps: u8, ocps: u8, pub(crate) bg: [u8; 64], obj: [u8; 64],
    hdma: [u8; 4],
    src: u16, dst: u16, left: u8, active: bool, // копирование HDMA
    /// Двойная скорость процессора и запрос на её переключение.
    pub(crate) double: bool, armed: bool,
}

crate::impl_state!(Cgb; vbk, vram, svbk, wram, bcps, ocps, bg, obj, hdma, src, dst, left, active, double, armed);

impl Cgb {
    pub(crate) fn vram_byte(&self, mem: &[u8; 0x10000], bank: u8, off: usize) -> u8 { if bank == self.vbk { mem[0x8000 + off] } else { self.vram[off] } }
    pub(crate) fn wram1(&self, mem: &[u8; 0x10000], a: u16) -> u8 { if self.svbk == 1 { mem[a as usize] } else { self.wram[1][(a & 0xFFF) as usize] } }
}

impl Default for Cgb {
    fn default() -> Self {
        Cgb { vbk: 0, vram: [0; 0x2000], svbk: 1, wram: [[0; 0x1000]; 8], bcps: 0, ocps: 0, bg: [0xFF; 64], obj: [0xFF; 64], hdma: [0; 4], src: 0, dst: 0, left: 0, active: false, double: false, armed: false }
    }
}

/// Коррекция под экран настоящей GBC: без неё чистые RGB555 выглядят кислотно.
/// Коэффициенты подобраны по скриншоту BGB.
fn correct(v: usize) -> u32 {
    const MIX: [[f32; 3]; 3] = [[0.868, 0.132, 0.0], [0.0385, 0.627, 0.3345], [0.0167, 0.0263, 0.957]];
    let lin = [v & 31, v >> 5 & 31, v >> 10 & 31].map(|x| (x as f32 / 31.0).powf(2.0));
    let out = MIX.map(|m| {
        let mixed = m[0] * lin[0] + m[1] * lin[1] + m[2] * lin[2];
        (mixed.min(1.0).powf(1.0 / 2.7) * 255.0).round() as u32
    });
    0xFF00_0000 | out[2] << 16 | out[1] << 8 | out[0]
}

pub(crate) fn color(pal: &[u8; 64], p: u8, c: u8) -> u32 {
    static TABLE: OnceLock<Vec<u32>> = OnceLock::new();
    let i = (p as usize * 4 + c as usize) * 2;
    let v = u16::from_le_bytes([pal[i], pal[i + 1]]) as usize & 0x7FFF;
    TABLE.get_or_init(|| (0..0x8000).map(correct).collect())[v]
}

fn pal_write(pal: &mut [u8; 64], index: &mut u8, v: u8) {
    pal[(*index & 63) as usize] = v;
    if *index & 0x80 != 0 { *index = 0x80 | (index.wrapping_add(1) & 63); }
}

impl Bus {
    pub(crate) fn cgb_read(&self, a: u16) -> Option<u8> {
        let c = self.cgb.as_ref()?;
        Some(match a {
            0xFF4D => 0x7E | (c.double as u8) << 7 | c.armed as u8,
            0xFF4F => 0xFE | c.vbk,
            0xFF55 => if c.left == 0 { 0xFF } else { (!c.active as u8) << 7 | (c.left - 1) },
            0xFF68 => c.bcps, 0xFF69 => c.bg[(c.bcps & 63) as usize],
            0xFF6A => c.ocps, 0xFF6B => c.obj[(c.ocps & 63) as usize],
            0xFF70 => 0xF8 | c.svbk,
            _ => return None,
        })
    }

    /// true, если адрес обработан как регистр GBC.
    pub(crate) fn cgb_write(&mut self, a: u16, v: u8) -> bool {
        if self.cgb.is_none() { return false; }
        if a == 0xFF55 {
            let lcd_off = self.mem[0xFF40] & 0x80 == 0;
            let hblank = self.ppu.ly < 144 && self.ppu.dot >= 252;
            let Some(c) = self.cgb.as_mut() else { return false };
            // запись с нулевым битом 7 во время копирования по строкам отменяет его
            if c.active && v & 0x80 == 0 { c.active = false; return true; }
            c.src = u16::from_be_bytes([c.hdma[0], c.hdma[1] & 0xF0]);
            c.dst = u16::from_be_bytes([c.hdma[2], c.hdma[3] & 0xF0]);
            c.left = (v & 0x7F) + 1;
            c.active = v & 0x80 != 0;
            if !c.active { for _ in 0..(v & 0x7F) as u16 + 1 { self.hdma_block(); } }
            else if lcd_off || hblank { self.hdma_block(); }
            return true;
        }
        let Some(c) = self.cgb.as_mut() else { return false };
        match a {
            0xFF4D => c.armed = v & 1 != 0,
            0xFF4F => if v & 1 != c.vbk { c.vbk = v & 1; c.vram.swap_with_slice(&mut self.mem[0x8000..0xA000]); },
            0xFF51..=0xFF54 => c.hdma[(a - 0xFF51) as usize] = v,
            0xFF68 => c.bcps = v, 0xFF69 => pal_write(&mut c.bg, &mut c.bcps, v),
            0xFF6A => c.ocps = v, 0xFF6B => pal_write(&mut c.obj, &mut c.ocps, v),
            0xFF70 => {
                let new = (v & 7).max(1);
                if new != c.svbk {
                    c.wram[c.svbk as usize].copy_from_slice(&self.mem[0xD000..0xE000]);
                    self.mem[0xD000..0xE000].copy_from_slice(&c.wram[new as usize]);
                    c.svbk = new;
                }
            }
            _ => return false,
        }
        true
    }

    /// Один блок HDMA: 16 байт в видеопамять.
    fn hdma_block(&mut self) {
        let Some(c) = self.cgb.as_ref() else { return };
        if c.left == 0 { return; }
        let (src, dst) = (c.src, c.dst);
        for i in 0..16 {
            let b = self.read(src.wrapping_add(i));
            self.mem[0x8000 + (dst.wrapping_add(i) & 0x1FFF) as usize] = b;
        }
        if let Some(c) = self.cgb.as_mut() {
            c.src = src.wrapping_add(16); c.dst = dst.wrapping_add(16); c.left -= 1;
            if c.left == 0 { c.active = false; }
        }
    }

    /// Инструкция STOP: на GBC переключает скорость, если игра это запросила.
    pub(crate) fn stop(&mut self) {
        if let Some(c) = self.cgb.as_mut() {
            if c.armed { c.armed = false; c.double = !c.double; self.write(0xFF04, 0); }
        }
    }

    pub(crate) fn double_speed(&self) -> bool { self.cgb.as_ref().map_or(false, |c| c.double) }

    pub(crate) fn render_line_cgb(&mut self) {
        let Some(c) = self.cgb.as_ref() else { return };
        let m = &self.mem;
        let ly = self.ppu.ly as usize;
        let vram = |bank: u8, off: usize| if bank == c.vbk { m[0x8000 + off] } else { c.vram[off] };
        let pixel = |bank: u8, off: usize, bit: usize| (vram(bank, off + 1) >> bit & 1) << 1 | (vram(bank, off) >> bit & 1);
        let (lcdc, scy, scx, wy, wx) = (m[0xFF40], m[0xFF42] as usize, m[0xFF43] as usize, m[0xFF4A] as usize, m[0xFF4B] as usize);
        let win = lcdc & 0x20 != 0 && ly >= wy && wx <= 166;
        let mut used_win = false;
        let (mut bg, mut over, mut out) = ([0u8; 160], [false; 160], [0u32; 160]);
        for x in 0..160 {
            let (base, px, py) = if win && x + 7 >= wx {
                used_win = true;
                (if lcdc & 0x40 != 0 { 0x1C00 } else { 0x1800 }, x + 7 - wx, self.ppu.wly as usize)
            } else {
                (if lcdc & 8 != 0 { 0x1C00 } else { 0x1800 }, (x + scx) & 255, (ly + scy) & 255)
            };
            let cell = base + py / 8 * 32 + px / 8;
            let (tile, attr) = (vram(0, cell), vram(1, cell));
            let start = if lcdc & 0x10 != 0 { tile as usize * 16 } else { (0x1000 + tile as i8 as i32 * 16) as usize };
            let row = if attr & 0x40 != 0 { 7 - (py & 7) } else { py & 7 };
            let bit = if attr & 0x20 != 0 { px & 7 } else { 7 - (px & 7) };
            bg[x] = pixel(attr >> 3 & 1, start + row * 2, bit);
            over[x] = attr & 0x80 != 0;
            out[x] = color(&c.bg, attr & 7, bg[x]);
        }
        if lcdc & 2 != 0 {
            let h: i32 = if lcdc & 4 != 0 { 16 } else { 8 };
            let list: Vec<usize> = (0..40).filter(|&i| {
                let e = self.ppu.eff[i];
                let y = e[0] as i32 - 16;
                (ly as i32) >= y && (ly as i32) < y + h && e[1] > 0 && e[1] < 168
            }).take(SPRITES_PER_LINE).collect();
            // На GBC приоритет только по номеру в OAM: меньший номер рисуется последним.
            for &i in list.iter().rev() {
                let e = self.ppu.eff[i];
                let (sx, fl) = (e[1] as i32 - 8, e[3]);
                let mut row = (ly as i32 - (e[0] as i32 - 16)) as usize;
                if fl & 0x40 != 0 { row = h as usize - 1 - row; }
                let t = if h == 16 { e[2] & 0xFE } else { e[2] };
                for cx in 0..8i32 {
                    if !(0..160).contains(&(sx + cx)) { continue; }
                    let x = (sx + cx) as usize;
                    let bit = if fl & 0x20 != 0 { cx } else { 7 - cx } as usize;
                    let p = pixel(fl >> 3 & 1, t as usize * 16 + row * 2, bit);
                    // LCDC бит 0 на GBC: если снят, спрайты всегда поверх фона.
                    if p == 0 || (lcdc & 1 != 0 && bg[x] != 0 && (over[x] || fl & 0x80 != 0)) { continue; }
                    out[x] = color(&c.obj, fl & 7, p);
                }
            }
        }
        if used_win { self.ppu.wly += 1; }
        self.fb[ly * 160..ly * 160 + 160].copy_from_slice(&out);
        if self.cgb.as_ref().map_or(false, |c| c.active) { self.hdma_block(); }
    }
}
