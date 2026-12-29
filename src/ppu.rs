//! Графика: построчный рендер фона, окна и спрайтов (DMG).
use crate::bus::Bus;

pub struct Ppu {
    pub dot: u16, pub ly: u8, pub wly: u8, line: bool,
    /// Сглаживание спрайтов: если игра на несколько кадров уводит спрайт за экран, держим его прежнее место.
    pub hold_on: bool,
    /// OAM, который реально рисуется в кадре (с учётом удержания).
    pub eff: [[u8; 4]; 40],
    saved: [[u8; 4]; 40],
    hold: [u8; 40],
}

/// Сколько кадров держать спрайт, которого игра спрятала (только если hold_on).
const HOLD_FRAMES: u8 = 3;

impl Default for Ppu {
    fn default() -> Self {
        Ppu { dot: 0, ly: 0, wly: 0, line: false, hold_on: false, eff: [[0; 4]; 40], saved: [[0; 4]; 40], hold: [0; 40] }
    }
}

/// Сколько спрайтов рисуем на одной строке. На железе лимит 10, и лишние пропадают (мерцание NPC).
/// Здесь лимит снят, чтобы NPC не мигали. Отклонение от железа сознательное.
pub const SPRITES_PER_LINE: usize = 40;

const fn rgb(r: u32, g: u32, b: u32) -> u32 { r | g << 8 | b << 16 | 0xFF00_0000 }
pub const SHADES: [u32; 4] = [rgb(224, 248, 208), rgb(136, 192, 112), rgb(52, 104, 86), rgb(8, 24, 32)];

impl Bus {
    pub(crate) fn mode(&self) -> u8 {
        if self.mem[0xFF40] & 0x80 == 0 { 0 }
        else if self.ppu.ly >= 144 { 1 }
        else if self.ppu.dot < 80 { 2 }
        else if self.ppu.dot < 252 { 3 }
        else { 0 }
    }
    pub(crate) fn stat(&self) -> u8 {
        0x80 | (self.mem[0xFF41] & 0x78) | ((self.ppu.ly == self.mem[0xFF45]) as u8) << 2 | self.mode()
    }

    /// Что рисовать из OAM. Без сглаживания вызывается перед каждой строкой (копия OAM, поведение как раньше),
    /// со сглаживанием один раз в начале кадра, уже после того как игра обновила OAM в VBlank.
    pub(crate) fn oam_update(&mut self) {
        for i in 0..40 {
            let o = 0xFE00 + i * 4;
            let e = [self.mem[o], self.mem[o + 1], self.mem[o + 2], self.mem[o + 3]];
            let visible = e[0] > 0 && e[0] < 160 && e[1] > 0 && e[1] < 168;
            let p = &mut self.ppu;
            if !p.hold_on || visible {
                p.eff[i] = e;
                if visible { p.saved[i] = e; p.hold[i] = HOLD_FRAMES; } else { p.hold[i] = 0; }
            } else if p.hold[i] > 0 {
                p.eff[i] = p.saved[i];
                p.hold[i] -= 1;
            } else {
                p.eff[i] = e;
            }
        }
    }

    /// Один такт PPU (точка).
    pub(crate) fn ppu_dot(&mut self) {
        if self.mem[0xFF40] & 0x80 == 0 { return; }
        self.ppu.dot += 1;
        if self.ppu.dot == 252 && self.ppu.ly < 144 {
            self.render_line();
            if self.ppu.ly == 143 && self.wide.preset != 0 { self.wide_compose(); }
        }
        if self.ppu.dot == 456 {
            self.ppu.dot = 0;
            self.ppu.ly += 1;
            if self.ppu.ly == 144 { self.iflag |= 1; }
            if self.ppu.ly == 154 { self.ppu.ly = 0; self.ppu.wly = 0; }
        }
        let (s, m) = (self.mem[0xFF41], self.mode());
        let line = (self.ppu.ly == self.mem[0xFF45] && s & 0x40 != 0)
            || (m == 0 && s & 8 != 0) || (m == 1 && s & 0x10 != 0) || (m == 2 && s & 0x20 != 0);
        if line && !self.ppu.line { self.iflag |= 2; }
        self.ppu.line = line;
    }

    fn tile_px(&self, tile: u8, unsigned: bool, cx: usize, cy: usize) -> u8 {
        let base = if unsigned { 0x8000 + tile as usize * 16 } else { (0x9000 + tile as i8 as i32 * 16) as usize };
        let (lo, hi) = (self.mem[base + cy * 2], self.mem[base + cy * 2 + 1]);
        let bit = 7 - cx;
        ((hi >> bit) & 1) << 1 | ((lo >> bit) & 1)
    }

    fn render_line(&mut self) {
        if !self.ppu.hold_on || self.ppu.ly == 0 { self.oam_update(); }
        if self.cgb.is_some() { return self.render_line_cgb(); }
        let ly = self.ppu.ly as usize;
        let m = &self.mem;
        let (lcdc, scy, scx, wy, wx, bgp) = (m[0xFF40], m[0xFF42] as usize, m[0xFF43] as usize, m[0xFF4A] as usize, m[0xFF4B] as usize, m[0xFF47]);
        let mut bg = [0u8; 160];
        let mut used_win = false;
        if lcdc & 1 != 0 {
            let win = lcdc & 0x20 != 0 && ly >= wy && wx <= 166;
            for x in 0..160usize {
                let (base, px, py) = if win && x + 7 >= wx {
                    used_win = true;
                    (if lcdc & 0x40 != 0 { 0x9C00 } else { 0x9800 }, x + 7 - wx, self.ppu.wly as usize)
                } else {
                    (if lcdc & 8 != 0 { 0x9C00 } else { 0x9800 }, (x + scx) & 255, (ly + scy) & 255)
                };
                let tile = m[base + (py / 8) * 32 + px / 8];
                bg[x] = self.tile_px(tile, lcdc & 0x10 != 0, px & 7, py & 7);
            }
        }
        if used_win { self.ppu.wly += 1; }
        self.bg_idx[ly * 160..ly * 160 + 160].copy_from_slice(&bg);
        self.line_pal[ly] = [bgp, m[0xFF48], m[0xFF49]];
        let mut out = [0u32; 160];
        for x in 0..160 { out[x] = SHADES[((bgp >> (bg[x] * 2)) & 3) as usize]; }

        if lcdc & 2 != 0 {
            let h: i32 = if lcdc & 4 != 0 { 16 } else { 8 };
            let mut list: Vec<usize> = Vec::new();
            for i in 0..40 {
                let y = self.ppu.eff[i][0] as i32 - 16;
                let x = self.ppu.eff[i][1];
                let on_screen_x = x > 0 && x < 168;
                if (ly as i32) >= y && (ly as i32) < y + h && on_screen_x { list.push(i); if list.len() == SPRITES_PER_LINE { break; } }
            }
            // Рисуем от наименее приоритетного: больший X, затем больший номер.
            list.sort_by_key(|&i| std::cmp::Reverse((self.ppu.eff[i][1], i)));
            for &i in &list {
                let e = self.ppu.eff[i];
                let (sx, fl) = (e[1] as i32 - 8, e[3]);
                let mut row = (ly as i32 - (e[0] as i32 - 16)) as usize;
                if fl & 0x40 != 0 { row = h as usize - 1 - row; }
                let t = if h == 16 { e[2] & 0xFE } else { e[2] };
                let addr = 0x8000 + t as usize * 16 + row * 2;
                let (lo, hi) = (m[addr], m[addr + 1]);
                let pal = m[if fl & 0x10 != 0 { 0xFF49 } else { 0xFF48 }];
                for cx in 0..8i32 {
                    let x = sx + cx;
                    if !(0..160).contains(&x) { continue; }
                    let bit = if fl & 0x20 != 0 { cx } else { 7 - cx };
                    let c = ((hi >> bit) & 1) << 1 | ((lo >> bit) & 1);
                    if c == 0 || (fl & 0x80 != 0 && bg[x as usize] != 0) { continue; }
                    out[x as usize] = SHADES[((pal >> (c * 2)) & 3) as usize];
                }
            }
        }
        self.fb[ly * 160..ly * 160 + 160].copy_from_slice(&out);
    }
}

crate::impl_state!(Ppu; dot, ly, wly, line);
