pub mod apu;
pub mod bus;
pub mod cart;
pub mod cpu;
pub mod ppu;

pub struct GameBoy { pub cpu: cpu::Cpu, pub bus: bus::Bus }

impl GameBoy {
    pub fn new(rom: &[u8]) -> Self { GameBoy { cpu: cpu::Cpu::new(), bus: bus::Bus::new(rom) } }
    pub fn run(&mut self, mcycles: u32) {
        let mut done = 0;
        while done < mcycles {
            let n = self.cpu.step(&mut self.bus);
            self.bus.tick(n);
            done += n;
        }
    }
}

// Простой интерфейс для браузера без сторонних библиотек.
static mut ROM: Vec<u8> = Vec::new();
static mut GB: Option<GameBoy> = None;

#[no_mangle]
pub extern "C" fn rom_buffer(len: usize) -> *mut u8 {
    unsafe { let r = &mut *std::ptr::addr_of_mut!(ROM); r.clear(); r.resize(len, 0); r.as_mut_ptr() }
}
#[no_mangle]
pub extern "C" fn start() {
    unsafe { *std::ptr::addr_of_mut!(GB) = Some(GameBoy::new(&*std::ptr::addr_of!(ROM))); }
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
    unsafe { (*std::ptr::addr_of!(GB)).as_ref().map_or(0, |g| (g.bus.cart.battery && !g.bus.cart.ram.is_empty()) as u8) }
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
