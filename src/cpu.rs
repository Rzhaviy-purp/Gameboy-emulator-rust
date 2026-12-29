//! Процессор Game Boy (Sharp SM83). Такты считаются в M-циклах.
use crate::bus::Bus;

// Индексы регистров совпадают с кодировкой в опкодах; 6 = (HL), там храним F.
const B: usize = 0; const C: usize = 1; const D: usize = 2; const E: usize = 3;
const H: usize = 4; const L: usize = 5; const F: usize = 6; const A: usize = 7;
const ZF: u8 = 0x80; const NF: u8 = 0x40; const HF: u8 = 0x20; const CF: u8 = 0x10;

pub struct Cpu { pub(crate) r: [u8; 8], sp: u16, pc: u16, ime: bool, ei_delay: bool, halted: bool, halt_bug: bool }

impl Cpu {
    /// Состояние регистров после boot ROM.
    pub fn new() -> Self {
        Cpu { r: [0, 0x13, 0, 0xD8, 0x01, 0x4D, 0xB0, 0x01], sp: 0xFFFE, pc: 0x100,
              ime: false, ei_delay: false, halted: false, halt_bug: false }
    }

    fn imm(&mut self, m: &mut Bus) -> u8 { let v = m.rd(self.pc); self.pc = self.pc.wrapping_add(1); v }
    fn imm16(&mut self, m: &mut Bus) -> u16 { let lo = self.imm(m); u16::from_le_bytes([lo, self.imm(m)]) }
    fn pair(&self, h: usize) -> u16 { u16::from_be_bytes([self.r[h], self.r[h + 1]]) }
    fn set_pair(&mut self, h: usize, v: u16) { [self.r[h], self.r[h + 1]] = v.to_be_bytes(); }
    fn get(&self, m: &mut Bus, i: u8) -> u8 { if i == 6 { m.rd(self.pair(H)) } else { self.r[i as usize] } }
    fn set(&mut self, m: &mut Bus, i: u8, v: u8) {
        if i == 6 { m.wr(self.pair(H), v) } else { self.r[i as usize] = v }
    }
    fn rp(&self, p: u8) -> u16 { if p == 3 { self.sp } else { self.pair(p as usize * 2) } }
    fn set_rp(&mut self, p: u8, v: u16) { if p == 3 { self.sp = v } else { self.set_pair(p as usize * 2, v) } }
    fn flags(&mut self, z: bool, n: bool, h: bool, c: bool) {
        self.r[F] = (z as u8 * ZF) | (n as u8 * NF) | (h as u8 * HF) | (c as u8 * CF);
    }
    fn flag(&self, f: u8) -> bool { self.r[F] & f != 0 }
    fn cond(&self, c: u8) -> bool {
        match c { 0 => !self.flag(ZF), 1 => self.flag(ZF), 2 => !self.flag(CF), _ => self.flag(CF) }
    }
    fn push(&mut self, m: &mut Bus, v: u16) {
        for b in v.to_be_bytes() { self.sp = self.sp.wrapping_sub(1); m.wr(self.sp, b); }
    }
    fn pop(&mut self, m: &mut Bus) -> u16 {
        let lo = m.rd(self.sp); let hi = m.rd(self.sp.wrapping_add(1));
        self.sp = self.sp.wrapping_add(2);
        u16::from_le_bytes([lo, hi])
    }

    fn alu(&mut self, op: u8, v: u8) {
        let a = self.r[A];
        let c = self.flag(CF) as u8;
        match op {
            0 | 1 => { // ADD, ADC
                let c = if op == 1 { c } else { 0 };
                let res = a as u16 + v as u16 + c as u16;
                self.r[A] = res as u8;
                self.flags(res as u8 == 0, false, (a & 15) + (v & 15) + c > 15, res > 255);
            }
            2 | 3 | 7 => { // SUB, SBC, CP
                let c = if op == 3 { c } else { 0 };
                let res = a.wrapping_sub(v).wrapping_sub(c);
                if op != 7 { self.r[A] = res; }
                self.flags(res == 0, true, (a & 15) < (v & 15) + c, (a as u16) < v as u16 + c as u16);
            }
            _ => { // AND, XOR, OR
                self.r[A] = match op { 4 => a & v, 5 => a ^ v, _ => a | v };
                self.flags(self.r[A] == 0, false, op == 4, false);
            }
        }
    }

    /// Сдвиги и вращения (группа CB и RLCA и т. п.).
    fn rot(&mut self, op: u8, v: u8) -> u8 {
        let c = self.flag(CF) as u8;
        let (res, carry) = match op {
            0 => (v.rotate_left(1), v >> 7),
            1 => (v.rotate_right(1), v & 1),
            2 => (v << 1 | c, v >> 7),
            3 => (v >> 1 | c << 7, v & 1),
            4 => (v << 1, v >> 7),
            5 => (v >> 1 | (v & 0x80), v & 1),
            6 => (v.rotate_left(4), 0),
            _ => (v >> 1, v & 1),
        };
        self.flags(res == 0, false, false, carry != 0);
        res
    }

    fn sp_offset(&mut self, m: &mut Bus) -> u16 {
        let e = self.imm(m) as i8 as u16;
        let sp = self.sp;
        self.flags(false, false, (sp & 15) + (e & 15) > 15, (sp & 255) + (e & 255) > 255);
        sp.wrapping_add(e)
    }

    /// Выполняет одну инструкцию или прерывание, возвращает число M-циклов.
    /// Каждое обращение к памяти само продвигает остальные части системы на такт,
    /// а недостающие внутренние такты инструкции добавляются в конце.
    pub fn step(&mut self, m: &mut Bus) -> u32 {
        let t0 = m.ticked;
        let n = self.exec(m);
        let done = (m.ticked - t0) as u32;
        if n > done { m.tick(n - done); }
        n.max(done)
    }

    fn exec(&mut self, m: &mut Bus) -> u32 {
        let pending = m.ie & m.iflag & 0x1F;
        if pending != 0 {
            self.halted = false;
            if self.ime {
                let bit = pending.trailing_zeros();
                self.ime = false;
                m.iflag &= !(1 << bit);
                self.push(m, self.pc);
                self.pc = 0x40 + bit as u16 * 8;
                return 5;
            }
        }
        if self.halted { return 1; }
        if self.ei_delay { self.ime = true; self.ei_delay = false; }

        let op = self.imm(m);
        if self.halt_bug { self.pc = self.pc.wrapping_sub(1); self.halt_bug = false; }
        let (y, z, p) = ((op >> 3) & 7, op & 7, (op >> 4) & 3);
        match op {
            0x00 => 1,
            0x10 => { self.imm(m); m.stop(); 1 } // STOP
            0x76 => {
                // Ошибка HALT: при IME=0 и ожидающем прерывании процессор не засыпает,
                // а следующий байт читается дважды.
                if !self.ime && m.ie & m.iflag & 0x1F != 0 { self.halt_bug = true } else { self.halted = true }
                1
            }
            0x08 => {
                let a = self.imm16(m);
                let [lo, hi] = self.sp.to_le_bytes();
                m.wr(a, lo); m.wr(a.wrapping_add(1), hi); 5
            }
            0x18 | 0x20 | 0x28 | 0x30 | 0x38 => {
                let e = self.imm(m) as i8;
                if op == 0x18 || self.cond(y - 4) { self.pc = self.pc.wrapping_add(e as u16); 3 } else { 2 }
            }
            0x01 | 0x11 | 0x21 | 0x31 => { let v = self.imm16(m); self.set_rp(p, v); 3 }
            0x09 | 0x19 | 0x29 | 0x39 => {
                let (hl, v) = (self.pair(H), self.rp(p));
                let z = self.flag(ZF);
                self.flags(z, false, (hl & 0xFFF) + (v & 0xFFF) > 0xFFF, hl as u32 + v as u32 > 0xFFFF);
                self.set_pair(H, hl.wrapping_add(v)); 2
            }
            0x02 | 0x12 | 0x22 | 0x32 | 0x0A | 0x1A | 0x2A | 0x3A => {
                let addr = match p { 0 => self.pair(B), 1 => self.pair(D), _ => self.pair(H) };
                if op & 8 == 0 { m.wr(addr, self.r[A]) } else { self.r[A] = m.rd(addr) }
                if p >= 2 { self.set_pair(H, addr.wrapping_add(if p == 2 { 1 } else { 0xFFFF })); }
                2
            }
            0x03 | 0x13 | 0x23 | 0x33 => { let v = self.rp(p).wrapping_add(1); self.set_rp(p, v); 2 }
            0x0B | 0x1B | 0x2B | 0x3B => { let v = self.rp(p).wrapping_sub(1); self.set_rp(p, v); 2 }
            _ if op < 0x40 && (z == 4 || z == 5) => { // INC r / DEC r
                let v = self.get(m, y);
                let c = self.flag(CF);
                let res = if z == 4 { v.wrapping_add(1) } else { v.wrapping_sub(1) };
                self.set(m, y, res);
                self.flags(res == 0, z == 5, v & 15 == if z == 4 { 15 } else { 0 }, c);
                if y == 6 { 3 } else { 1 }
            }
            _ if op < 0x40 && z == 6 => { let v = self.imm(m); self.set(m, y, v); if y == 6 { 3 } else { 2 } }
            0x07 | 0x0F | 0x17 | 0x1F => { self.r[A] = self.rot(y, self.r[A]); self.r[F] &= CF; 1 }
            0x27 => { // DAA
                let (n, h, mut c) = (self.flag(NF), self.flag(HF), self.flag(CF));
                let mut a = self.r[A];
                let mut adj = 0;
                if h || (!n && a & 15 > 9) { adj |= 6; }
                if c || (!n && a > 0x99) { adj |= 0x60; c = true; }
                a = if n { a.wrapping_sub(adj) } else { a.wrapping_add(adj) };
                self.r[A] = a;
                self.flags(a == 0, n, false, c); 1
            }
            0x2F => { self.r[A] = !self.r[A]; self.r[F] |= NF | HF; 1 }
            0x37 => { self.r[F] = (self.r[F] & ZF) | CF; 1 }
            0x3F => { self.r[F] = (self.r[F] & (ZF | CF)) ^ CF; 1 }
            0x40..=0x7F => { let v = self.get(m, z); self.set(m, y, v); if y == 6 || z == 6 { 2 } else { 1 } }
            0x80..=0xBF => { let v = self.get(m, z); self.alu(y, v); if z == 6 { 2 } else { 1 } }
            0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => { let v = self.imm(m); self.alu(y, v); 2 }
            0xC0 | 0xC8 | 0xD0 | 0xD8 => if self.cond(y) { self.pc = self.pop(m); 5 } else { 2 },
            0xC9 => { self.pc = self.pop(m); 4 }
            0xD9 => { self.pc = self.pop(m); self.ime = true; 4 }
            0xC1 | 0xD1 | 0xE1 | 0xF1 => {
                let v = self.pop(m);
                if p == 3 { self.r[A] = (v >> 8) as u8; self.r[F] = v as u8 & 0xF0; }
                else { self.set_rp(p, v) }
                3
            }
            0xC5 | 0xD5 | 0xE5 | 0xF5 => {
                let v = if p == 3 { u16::from_be_bytes([self.r[A], self.r[F]]) } else { self.rp(p) };
                self.push(m, v); 4
            }
            0xC2 | 0xC3 | 0xCA | 0xD2 | 0xDA => {
                let a = self.imm16(m);
                if op == 0xC3 || self.cond(y) { self.pc = a; 4 } else { 3 }
            }
            0xC4 | 0xCC | 0xCD | 0xD4 | 0xDC => {
                let a = self.imm16(m);
                if op == 0xCD || self.cond(y) { self.push(m, self.pc); self.pc = a; 6 } else { 3 }
            }
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                self.push(m, self.pc); self.pc = y as u16 * 8; 4
            }
            0xE0 => { let a = 0xFF00 | self.imm(m) as u16; m.wr(a, self.r[A]); 3 }
            0xF0 => { let a = 0xFF00 | self.imm(m) as u16; self.r[A] = m.rd(a); 3 }
            0xE2 => { m.wr(0xFF00 | self.r[C] as u16, self.r[A]); 2 }
            0xF2 => { self.r[A] = m.rd(0xFF00 | self.r[C] as u16); 2 }
            0xEA => { let a = self.imm16(m); m.wr(a, self.r[A]); 4 }
            0xFA => { let a = self.imm16(m); self.r[A] = m.rd(a); 4 }
            0xE8 => { self.sp = self.sp_offset(m); 4 }
            0xF8 => { let v = self.sp_offset(m); self.set_pair(H, v); 3 }
            0xF9 => { self.sp = self.pair(H); 2 }
            0xE9 => { self.pc = self.pair(H); 1 }
            0xF3 => { self.ime = false; self.ei_delay = false; 1 }
            0xFB => { self.ei_delay = true; 1 }
            0xCB => {
                let op = self.imm(m);
                let (x, y, z) = (op >> 6, (op >> 3) & 7, op & 7);
                let v = self.get(m, z);
                match x {
                    0 => { let r = self.rot(y, v); self.set(m, z, r) }
                    1 => self.r[F] = (self.r[F] & CF) | HF | if v & (1 << y) == 0 { ZF } else { 0 },
                    2 => self.set(m, z, v & !(1 << y)),
                    _ => self.set(m, z, v | (1 << y)),
                }
                if z != 6 { 2 } else if x == 1 { 3 } else { 4 }
            }
            _ => { self.halted = true; 1 } // несуществующие опкоды
        }
    }
}

crate::impl_state!(Cpu; r, sp, pc, ime, ei_delay, halted, halt_bug);
