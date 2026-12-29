pub mod apu;
pub mod bus;
pub mod cgb;
mod wide2;
pub mod cart;
pub mod state;
pub mod widescreen;
pub mod cpu;
pub mod ppu;

pub struct GameBoy { pub cpu: cpu::Cpu, pub bus: bus::Bus }

impl GameBoy {
    /// Включает режим GBC. Вызывать сразу после создания, до первого такта.
    pub fn enable_cgb(&mut self) {
        self.bus.cgb = Some(Box::default());
        // регистры после загрузчика GBC: A=0x11 говорит игре, что это цветная консоль
        self.cpu.r = [0, 0, 0xFF, 0x56, 0, 0x0D, 0x80, 0x11];
    }
    /// Снимок всего состояния (процессор, память, графика, звук, картридж).
    pub fn save_state(&self) -> Vec<u8> {
        use state::State;
        let mut w = b"GBST".to_vec();
        w.push(1);
        self.bus.cart.rom_id().save(&mut w);
        self.cpu.save(&mut w);
        self.bus.save(&mut w);
        if let Some(c) = &self.bus.cgb { c.save(&mut w); }
        w
    }
    /// Загружает снимок. Возвращает false, если он от другой игры или повреждён (тогда состояние не меняется).
    pub fn load_state(&mut self, d: &[u8]) -> bool {
        use state::State;
        if d.len() != self.save_state().len() || &d[..4] != b"GBST" || d[4] != 1 { return false; }
        let mut r = state::R::new(&d[5..]);
        let mut id = 0u32;
        id.load(&mut r);
        if id != self.bus.cart.rom_id() { return false; }
        self.cpu.load(&mut r);
        self.bus.load(&mut r);
        if let Some(c) = &mut self.bus.cgb { c.load(&mut r); }
        self.bus.apu.clear_samples();
        self.bus.cart.dirty = true; // чтобы ОЗУ картриджа сохранилось заново
        r.ok
    }
    pub fn new(rom: &[u8]) -> Self { GameBoy { cpu: cpu::Cpu::new(), bus: bus::Bus::new(rom) } }
    pub fn run(&mut self, mcycles: u32) {
        // считаем в половинах обычного такта: на двойной скорости такт процессора вдвое короче
        let mut done = 0;
        while done < mcycles * 2 {
            let n = self.cpu.step(&mut self.bus);
            done += if self.bus.double_speed() { n } else { n * 2 };
        }
    }
}

// Простой интерфейс для браузера без сторонних библиотек.
static mut ROM: Vec<u8> = Vec::new();
static mut GB: Option<GameBoy> = None;
static mut SAVE: Vec<u8> = Vec::new();
static mut NOW: u64 = 0;

#[no_mangle]
pub extern "C" fn rom_buffer(len: usize) -> *mut u8 {
    unsafe { let r = &mut *std::ptr::addr_of_mut!(ROM); r.clear(); r.resize(len, 0); r.as_mut_ptr() }
}
static mut CGB_ON: bool = false;
#[no_mangle]
pub extern "C" fn start() {
    unsafe {
        let mut g = GameBoy::new(&*std::ptr::addr_of!(ROM));
        // 0xC0: игра только для GBC, цвет включается всегда; 0x80: поддерживает, решает настройка
        let flag = (&*std::ptr::addr_of!(ROM)).get(0x143).copied().unwrap_or(0);
        if flag == 0xC0 || (CGB_ON && flag & 0x80 != 0) { g.enable_cgb(); }
        g.bus.cart.init_clock(NOW);
        *std::ptr::addr_of_mut!(GB) = Some(g);
    }
}
#[no_mangle]
pub extern "C" fn run_frame() {
    unsafe { if let Some(g) = (*std::ptr::addr_of_mut!(GB)).as_mut() { g.bus.apu.clear_samples(); g.run(17556) } }
}
#[no_mangle]
pub extern "C" fn serial_ptr() -> *const u8 {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(std::ptr::null(), |g| g.bus.serial.as_ptr()) }
}
#[no_mangle]
pub extern "C" fn serial_len() -> usize {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(0, |g| g.bus.serial.len()) }
}
#[no_mangle]
pub extern "C" fn fb_ptr() -> *const u32 {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(std::ptr::null(), |g| g.bus.fb.as_ptr()) }
}
#[no_mangle]
pub extern "C" fn set_buttons(b: u8) {
    unsafe { if let Some(g) = (*std::ptr::addr_of_mut!(GB)).as_mut() { g.bus.set_buttons(b) } }
}
#[no_mangle]
pub extern "C" fn check_rom() -> u8 {
    unsafe { cart::Cart::supported(&*std::ptr::addr_of!(ROM)) as u8 }
}
#[no_mangle]
pub extern "C" fn ram_ptr() -> *mut u8 {
    unsafe { (*std::ptr::addr_of_mut!(GB)).as_mut().map_or(std::ptr::null_mut(), |g| g.bus.cart.ram.as_mut_ptr()) }
}
#[no_mangle]
pub extern "C" fn ram_len() -> usize {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(0, |g| g.bus.cart.ram.len()) }
}
#[no_mangle]
pub extern "C" fn has_battery() -> u8 {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(0, |g| (g.bus.cart.battery && (!g.bus.cart.ram.is_empty() || g.bus.cart.has_rtc())) as u8) }
}
/// 1, если ОЗУ менялось с прошлого вызова.
#[no_mangle]
pub extern "C" fn take_dirty() -> u8 {
    unsafe { (*std::ptr::addr_of_mut!(GB)).as_mut().map_or(0, |g| std::mem::take(&mut g.bus.cart.dirty) as u8) }
}

#[no_mangle]
pub extern "C" fn audio_ptr() -> *const f32 {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(std::ptr::null(), |g| g.bus.apu.samples_ptr()) }
}
#[no_mangle]
pub extern "C" fn audio_len() -> usize {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(0, |g| g.bus.apu.samples_len()) }
}
/// Текущее время (секунды Unix). Браузер вызывает перед запуском и каждый кадр.
#[no_mangle]
pub extern "C" fn set_time(now: f64) {
    unsafe {
        NOW = if now > 0.0 { now as u64 } else { 0 };
        if let Some(g) = (*std::ptr::addr_of_mut!(GB)).as_mut() { g.bus.cart.set_now(NOW); }
    }
}
/// Готовит сохранение (ОЗУ и часы) и возвращает его длину; данные читаются через save_ptr.
#[no_mangle]
pub extern "C" fn save_prepare() -> usize {
    unsafe {
        let data = (*std::ptr::addr_of_mut!(GB)).as_mut().map_or(Vec::new(), |g| g.bus.cart.save_data());
        *std::ptr::addr_of_mut!(SAVE) = data;
        (*std::ptr::addr_of!(SAVE)).len()
    }
}
#[no_mangle]
pub extern "C" fn save_ptr() -> *const u8 { unsafe { (*std::ptr::addr_of!(SAVE)).as_ptr() } }
/// Выделяет буфер под загружаемое сохранение.
#[no_mangle]
pub extern "C" fn save_buffer(len: usize) -> *mut u8 {
    unsafe { let r = &mut *std::ptr::addr_of_mut!(SAVE); r.clear(); r.resize(len, 0); r.as_mut_ptr() }
}
/// Применяет сохранение из буфера. 1, если размер подошёл к игре.
#[no_mangle]
pub extern "C" fn save_load() -> u8 {
    unsafe {
        let d = (*std::ptr::addr_of!(SAVE)).clone();
        (*std::ptr::addr_of_mut!(GB)).as_mut().map_or(0, |g| g.bus.cart.load_data(&d) as u8)
    }
}

static mut SNAP: Vec<u8> = Vec::new();
/// Снимок состояния: готовит данные и возвращает их длину (читаются через state_ptr).
#[no_mangle]
pub extern "C" fn state_save() -> usize {
    unsafe {
        let d = (*std::ptr::addr_of!(GB)).as_ref().map_or(Vec::new(), |g| g.save_state());
        *std::ptr::addr_of_mut!(SNAP) = d;
        (*std::ptr::addr_of!(SNAP)).len()
    }
}
#[no_mangle]
pub extern "C" fn state_ptr() -> *const u8 { unsafe { (*std::ptr::addr_of!(SNAP)).as_ptr() } }
#[no_mangle]
pub extern "C" fn state_buffer(len: usize) -> *mut u8 {
    unsafe { let r = &mut *std::ptr::addr_of_mut!(SNAP); r.clear(); r.resize(len, 0); r.as_mut_ptr() }
}
/// Загружает снимок из буфера. 1 при успехе.
#[no_mangle]
pub extern "C" fn state_load() -> u8 {
    unsafe {
        let d = (*std::ptr::addr_of!(SNAP)).clone();
        (*std::ptr::addr_of_mut!(GB)).as_mut().map_or(0, |g| g.load_state(&d) as u8)
    }
}

/// Широкий экран: пресет 0..3. Возвращает 0, если игра не поддерживается.
#[no_mangle]
pub extern "C" fn wide_set(preset: u8) -> u8 {
    unsafe { (*std::ptr::addr_of_mut!(GB)).as_mut().map_or(0, |g| g.bus.wide_set(preset)) }
}
/// 1, если для запущенной игры доступен широкий экран.
#[no_mangle]
pub extern "C" fn wide_supported() -> u8 {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(0, |g| (if g.bus.cgb.is_some() { g.bus.wide.crystal } else { g.bus.wide.profile.is_some() }) as u8) }
}
#[no_mangle]
pub extern "C" fn wide_width() -> usize { unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(160, |g| g.bus.wide.size().0) } }
#[no_mangle]
pub extern "C" fn wide_height() -> usize { unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(144, |g| g.bus.wide.size().1) } }
#[no_mangle]
pub extern "C" fn wide_ptr() -> *const u32 {
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(std::ptr::null(), |g| g.bus.wide.buf.as_ptr()) }
}
#[no_mangle]
pub extern "C" fn mem_ptr() -> *const u8 { unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(std::ptr::null(), |g| g.bus.mem.as_ptr()) } }
#[no_mangle]
pub extern "C" fn sprite_hold_set(on: u8) { unsafe { if let Some(g) = (*std::ptr::addr_of_mut!(GB)).as_mut() { g.bus.ppu.hold_on = on != 0; } } }
#[no_mangle]
pub extern "C" fn set_cgb(on: u8) { unsafe { CGB_ON = on != 0; } }
