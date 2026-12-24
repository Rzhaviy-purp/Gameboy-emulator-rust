//! Game Boy DMG audio processing unit (APU).
//! Clocked at the 4,194,304 Hz base clock. Audio is emitted as interleaved
//! stereo f32 samples for the browser's Web Audio API.

const CPU_HZ: u64 = 4_194_304;
pub const SAMPLE_RATE: u64 = 48_000;
// Часть игр (например, голос Пикачу в Yellow) передаёт звук однобитным потоком с частотой около 23 кГц.
// Настоящее железо сглаживает его аналоговым фильтром, поэтому нужен сильный ФНЧ до понижения частоты.
const LP_POLES: usize = 4;
/// Обнуляет очень малые значения, чтобы фильтры не уходили в денормализованные числа (они сильно замедляют расчёт).
fn flush(x: f32) -> f32 { if x.abs() < 1e-15 { 0.0 } else { x } }
const LP_ALPHA: f32 = 0.0295; // срез около 10 кГц при частоте обновления микса 2,1 МГц
const HP_ALPHA: f32 = 0.0036; // срез около 27 Гц: убирает постоянную составляющую, как конденсатор в консоли

#[derive(Clone, Copy, Default)]
struct Square {
    enabled: bool,
    dac: bool,
    duty_pos: u8,
    timer: i32,
    length: u16,
    length_enable: bool,
    frequency: u16,
    volume: u8,
    envelope_period: u8,
    envelope_timer: u8,
    envelope_add: bool,
    sweep_shadow: u16,
    sweep_timer: u8,
    sweep_enabled: bool,
    sweep_negate_used: bool,
}

#[derive(Clone, Copy, Default)]
struct Wave {
    enabled: bool,
    dac: bool,
    timer: i32,
    length: u16,
    length_enable: bool,
    frequency: u16,
    position: u8,
}

#[derive(Clone, Copy)]
struct Noise {
    enabled: bool,
    dac: bool,
    timer: i32,
    length: u16,
    length_enable: bool,
    lfsr: u16,
    volume: u8,
    envelope_period: u8,
    envelope_timer: u8,
    envelope_add: bool,
}
impl Default for Noise {
    fn default() -> Self {
        Self { enabled: false, dac: false, timer: 0, length: 0, length_enable: false,
            lfsr: 0x7FFF, volume: 0, envelope_period: 0, envelope_timer: 0, envelope_add: false }
    }
}

pub struct Apu {
    regs: [u8; 0x30], // FF10..FF3F, including wave RAM
    square1: Square,
    square2: Square,
    wave: Wave,
    noise: Noise,
    powered: bool,
    frame_counter: u32,
    frame_step: u8,
    sample_phase: u64,
    samples: Vec<f32>,
    // Накопитель для усреднения звука между выходными сэмплами.
    acc_l: f32,
    acc_r: f32,
    acc_n: u32,
    mix_div: bool,
    // Фильтры: 4 однополюсных ФНЧ (аналоговый тракт) и срез постоянной составляющей.
    lp_l: [f32; LP_POLES],
    lp_r: [f32; LP_POLES],
    hp_l: f32,
    hp_r: f32,
}

impl Default for Apu {
    fn default() -> Self { Self::new() }
}

impl Apu {
    pub fn new() -> Self {
        let mut regs = [0; 0x30];
        // Wave RAM is deliberately left zeroed. NR52 starts powered on, as
        // it does after the DMG boot ROM has configured the sound hardware.
        regs[0x14] = 0x77; // NR50: maximum left/right volume, VIN disabled
        regs[0x15] = 0xF3; // NR51: boot-ROM channel routing
        regs[0x16] = 0x80;
        Self { regs, square1: Square::default(), square2: Square::default(),
            wave: Wave::default(), noise: Noise::default(), powered: true,
            frame_counter: 0, frame_step: 0, sample_phase: 0, samples: Vec::with_capacity(1800), acc_l: 0.0, acc_r: 0.0, acc_n: 0, mix_div: false, lp_l: [0.0; LP_POLES], lp_r: [0.0; LP_POLES], hp_l: 0.0, hp_r: 0.0 }
    }

    pub fn clear_samples(&mut self) { self.samples.clear(); }
    pub fn samples_ptr(&self) -> *const f32 { self.samples.as_ptr() }
    pub fn samples_len(&self) -> usize { self.samples.len() }

    pub fn read(&self, addr: u16) -> u8 {
        if !(0xFF10..=0xFF3F).contains(&addr) { return 0xFF; }
        let i = (addr - 0xFF10) as usize;
        if (0x20..=0x2F).contains(&i) { return self.regs[i]; }
        match i {
            0x00 => self.regs[i] | 0x80,
            0x01 => self.regs[i] | 0x3F,
            0x02 => self.regs[i] | 0x00,
            0x03 => 0xFF,
            0x04 => self.regs[i] | 0xBF,
            0x06 => self.regs[i] | 0x3F,
            0x07 => self.regs[i] | 0x00,
            0x08 => 0xFF,
            0x09 => self.regs[i] | 0xBF,
            0x0A => self.regs[i] | 0x7F,
            0x0B => 0xFF,
            0x0C => self.regs[i] | 0x9F,
            0x0D => 0xFF,
            0x0E => self.regs[i] | 0xBF,
            0x10 => 0xFF,                // NR41 (только запись)
            0x11 => self.regs[i] | 0x00, // NR42
            0x12 => self.regs[i] | 0x00, // NR43
            0x13 => self.regs[i] | 0xBF, // NR44
            0x14 => self.regs[i] | 0x00, // NR50
            0x15 => self.regs[i] | 0x00, // NR51
            0x16 => 0x70 | ((self.powered as u8) << 7)
                | ((self.square1.enabled as u8) << 0)
                | ((self.square2.enabled as u8) << 1)
                | ((self.wave.enabled as u8) << 2)
                | ((self.noise.enabled as u8) << 3),
            _ => 0xFF,
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        if !(0xFF10..=0xFF3F).contains(&addr) { return; }
        let i = (addr - 0xFF10) as usize;
        if (0x20..=0x2F).contains(&i) { self.regs[i] = value; return; }
        if i == 0x16 {
            let on = value & 0x80 != 0;
            if !on && self.powered {
                self.regs[..0x16].fill(0);
                self.square1 = Square::default(); self.square2 = Square::default();
                self.wave = Wave::default(); self.noise = Noise::default();
                self.frame_counter = 0; self.frame_step = 0;
            }
            self.powered = on;
            self.regs[0x16] = (on as u8) << 7;
            return;
        }
        if !self.powered { return; }
        self.regs[i] = value;
        match i {
            0x00 => { /* sweep configuration; applied by channel 1 */ }
            0x01 => self.square1.length = 64 - (value & 0x3F) as u16,
            0x02 => {
                self.square1.dac = value & 0xF8 != 0;
                if !self.square1.dac { self.square1.enabled = false; }
            }
            0x03 => self.square1.frequency = (self.square1.frequency & 0x700) | value as u16,
            0x04 => {
                self.square1.frequency = (self.square1.frequency & 0xFF) | (((value & 7) as u16) << 8);
                self.square1.length_enable = value & 0x40 != 0;
                if value & 0x80 != 0 { self.trigger_square(true); }
            }
            0x06 => self.square2.length = 64 - (value & 0x3F) as u16,
            0x07 => {
                self.square2.dac = value & 0xF8 != 0;
                if !self.square2.dac { self.square2.enabled = false; }
            }
            0x08 => self.square2.frequency = (self.square2.frequency & 0x700) | value as u16,
            0x09 => {
                self.square2.frequency = (self.square2.frequency & 0xFF) | (((value & 7) as u16) << 8);
                self.square2.length_enable = value & 0x40 != 0;
                if value & 0x80 != 0 { self.trigger_square(false); }
            }
            0x0A => {
                self.wave.dac = value & 0x80 != 0;
                if !self.wave.dac { self.wave.enabled = false; }
            }
            0x0B => self.wave.length = 256 - value as u16,
            0x0D => self.wave.frequency = (self.wave.frequency & 0x700) | value as u16,
            0x0E => {
                self.wave.frequency = (self.wave.frequency & 0xFF) | (((value & 7) as u16) << 8);
                self.wave.length_enable = value & 0x40 != 0;
                if value & 0x80 != 0 { self.trigger_wave(); }
            }
            0x10 => self.noise.length = 64 - (value & 0x3F) as u16,
            0x11 => {
                self.noise.dac = value & 0xF8 != 0;
                if !self.noise.dac { self.noise.enabled = false; }
            }
            0x12 => { /* polynomial counter; read directly from the register */ }
            0x13 => {
                self.noise.length_enable = value & 0x40 != 0;
                if value & 0x80 != 0 { self.trigger_noise(); }
            }
            _ => {}
        }
    }

    fn trigger_square(&mut self, first: bool) {
        let env_reg = if first { 0x02 } else { 0x07 };
        let env = self.regs[env_reg];
        if first {
            let ch = &mut self.square1;
            if ch.length == 0 { ch.length = 64; }
            ch.enabled = ch.dac;
            ch.timer = Self::square_period(ch.frequency) as i32;
            ch.duty_pos = 0;
            ch.volume = env >> 4;
            ch.envelope_period = env & 7;
            ch.envelope_timer = if ch.envelope_period == 0 { 8 } else { ch.envelope_period };
            ch.envelope_add = env & 8 != 0;
            ch.sweep_shadow = ch.frequency;
            let sweep = self.regs[0];
            ch.sweep_timer = if (sweep >> 4) & 7 == 0 { 8 } else { (sweep >> 4) & 7 };
            ch.sweep_enabled = (sweep & 0x70 != 0) || (sweep & 7 != 0);
            ch.sweep_negate_used = false;
        } else {
            let ch = &mut self.square2;
            if ch.length == 0 { ch.length = 64; }
            ch.enabled = ch.dac;
            ch.timer = Self::square_period(ch.frequency) as i32;
            ch.duty_pos = 0;
            ch.volume = env >> 4;
            ch.envelope_period = env & 7;
            ch.envelope_timer = if ch.envelope_period == 0 { 8 } else { ch.envelope_period };
            ch.envelope_add = env & 8 != 0;
        }
        if first && self.regs[0] & 7 != 0 && self.sweep_calculate().is_none() {
            self.square1.enabled = false;
        }
    }
    fn trigger_wave(&mut self) {
        if self.wave.length == 0 { self.wave.length = 256; }
        self.wave.enabled = self.wave.dac;
        self.wave.timer = Self::wave_period(self.wave.frequency) as i32;
        self.wave.position = 0;
    }
    fn trigger_noise(&mut self) {
        if self.noise.length == 0 { self.noise.length = 64; }
        self.noise.enabled = self.noise.dac;
        self.noise.timer = Self::noise_period(self.regs[0x12]) as i32;
        self.noise.lfsr = 0x7FFF;
        let env = self.regs[0x11];
        self.noise.volume = env >> 4;
        self.noise.envelope_period = env & 7;
        self.noise.envelope_timer = if self.noise.envelope_period == 0 { 8 } else { self.noise.envelope_period };
        self.noise.envelope_add = env & 8 != 0;
    }

    fn square_period(freq: u16) -> u32 { (2048u32.saturating_sub(freq as u32)).max(1) * 4 }
    fn wave_period(freq: u16) -> u32 { (2048u32.saturating_sub(freq as u32)).max(1) * 2 }
    fn noise_period(reg: u8) -> u32 {
        const DIV: [u32; 8] = [8, 16, 32, 48, 64, 80, 96, 112];
        DIV[(reg & 7) as usize] << (reg >> 4)
    }

    pub fn tick(&mut self, tcycles: u32) {
        for _ in 0..tcycles {
            if self.powered {
                self.tick_channels();
                self.frame_counter += 1;
                if self.frame_counter >= 8192 {
                    self.frame_counter = 0;
                    self.clock_frame_sequencer();
                }
            }
            // Берём среднее по тактам между выходными сэмплами, чтобы не было шума наложения.
            self.mix_div = !self.mix_div;
            if self.mix_div {
                let (mut l, mut r) = self.mix();
                for k in 0..LP_POLES {
                    self.lp_l[k] = flush(self.lp_l[k] + (l - self.lp_l[k]) * LP_ALPHA); l = self.lp_l[k];
                    self.lp_r[k] = flush(self.lp_r[k] + (r - self.lp_r[k]) * LP_ALPHA); r = self.lp_r[k];
                }
                self.acc_l += l; self.acc_r += r; self.acc_n += 1;
            }
            self.sample_phase += SAMPLE_RATE;
            if self.sample_phase >= CPU_HZ {
                self.sample_phase -= CPU_HZ;
                let (left, right) = if self.acc_n > 0 {
                    let n = self.acc_n as f32; (self.acc_l / n, self.acc_r / n)
                } else { self.mix() };
                self.acc_l = 0.0; self.acc_r = 0.0; self.acc_n = 0;
                self.hp_l = flush(self.hp_l + (left - self.hp_l) * HP_ALPHA);
                self.hp_r = flush(self.hp_r + (right - self.hp_r) * HP_ALPHA);
                self.samples.push(left - self.hp_l);
                self.samples.push(right - self.hp_r);
            }
        }
    }

    fn tick_channels(&mut self) {
        for ch in [&mut self.square1, &mut self.square2] {
            if ch.timer <= 1 { ch.timer = Self::square_period(ch.frequency) as i32; ch.duty_pos = (ch.duty_pos + 1) & 7; }
            else { ch.timer -= 1; }
        }
        if self.wave.timer <= 1 {
            self.wave.timer = Self::wave_period(self.wave.frequency) as i32;
            self.wave.position = (self.wave.position + 1) & 31;
        } else { self.wave.timer -= 1; }
        if self.noise.timer <= 1 {
            self.noise.timer = Self::noise_period(self.regs[0x12]) as i32;
            let bit = (self.noise.lfsr ^ (self.noise.lfsr >> 1)) & 1;
            self.noise.lfsr = (self.noise.lfsr >> 1) | (bit << 14);
            if self.regs[0x12] & 8 != 0 { self.noise.lfsr = (self.noise.lfsr & !(1 << 6)) | (bit << 6); }
        } else { self.noise.timer -= 1; }
    }

    fn clock_frame_sequencer(&mut self) {
        if self.frame_step & 1 == 0 {
            for ch in [&mut self.square1, &mut self.square2] {
                if ch.length_enable && ch.length > 0 { ch.length -= 1; if ch.length == 0 { ch.enabled = false; } }
            }
            if self.wave.length_enable && self.wave.length > 0 { self.wave.length -= 1; if self.wave.length == 0 { self.wave.enabled = false; } }
            if self.noise.length_enable && self.noise.length > 0 { self.noise.length -= 1; if self.noise.length == 0 { self.noise.enabled = false; } }
        }
        if self.frame_step == 2 || self.frame_step == 6 { self.clock_sweep(); }
        if self.frame_step == 7 {
            Self::clock_envelope(&mut self.square1);
            Self::clock_envelope(&mut self.square2);
            if self.noise.envelope_timer > 0 { self.noise.envelope_timer -= 1; }
            if self.noise.envelope_timer == 0 {
                self.noise.envelope_timer = if self.noise.envelope_period == 0 { 8 } else { self.noise.envelope_period };
                if self.noise.envelope_add && self.noise.volume < 15 { self.noise.volume += 1; }
                if !self.noise.envelope_add && self.noise.volume > 0 { self.noise.volume -= 1; }
            }
        }
        self.frame_step = (self.frame_step + 1) & 7;
    }
    fn clock_envelope(ch: &mut Square) {
        if ch.envelope_timer > 0 { ch.envelope_timer -= 1; }
        if ch.envelope_timer == 0 {
            ch.envelope_timer = if ch.envelope_period == 0 { 8 } else { ch.envelope_period };
            if ch.envelope_add && ch.volume < 15 { ch.volume += 1; }
            if !ch.envelope_add && ch.volume > 0 { ch.volume -= 1; }
        }
    }
    fn clock_sweep(&mut self) {
        if self.square1.sweep_timer > 0 { self.square1.sweep_timer -= 1; }
        if self.square1.sweep_timer != 0 { return; }
        let period = (self.regs[0] >> 4) & 7;
        self.square1.sweep_timer = if period == 0 { 8 } else { period };
        if !self.square1.sweep_enabled || period == 0 { return; }
        if let Some(new_freq) = self.sweep_calculate() {
            if self.regs[0] & 7 != 0 {
                self.square1.sweep_shadow = new_freq;
                self.square1.frequency = new_freq;
                self.regs[3] = new_freq as u8;
                self.regs[4] = (self.regs[4] & !7) | ((new_freq >> 8) as u8 & 7);
                if self.sweep_calculate().is_none() { self.square1.enabled = false; }
            }
        } else { self.square1.enabled = false; }
    }
    fn sweep_calculate(&mut self) -> Option<u16> {
        let shift = self.regs[0] & 7;
        let delta = self.square1.sweep_shadow >> shift;
        let result = if self.regs[0] & 8 != 0 {
            self.square1.sweep_negate_used = true;
            self.square1.sweep_shadow.checked_sub(delta)?
        } else { self.square1.sweep_shadow.checked_add(delta)? };
        if result > 2047 { None } else { Some(result) }
    }

    fn square_output(ch: &Square, duty: u8) -> u8 {
        const DUTY: [[u8; 8]; 4] = [
            [0,0,0,0,0,0,0,1], [1,0,0,0,0,0,0,1],
            [1,0,0,0,0,1,1,1], [0,1,1,1,1,1,1,0],
        ];
        if ch.enabled && ch.dac && DUTY[duty as usize & 3][ch.duty_pos as usize] != 0 { ch.volume } else { 0 }
    }
    fn mix(&self) -> (f32, f32) {
        if !self.powered { return (0.0, 0.0); }
        let c1 = Self::square_output(&self.square1, self.regs[1] >> 6) as f32;
        let c2 = Self::square_output(&self.square2, self.regs[6] >> 6) as f32;
        let wave_sample = (if self.wave.enabled && self.wave.dac {
            let byte = self.regs[0x20 + (self.wave.position / 2) as usize];
            let sample = if self.wave.position & 1 == 0 { byte >> 4 } else { byte & 0x0F };
            match (self.regs[0x0C] >> 5) & 3 { 0 => 0, 1 => sample, 2 => sample >> 1, _ => sample >> 2 }
        } else { 0 }) as f32;
        let noise_sample = (if self.noise.enabled && self.noise.dac && self.noise.lfsr & 1 == 0 { self.noise.volume } else { 0 }) as f32;
        let values = [c1, c2, wave_sample, noise_sample];
        let active = [self.square1.enabled && self.square1.dac,
            self.square2.enabled && self.square2.dac, self.wave.enabled && self.wave.dac,
            self.noise.enabled && self.noise.dac];
        let route = self.regs[0x15];
        let mut left = 0.0; let mut right = 0.0;
        for i in 0..4 {
            // Convert each active 4-bit DAC output to a bipolar signal.
            let value = if active[i] { values[i] / 7.5 - 1.0 } else { 0.0 };
            if route & (1 << i) != 0 { right += value; }
            if route & (1 << (i + 4)) != 0 { left += value; }
        }
        let left_gain = ((self.regs[0x14] >> 4) & 7) as f32 + 1.0;
        let right_gain = (self.regs[0x14] & 7) as f32 + 1.0;
        (left * left_gain / 32.0, right * right_gain / 32.0)
    }
}

crate::impl_state!(Square; enabled, dac, duty_pos, timer, length, length_enable, frequency, volume, envelope_period,
    envelope_timer, envelope_add, sweep_shadow, sweep_timer, sweep_enabled, sweep_negate_used);
crate::impl_state!(Wave; enabled, dac, timer, length, length_enable, frequency, position);
crate::impl_state!(Noise; enabled, dac, timer, length, length_enable, lfsr, volume, envelope_period, envelope_timer, envelope_add);
crate::impl_state!(Apu; regs, square1, square2, wave, noise, powered, frame_counter, frame_step, sample_phase,
    acc_l, acc_r, acc_n, mix_div, lp_l, lp_r, hp_l, hp_r);
