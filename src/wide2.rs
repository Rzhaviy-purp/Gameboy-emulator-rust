//! Широкий экран для Pokémon Crystal (второе поколение, цвет). Пока только фон карты, без NPC за краем.
//! Адреса из дизассемблера pret/pokecrystal (версия 1.1).
use crate::bus::Bus;
use crate::cgb::color;

const MAP_W: u16 = 0xD19F;
const MAP_H: u16 = 0xD19E;
const BATTLE: u16 = 0xD22D;
const ANCHOR: u16 = 0xD194;
const BLOCKS_BANK: u16 = 0xD1DC;
const BLOCKS_ADDR: u16 = 0xD1DD;
const PAL_PTR: u16 = 0xD1E6;
const PAL_BANK: usize = 0x13;
const MAP: usize = 0xC800;
const BLACK: u32 = 0xFF00_0000;

pub fn is_crystal(rom: &[u8]) -> bool { rom.len() >= 0x150 && rom[0x134..].starts_with(b"PM_CRYSTAL") }

impl Bus {
    /// Байт из банка 1 рабочей памяти, даже если игра сейчас переключилась на другой.
    fn wram1(&self, a: u16) -> u8 { self.cgb.as_ref().map_or(self.mem[a as usize], |c| c.wram1(&self.mem, a)) }

    /// (номер тайла, атрибуты) клетки карты; None за пределами буфера карты.
    fn map_tile(&self, tx: i32, ty: i32) -> Option<(u8, u8)> {
        let (w, h) = (self.wram1(MAP_W) as i32, self.wram1(MAP_H) as i32);
        let (bx, by) = (tx.div_euclid(4), ty.div_euclid(4));
        if bx < 0 || by < 0 || bx >= w + 6 || by >= h + 6 { return None; }
        let block = self.mem[MAP + (by * (w + 6) + bx) as usize] as u16;
        let word = |a: u16| u16::from_le_bytes([self.wram1(a), self.wram1(a + 1)]);
        let at = word(BLOCKS_ADDR).wrapping_add(block * 16 + (ty.rem_euclid(4) * 4 + tx.rem_euclid(4)) as u16);
        let tile = self.cart.rom_byte(self.wram1(BLOCKS_BANK) as usize, at);
        // по полбайта на тайл: палитра и банк видеопамяти
        let pair = self.cart.rom_byte(PAL_BANK, word(PAL_PTR).wrapping_add(tile as u16 / 2));
        Some((tile, if tile & 1 == 0 { pair & 15 } else { pair >> 4 }))
    }

    /// Левый верхний угол экрана в пикселях карты: тот вариант, где тайлы совпадают с фоном игры.
    fn camera2(&self) -> Option<(i32, i32)> {
        let w = self.wram1(MAP_W) as i32;
        if w == 0 || self.wram1(BATTLE) != 0 { return None; }
        let off = u16::from_le_bytes([self.wram1(ANCHOR), self.wram1(ANCHOR + 1)]) as i32 - MAP as i32;
        if !(0..1300).contains(&off) { return None; }
        let (x0, y0) = (off % (w + 6) * 32, off / (w + 6) * 32);
        let (scx, scy) = (self.mem[0xFF43] as i32, self.mem[0xFF42] as i32);
        let base = if self.mem[0xFF40] & 8 != 0 { 0x1C00 } else { 0x1800 };
        let cgb = self.cgb.as_ref()?;
        let mut best = (0, (0, 0));
        let mut dy = -24 + (scy - y0 + 24).rem_euclid(8);
        while dy <= 40 {
            let mut dx = -24 + (scx - x0 + 24).rem_euclid(8);
            while dx <= 40 {
                let mut same = 0;
                for j in 0..18 { for i in 0..20 {
                    let cell = base + ((scy / 8 + j) & 31) * 32 + ((scx / 8 + i) & 31);
                    let shown = cgb.vram_byte(&self.mem, 0, cell as usize);
                    if self.map_tile((x0 + dx) / 8 + i, (y0 + dy) / 8 + j).map_or(false, |t| t.0 == shown) { same += 1; }
                } }
                if same > best.0 { best = (same, (x0 + dx, y0 + dy)); }
                dx += 8;
            }
            dy += 8;
        }
        (best.0 >= 180).then_some(best.1) // из 360: диалоги и окошки не мешают
    }

    pub(crate) fn wide_compose2(&mut self) {
        let (w, h) = self.wide.size();
        let (ox, oy) = (((w - 160) / 2) as i32, ((h - 144) / 2) as i32);
        let cam = self.camera2();
        for y in 0..h as i32 { for x in 0..w as i32 {
            let (cx, cy) = (x - ox, y - oy);
            let out = if (0..160).contains(&cx) && (0..144).contains(&cy) { self.fb[(cy * 160 + cx) as usize] }
            else { cam.and_then(|(camx, camy)| {
                let (px, py) = (camx + cx, camy + cy);
                let (tile, attr) = self.map_tile(px.div_euclid(8), py.div_euclid(8))?;
                let c = self.cgb.as_ref()?;
                let start = if self.mem[0xFF40] & 0x10 != 0 { tile as usize * 16 } else { (0x1000 + tile as i8 as i32 * 16) as usize };
                let at = start + py.rem_euclid(8) as usize * 2;
                let bit = 7 - px.rem_euclid(8);
                let bank = attr >> 3 & 1;
                let idx = (c.vram_byte(&self.mem, bank, at + 1) >> bit & 1) << 1 | (c.vram_byte(&self.mem, bank, at) >> bit & 1);
                Some(color(&c.bg, attr & 7, idx))
            }).unwrap_or(BLACK) };
            self.wide.buf[y as usize * w + x as usize] = out;
        } }
    }
}
