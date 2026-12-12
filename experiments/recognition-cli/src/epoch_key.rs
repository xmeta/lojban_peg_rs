//! Exact bucket-local tags with a fast epoch class and lossless fallback.
#[derive(Clone, Copy)]
#[repr(C)]
struct Entry {
    tag: u32,
    val: i32,
}
const EMPTY: Entry = Entry {
    tag: 0,
    val: i32::MIN,
};
const LOW: u32 = (1 << 20) - 1;
const STEP: u32 = 1 << 20;

#[repr(C)]
pub(crate) struct Cache {
    entries: [Entry; 1024],
    // Nonzero: epoch occupies high 12 bits. Zero: all 32 tag bits
    // are position/rule, and MIN value denotes an invalid entry.
    epoch: u32,
}

#[inline(always)]
const fn tag(key: u64) -> u32 {
    ((key >> 42) as u32) << 10 | (key as u32 & 1023)
}
#[inline(always)]
const fn current(key: u64, generation: u32) -> bool {
    (key as u32 & !1023) == generation && generation != 0
}

impl Cache {
    pub(crate) const fn new() -> Self {
        Self {
            entries: [EMPTY; 1024],
            epoch: STEP,
        }
    }

    #[inline(always)]
    pub(crate) fn clear(&mut self) {
        let next = self.epoch.wrapping_add(STEP);
        if self.epoch == 0 || next == 0 {
            self.entries.fill(EMPTY);
            self.epoch = STEP;
        } else {
            self.epoch = next;
        }
    }

    #[cold]
    #[inline(never)]
    fn expand(&mut self) {
        // Preserve every current resident; remove only expired entries.
        for e in &mut self.entries {
            if e.tag & !LOW == self.epoch {
                e.tag &= LOW;
            } else {
                *e = EMPTY;
            }
        }
        self.epoch = 0;
    }

    #[inline(always)]
    pub(crate) fn get(&self, idx: usize, key: u64, generation: u32) -> Option<i32> {
        if !current(key, generation) {
            return None;
        }
        let t = tag(key);
        let e = self.entries.get(idx)?;
        if self.epoch == 0 {
            (e.val != i32::MIN && e.tag == t).then_some(e.val)
        } else {
            (t <= LOW && e.tag == (self.epoch | t)).then_some(e.val)
        }
    }

    #[inline(always)]
    pub(crate) fn set(&mut self, idx: usize, key: u64, val: i32, generation: u32) {
        if idx >= self.entries.len() {
            return;
        }
        if !current(key, generation) {
            self.entries[idx] = EMPTY;
            return;
        }
        assert!(val != i32::MIN, "invalid memo result sentinel");
        let t = tag(key);
        if self.epoch != 0 && t > LOW {
            self.expand();
        }
        self.entries[idx] = Entry {
            tag: self.epoch | t,
            val,
        };
    }
}
const _: () = assert!(core::mem::size_of::<Cache>() == 8196);
