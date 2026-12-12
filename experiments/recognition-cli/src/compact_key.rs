//! Exact 1024-bucket compact key experiments; native recognition only.
//! Slot index recovers the omitted low ten position bits for each rule.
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
const SLOTS: usize = 1024;

#[repr(C)]
pub(crate) struct Cache {
    entries: [Entry; SLOTS],
    #[cfg(feature = "memo-key-bitmap")]
    valid: [u32; SLOTS / 32],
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
            entries: [EMPTY; SLOTS],
            #[cfg(feature = "memo-key-bitmap")]
            valid: [0; SLOTS / 32],
        }
    }

    #[inline(always)]
    pub(crate) fn clear(&mut self) {
        #[cfg(feature = "memo-key-bitmap")]
        self.valid.fill(0);
        #[cfg(not(feature = "memo-key-bitmap"))]
        self.entries.fill(EMPTY);
    }

    #[inline(always)]
    pub(crate) fn get(&self, idx: usize, key: u64, generation: u32) -> Option<i32> {
        if !current(key, generation) {
            return None;
        }
        #[cfg(feature = "memo-key-bitmap")]
        if self
            .valid
            .get(idx >> 5)
            .is_none_or(|word| word & (1 << (idx & 31)) == 0)
        {
            return None;
        }
        let e = self.entries.get(idx)?;
        #[cfg(not(feature = "memo-key-bitmap"))]
        if e.val == i32::MIN {
            return None;
        }
        (e.tag == tag(key)).then_some(e.val)
    }

    #[inline(always)]
    pub(crate) fn set(&mut self, idx: usize, key: u64, val: i32, generation: u32) {
        if let Some(e) = self.entries.get_mut(idx) {
            let live = current(key, generation);
            #[cfg(feature = "memo-key-bitmap")]
            {
                if let Some(word) = self.valid.get_mut(idx >> 5) {
                    let bit = 1 << (idx & 31);
                    if live {
                        *word |= bit;
                        *e = Entry { tag: tag(key), val };
                    } else {
                        // A stale write evicts the current resident in the
                        // full-key implementation too. Do not ignore it.
                        *word &= !bit;
                    }
                }
            }
            #[cfg(not(feature = "memo-key-bitmap"))]
            {
                // Canonical grammar results are -1 or a nonnegative
                // input position. Reserve MIN as the empty sentinel.
                assert!(val != i32::MIN, "invalid memo result sentinel");
                *e = if live {
                    Entry { tag: tag(key), val }
                } else {
                    EMPTY
                };
            }
        }
    }
}

const _: () = assert!(core::mem::size_of::<Entry>() == 8);
#[cfg(feature = "memo-key-bitmap")]
const _: () = assert!(core::mem::size_of::<Cache>() == 8320);
#[cfg(not(feature = "memo-key-bitmap"))]
const _: () = assert!(core::mem::size_of::<Cache>() == 8192);
