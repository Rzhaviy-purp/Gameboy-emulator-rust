//! Снимки состояния эмулятора: простая бинарная сериализация без внешних библиотек.

pub struct R<'a> { d: &'a [u8], i: usize, pub ok: bool }

impl<'a> R<'a> {
    pub fn new(d: &'a [u8]) -> Self { R { d, i: 0, ok: true } }
    pub fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut out = [0u8; N];
        if self.i + N <= self.d.len() { out.copy_from_slice(&self.d[self.i..self.i + N]); self.i += N; }
        else { self.ok = false; self.i = self.d.len(); }
        out
    }
}

pub trait State {
    fn save(&self, w: &mut Vec<u8>);
    fn load(&mut self, r: &mut R);
}

macro_rules! num {
    ($($t:ty),*) => { $( impl State for $t {
        fn save(&self, w: &mut Vec<u8>) { w.extend_from_slice(&self.to_le_bytes()) }
        fn load(&mut self, r: &mut R) { *self = <$t>::from_le_bytes(r.bytes()) }
    } )* };
}
num!(u8, u16, u32, u64, i32, i64, f32);

impl State for bool {
    fn save(&self, w: &mut Vec<u8>) { w.push(*self as u8) }
    fn load(&mut self, r: &mut R) { *self = r.bytes::<1>()[0] != 0 }
}
impl State for usize {
    fn save(&self, w: &mut Vec<u8>) { (*self as u64).save(w) }
    fn load(&mut self, r: &mut R) { let mut v = 0u64; v.load(r); *self = v as usize }
}
impl State for Option<u64> {
    fn save(&self, w: &mut Vec<u8>) { self.is_some().save(w); self.unwrap_or(0).save(w) }
    fn load(&mut self, r: &mut R) {
        let (mut some, mut v) = (false, 0u64);
        some.load(r); v.load(r);
        *self = if some { Some(v) } else { None };
    }
}
impl<T: State, const N: usize> State for [T; N] {
    fn save(&self, w: &mut Vec<u8>) { for x in self { x.save(w) } }
    fn load(&mut self, r: &mut R) { for x in self.iter_mut() { x.load(r) } }
}
impl State for Vec<u8> {
    fn save(&self, w: &mut Vec<u8>) { (self.len() as u64).save(w); w.extend_from_slice(self) }
    fn load(&mut self, r: &mut R) {
        let mut n = 0u64; n.load(r);
        let n = n as usize;
        if n != self.len() || r.i + n > r.d.len() { r.ok = false; r.i = r.d.len(); return; }
        self.copy_from_slice(&r.d[r.i..r.i + n]); r.i += n;
    }
}
impl State for Box<[u8; 0x10000]> {
    fn save(&self, w: &mut Vec<u8>) { w.extend_from_slice(&self[..]) }
    fn load(&mut self, r: &mut R) {
        if r.i + 0x10000 > r.d.len() { r.ok = false; r.i = r.d.len(); return; }
        self.copy_from_slice(&r.d[r.i..r.i + 0x10000]); r.i += 0x10000;
    }
}

/// Реализует `State` для структуры по списку её полей. Вызывается в модуле структуры (там видны приватные поля).
#[macro_export]
macro_rules! impl_state {
    ($t:ty; $($f:ident),* $(,)?) => {
        impl $crate::state::State for $t {
            fn save(&self, w: &mut Vec<u8>) { $( $crate::state::State::save(&self.$f, w); )* }
            fn load(&mut self, r: &mut $crate::state::R) { $( $crate::state::State::load(&mut self.$f, r); )* }
        }
    };
}
