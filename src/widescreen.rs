//! Широкий экран для Pokémon Yellow: больше карты вокруг обычной картинки 160×144.
//!
//! Игра готовит в видеопамяти только то, что помещается на экране, поэтому дальнюю часть мира мы
//! дорисовываем сами по данным игры: блоки карты, набор блоков тайлсета и положение камеры.
//! Центр кадра всегда берётся у обычной отрисовки без изменений. Если кадр не похож на вид карты
//! (бой, меню, заставка), показывается обычная картинка в рамке.
use crate::bus::Bus;
use crate::ppu::SHADES;

/// Размеры кадра по пресетам: 0 обычный, 1 «чуть шире», 2 «широкий» (16:10), 3 «почти 16:9».
/// Сколько кадров подряд можно не подтверждать вид карты, прежде чем рамка станет чёрной.
pub const WIDE_HOLD_FRAMES: u8 = 4;

pub const PRESETS: [(usize, usize); 4] = [(160, 144), (224, 160), (256, 160), (288, 160)];

/// Адреса в памяти конкретной игры (из открытого разбора pret/pokeyellow).
pub struct Profile {
    overworld_map: usize, map_w: usize, map_h: usize, bg_block: usize,
    view_ptr: usize, view_vram: usize, x_block: usize, y_block: usize,
    tileset_bank: usize, tileset_blocks: usize,
    x_coord: usize, y_coord: usize, in_battle: usize,
    sprites1: usize, sprites2: usize,
    toggle_list: usize, toggle_flags: usize,
    facing_table_bank: usize, facing_table: u16,
    pika_vram_offset: usize,
}

pub const YELLOW: Profile = Profile {
    overworld_map: 0xC6E8, map_w: 0xD368, map_h: 0xD367, bg_block: 0xD3AC,
    view_ptr: 0xD35E, view_vram: 0xD525, x_block: 0xD363, y_block: 0xD362,
    tileset_bank: 0xD52A, tileset_blocks: 0xD52B,
    x_coord: 0xD361, y_coord: 0xD360, in_battle: 0xD056,
    sprites1: 0xC100, sprites2: 0xC200,
    toggle_list: 0xD5CD, toggle_flags: 0xD5A5,
    facing_table_bank: 1, facing_table: 0x4000,
    pika_vram_offset: 0xFFFC,
};

/// Определяет игру по заголовку ромки (название и контрольная сумма).
pub fn detect(rom: &[u8]) -> Option<&'static Profile> {
    if rom.len() >= 0x150 && &rom[0x134..0x142] == b"POKEMON YELLOW" && rom[0x14E] == 0x04 && rom[0x14F] == 0x7C {
        Some(&YELLOW)
    } else { None }
}

pub struct Wide {
    pub preset: u8,
    pub profile: Option<&'static Profile>,
    pub crystal: bool,
    pub buf: Vec<u32>,
    pub active: bool,       // последний кадр был видом карты
    hold: u8,               // сколько кадров подряд проверка вида карты не проходит
    /// Только для проверки: рисовать своей отрисовкой и центр (включая игрока), чтобы сверить с кадром игры.
    pub debug_full: bool,
    /// Только для проверки: записи спрайтов, которые мы нарисовали (Y, X, номер тайла, атрибуты в формате OAM).
    pub debug_list: Vec<[u8; 4]>,
    ext_idx: Vec<u8>,       // индексы цвета фона в расширенной части (нужны для приоритета спрайтов)
}

impl Wide {
    pub fn new(rom: &[u8]) -> Self { Wide { preset: 0, profile: detect(rom), crystal: crate::wide2::is_crystal(rom), buf: Vec::new(), active: false, hold: 0, debug_full: false, debug_list: Vec::new(), ext_idx: Vec::new() } }
    pub fn size(&self) -> (usize, usize) { PRESETS[self.preset as usize] }
}

fn wrap_signed(d: i32) -> i32 { let m = d.rem_euclid(256); if m >= 128 { m - 256 } else { m } }

impl Bus {
    /// Выбирает пресет. Возвращает 0, если игра не поддерживается.
    pub fn wide_set(&mut self, preset: u8) -> u8 {
        if (self.wide.profile.is_none() && !self.wide.crystal) || preset as usize >= PRESETS.len() { self.wide.preset = 0; return 0; }
        self.wide.preset = preset;
        let (w, h) = self.wide.size();
        self.wide.buf.clear(); self.wide.buf.resize(w * h, SHADES[3]);
        self.wide.ext_idx.clear(); self.wide.ext_idx.resize(w * h, 0);
        preset
    }

    fn tile_px_at(&self, tile: u8, unsigned: bool, cx: usize, cy: usize) -> u8 {
        let base = if unsigned { 0x8000 + tile as usize * 16 } else { (0x9000 + tile as i8 as i32 * 16) as usize };
        let (lo, hi) = (self.mem[base + cy * 2], self.mem[base + cy * 2 + 1]);
        let bit = 7 - cx;
        ((hi >> bit) & 1) << 1 | ((lo >> bit) & 1)
    }

    /// Положение левого верхнего угла экрана в пикселях внутри карты (с рамкой из 3 блоков).
    fn wide_camera(&self, p: &Profile) -> (i32, i32) {
        let m = &self.mem;
        let stride = m[p.map_w] as i32 + 6;
        let off = (m[p.view_ptr] as i32 | (m[p.view_ptr + 1] as i32) << 8) - p.overworld_map as i32;
        let (bx0, by0) = (off.rem_euclid(stride), off.div_euclid(stride));
        let tx0 = bx0 * 4 + 2 * m[p.x_block] as i32;
        let ty0 = by0 * 4 + 2 * m[p.y_block] as i32;
        let vp = m[p.view_vram] as i32 | (m[p.view_vram + 1] as i32) << 8;
        let (bgc, bgr) = ((vp - 0x9800).rem_euclid(32), (vp - 0x9800).div_euclid(32));
        (tx0 * 8 + wrap_signed(m[0xFF43] as i32 - 8 * bgc), ty0 * 8 + wrap_signed(m[0xFF42] as i32 - 8 * bgr))
    }

    /// Индекс цвета (0..3) пикселя мира по данным карты игры.
    fn world_px(&self, p: &Profile, wx: i32, wy: i32) -> u8 {
        let m = &self.mem;
        let (w, h) = (m[p.map_w] as i32, m[p.map_h] as i32);
        let stride = w + 6;
        let (tx, ty) = (wx.div_euclid(8), wy.div_euclid(8));
        let (bx, by) = (tx.div_euclid(4), ty.div_euclid(4));
        let block = if bx >= 0 && bx < stride && by >= 0 && by < h + 6 { m[p.overworld_map + (by * stride + bx) as usize] } else { m[p.bg_block] };
        let blocks = m[p.tileset_blocks] as u16 | (m[p.tileset_blocks + 1] as u16) << 8;
        let tile = self.cart.rom_byte(m[p.tileset_bank] as usize, blocks.wrapping_add(block as u16 * 16 + (ty.rem_euclid(4) * 4 + tx.rem_euclid(4)) as u16));
        self.tile_px_at(tile, m[0xFF40] & 0x10 != 0, wx.rem_euclid(8) as usize, wy.rem_euclid(8) as usize)
    }

    /// Похож ли текущий кадр на вид карты: сверяем свою отрисовку с фоном игры в свободной от меню и диалогов части.
    fn wide_is_overworld(&self, p: &Profile, cam: (i32, i32)) -> bool {
        let m = &self.mem;
        if m[p.in_battle] != 0 || m[p.map_w] == 0 || m[0xFF40] & 0x01 == 0 { return false; }
        let (mut bad, mut total) = (0u32, 0u32);
        for y in (0..96).step_by(2) { for x in (0..80).step_by(2) {
            total += 1;
            if self.world_px(p, cam.0 + x, cam.1 + y) != self.bg_idx[y as usize * 160 + x as usize] { bad += 1; }
        } }
        bad * 100 <= total * 2
    }

    fn object_hidden(&self, p: &Profile, slot: usize) -> bool {
        let m = &self.mem;
        let mut a = p.toggle_list;
        loop {
            let (first, idx) = (m[a], m[a + 1] as usize);
            if first == 0xFF || a > p.toggle_list + 0x100 { return false; }
            if first as usize == slot { return m[p.toggle_flags + idx / 8] & (1 << (idx % 8)) != 0; }
            a += 2;
        }
    }

    /// Записи OAM (Y, X, тайл, атрибуты) для спрайта с номером кадра `ii` в экранной позиции (sx, sy).
    fn sprite_entries(&self, p: &Profile, m: &[u8], slot: usize, ii: u8, sx: i32, sy: i32, out: &mut Vec<[i32; 4]>) {
        let d2 = p.sprites2 + slot * 16 - 0xC000;
        let table_idx = if ii >= 0xA0 { 0 } else { (ii & 0xF) as u16 };
        let slot_img = (ii >> 4) & 0xF;
        let tilebase: u8 = if slot_img == 0xB { 0x7C } else { slot_img.wrapping_mul(12) };
        let tb = p.facing_table_bank;
        let ptr = self.cart.rom_byte(tb, p.facing_table + table_idx * 2) as u16 | (self.cart.rom_byte(tb, p.facing_table + table_idx * 2 + 1) as u16) << 8;
        let count = self.cart.rom_byte(tb, ptr) as u16;
        for e in 0..count {
            let a = ptr + 1 + e * 4;
            let (yo, xo) = (self.cart.rom_byte(tb, a) as i8 as i32, self.cart.rom_byte(tb, a + 1) as i8 as i32);
            let (toff, flags) = (self.cart.rom_byte(tb, a + 2), self.cart.rom_byte(tb, a + 3));
            let mut tile = tilebase.wrapping_add(toff);
            if tile >= 0x80 { tile = tile.wrapping_add(self.mem[p.pika_vram_offset]); }
            let mut attr = flags;
            if flags & 0x02 != 0 { attr |= m[d2 + 7] & 0x80; }
            out.push([sx + xo, sy + yo, tile as i32, (attr & 0xF0) as i32]);
        }
    }

    /// Рисует один тайл спрайта 8×8 в расширенной части кадра (центр рисует сама игра).
    fn wide_draw_tile(&mut self, w: usize, h: usize, ox: i32, oy: i32, x: i32, y: i32, tile: u8, attr: u8) {
        for py in 0..8i32 { for px in 0..8i32 {
            let (qx, qy) = (ox + x + px, oy + y + py);
            if qx < 0 || qy < 0 || qx >= w as i32 || qy >= h as i32 { continue; }
            if !self.wide.debug_full && qx >= ox && qx < ox + 160 && qy >= oy && qy < oy + 144 { continue; }
            let cx = if attr & 0x20 != 0 { 7 - px } else { px } as usize;
            let cy = if attr & 0x40 != 0 { 7 - py } else { py } as usize;
            let c = self.tile_px_at_obj(tile, cx, cy);
            if c == 0 { continue; }
            let i = qy as usize * w + qx as usize;
            if attr & 0x80 != 0 && self.wide.ext_idx[i] != 0 { continue; }
            let lp = self.line_pal[(qy - oy).clamp(0, 143) as usize];
            let pal = if attr & 0x10 != 0 { lp[2] } else { lp[1] };
            self.wide.buf[i] = SHADES[((pal >> (c * 2)) & 3) as usize];
        } }
    }

    /// Тайл 8×8 внутри обычного экрана. Пиксель рисуется только там, где фон игры совпадает с картой,
    /// чтобы не залезать поверх окон с текстом и меню.
    fn wide_fill_center(&mut self, p: &Profile, w: usize, ox: i32, oy: i32, cam: (i32, i32), x: i32, y: i32, tile: u8, attr: u8) {
        for py in 0..8i32 { for px in 0..8i32 {
            let (sx, sy) = (x + px, y + py);
            if sx < 0 || sx >= 160 || sy < 0 || sy >= 144 { continue; }
            let cx = if attr & 0x20 != 0 { 7 - px } else { px } as usize;
            let cy = if attr & 0x40 != 0 { 7 - py } else { py } as usize;
            let c = self.tile_px_at_obj(tile, cx, cy);
            if c == 0 { continue; }
            let bg = self.bg_idx[sy as usize * 160 + sx as usize];
            if bg != self.world_px(p, cam.0 + sx, cam.1 + sy) { continue; }
            if attr & 0x80 != 0 && bg != 0 { continue; }
            let lp = self.line_pal[sy as usize];
            let pal = if attr & 0x10 != 0 { lp[2] } else { lp[1] };
            self.wide.buf[(oy + sy) as usize * w + (ox + sx) as usize] = SHADES[((pal >> (c * 2)) & 3) as usize];
        } }
    }

    /// Спрайты в расширенной части: сначала NPC и предметы, которые игра скрыла как далёкие (рисуем сами по их координатам
    /// на карте), затем всё, что игра вывела в OAM (так достраиваются спрайты, пересекающие границу обычного экрана).
    fn wide_sprites(&mut self, p: &Profile, w: usize, h: usize, ox: i32, oy: i32, cam: (i32, i32)) {
        self.wide.debug_list.clear();
        let m: Vec<u8> = self.mem[0xC000..].to_vec();
        let mut entries: Vec<[i32; 4]> = Vec::new();
        let mut at_edge: Vec<[i32; 4]> = Vec::new(); // части спрайтов у края обычного экрана
        for slot in (1..16usize).rev() {
            let (d1, d2) = (p.sprites1 + slot * 16 - 0xC000, p.sprites2 + slot * 16 - 0xC000);
            if m[d1] == 0 || self.object_hidden(p, slot) { continue; }
            // положение на карте -> пиксели мира -> экран (константы определены по самой игре)
            let sx = (m[d2 + 5] as i32 - 4) * 16 + 96 - cam.0;
            let sy = (m[d2 + 4] as i32 - 4) * 16 + 92 - cam.1;
            let culled = m[d1 + 2] == 0xFF;
            if self.wide.debug_full && slot == 15 { continue; } // питомец идёт с поправкой на шаг, в проверке не участвует
            // У края обычного экрана игра может на пару кадров не вывести спрайт в OAM,
            // поэтому там дорисовываем его по памяти игры, даже если он не отмечен спрятанным.
            let edge = sx < 16 || sx > 128 || sy < 16 || sy > 112; // край и один шаг (16 px) внутрь
            if !culled && !edge && !self.wide.debug_full { continue; } // остальные видимые берём из OAM
            if sx < -ox - 16 || sx > 160 + ox || sy < -oy - 16 || sy > 144 + oy { continue; }
            let ii = if culled { (m[d2 + 14].wrapping_sub(1) << 4) | m[d1 + 9] } else { m[d1 + 2] };
            let n0 = entries.len();
            self.sprite_entries(p, &m, slot, ii, sx, sy, &mut entries);
            if !culled && self.wide.debug_full { // режим проверки: запоминаем, что получилось бы для видимого спрайта
                for e in &entries[n0..] { self.wide.debug_list.push([(e[1] + 16) as u8, (e[0] + 8) as u8, e[2] as u8, e[3] as u8]); }
                entries.truncate(n0);
            }
            if edge && !self.wide.debug_full { at_edge.extend_from_slice(&entries[n0..]); }
        }
        for e in &entries { self.wide_draw_tile(w, h, ox, oy, e[0], e[1], e[2] as u8, e[3] as u8); }
        // Внутри обычного экрана дорисовываем только то, чего сейчас нет в OAM (иначе игра уже нарисовала это сама).
        for e in &at_edge {
            // тот же тайл (кадры ходьбы отличаются на 0x80) не дальше шага от расчётного места
            let in_oam = self.ppu.eff.iter().any(|o| o[0] > 0 && o[0] < 160 && (o[2] & 0x7F) == (e[2] as u8 & 0x7F)
                && (o[1] as i32 - 8 - e[0]).abs() <= 16 && (o[0] as i32 - 16 - e[1]).abs() <= 16);
            if !in_oam { self.wide_fill_center(p, w, ox, oy, cam, e[0], e[1], e[2] as u8, e[3] as u8); }
        }
        // спрайты из OAM игры: рисуем с последнего, чтобы верхние записи перекрывали нижние
        for i in (0..40usize).rev() {
            let e = self.ppu.eff[i];
            let (y, x, tile, attr) = (e[0], e[1], e[2], e[3]);
            if y == 0 || y >= 160 || x == 0 || x >= 168 { continue; }
            self.wide_draw_tile(w, h, ox, oy, x as i32 - 8, y as i32 - 16, tile, attr & 0xF0);
        }
    }

    fn tile_px_at_obj(&self, tile: u8, cx: usize, cy: usize) -> u8 {
        let base = 0x8000 + tile as usize * 16;
        let (lo, hi) = (self.mem[base + cy * 2], self.mem[base + cy * 2 + 1]);
        let bit = 7 - cx;
        ((hi >> bit) & 1) << 1 | ((lo >> bit) & 1)
    }

    /// Собирает широкий кадр. Вызывается, когда последняя строка обычного кадра уже нарисована.
    pub(crate) fn wide_compose(&mut self) {
        if self.wide.crystal { return self.wide_compose2(); }
        let Some(p) = self.wide.profile else { return };
        let (w, h) = self.wide.size();
        if self.wide.buf.len() != w * h { self.wide.buf.resize(w * h, SHADES[3]); self.wide.ext_idx.resize(w * h, 0); }
        let (ox, oy) = (((w - 160) / 2) as i32, ((h - 144) / 2) as i32);
        let cam = self.wide_camera(p);
        // Проверка может на один кадр не пройти, пока подгружаются тайлы. Тогда внешняя рамка
        // не заливается чёрным, а остаётся от предыдущего кадра, пока проверка не восстановится.
        let raw = self.wide_is_overworld(p, cam);
        if raw { self.wide.hold = 0 } else { self.wide.hold = self.wide.hold.saturating_add(1) }
        let held = !raw && self.wide.active && self.wide.hold <= WIDE_HOLD_FRAMES;
        let overworld = raw || held;
        self.wide.active = overworld;
        for y in 0..h as i32 { for x in 0..w as i32 {
            let (cx, cy) = (x - ox, y - oy);
            let bgp = self.line_pal[cy.clamp(0, 143) as usize][0];
            let i = y as usize * w + x as usize;
            if !self.wide.debug_full && cx >= 0 && cx < 160 && cy >= 0 && cy < 144 { self.wide.buf[i] = self.fb[cy as usize * 160 + cx as usize]; }
            else if raw || (self.wide.debug_full && cx >= 0 && cx < 160) {
                let idx = self.world_px(p, cam.0 + cx, cam.1 + cy);
                self.wide.ext_idx[i] = idx;
                self.wide.buf[i] = SHADES[((bgp >> (idx * 2)) & 3) as usize];
            } else if held {
                // оставляем пиксель предыдущего кадра
            } else { self.wide.buf[i] = SHADES[3]; }
        } }
        if raw { self.wide_sprites(p, w, h, ox, oy, cam); }
    }
}
