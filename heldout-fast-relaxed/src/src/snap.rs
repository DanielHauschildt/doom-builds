//! Compact transfer of per-picture tables: a shared base table plus the entries that differ
//! from it. The game thread keeps a private copy of the base, so a snapshot costs one pass
//! over hot memory and writes only the changes.
//!
//! Base tables are leaked on purpose: they are made rarely (a few per level) and plain
//! references avoid reference counts on cache lines shared with the drawing threads.


#[derive(Clone)]
pub struct Snap<T: 'static> {
    pub base: &'static [T],
    pub ver: u32,
    pub delta: Vec<(u32, T)>,
}

impl<T: 'static> Default for Snap<T> {
    fn default() -> Self {
        Snap { base: &[], ver: u32::MAX, delta: Vec::new() }
    }
}

pub struct SnapSrc<T: 'static> {
    base: &'static [T],
    shadow: Vec<T>,
    ver: u32,
    pub cur: Vec<T>,
}

impl<T: Copy + PartialEq + 'static> SnapSrc<T> {
    pub fn new() -> Self {
        SnapSrc { base: &[], shadow: Vec::new(), ver: 0, cur: Vec::new() }
    }

    /// Takes `self.cur` (the current table) into `out`, reusing `out`'s delta buffer.
    pub fn snap(&mut self, out: &mut Snap<T>) {
        out.delta.clear();
        if self.cur.len() == self.shadow.len() {
            let limit = self.cur.len() / 8 + 16;
            // compare blocks of 16 entries as bytes first (the table types have no padding)
            let sz = std::mem::size_of::<T>();
            let cb = unsafe { std::slice::from_raw_parts(self.cur.as_ptr() as *const u8, self.cur.len() * sz) };
            let sb = unsafe { std::slice::from_raw_parts(self.shadow.as_ptr() as *const u8, self.shadow.len() * sz) };
            let mut i0 = 0;
            while i0 < self.cur.len() {
                let i1 = (i0 + 16).min(self.cur.len());
                if cb[i0 * sz..i1 * sz] != sb[i0 * sz..i1 * sz] {
                    for i in i0..i1 {
                        if self.cur[i] != self.shadow[i] {
                            out.delta.push((i as u32, self.cur[i]));
                        }
                    }
                }
                i0 = i1;
            }
            if out.delta.len() <= limit {
                out.base = self.base;
                out.ver = self.ver;
                return;
            }
            out.delta.clear();
        }
        self.shadow.clear();
        self.shadow.extend_from_slice(&self.cur);
        self.base = leak(&self.cur);
        self.ver = self.ver.wrapping_add(1);
        out.base = self.base;
        out.ver = self.ver;
    }
}

impl<T: Copy + 'static> SnapSrc<T> {
    /// Snapshot with a known change list: `rebase` replaces the base by `self.cur`.
    pub fn snap_known(&mut self, out: &mut Snap<T>, rebase: bool, delta: impl Iterator<Item = (u32, T)>) {
        if rebase {
            self.base = leak(&self.cur);
            self.ver = self.ver.wrapping_add(1);
        }
        out.delta.clear();
        out.delta.extend(delta);
        out.base = self.base;
        out.ver = self.ver;
    }
}

pub struct SnapDst<T> {
    pub local: Vec<T>,
    ver: Option<u32>,
    patched: Vec<u32>,
}

impl<T: Copy + 'static> SnapDst<T> {
    pub fn new() -> Self {
        SnapDst { local: Vec::new(), ver: None, patched: Vec::new() }
    }

    /// Makes `self.local` equal to the table described by `s`.
    pub fn apply(&mut self, s: &Snap<T>) {
        if self.ver != Some(s.ver) || self.local.len() != s.base.len() {
            self.local.clear();
            self.local.extend_from_slice(&s.base);
            self.ver = Some(s.ver);
        } else {
            for &i in self.patched.iter() {
                self.local[i as usize] = s.base[i as usize];
            }
        }
        self.patched.clear();
        for &(i, v) in s.delta.iter() {
            self.local[i as usize] = v;
            self.patched.push(i);
        }
    }
}

fn leak<T: Copy + 'static>(v: &[T]) -> &'static [T] {
    Box::leak(v.to_vec().into_boxed_slice())
}
