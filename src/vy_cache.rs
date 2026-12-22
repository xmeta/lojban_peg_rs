//! Bounded suffix-DP cache for long vowel/y runs.
//! Rent local indexes until their cumulative construction cost reaches
//! the cost of an input-wide index; promote on the next long-run miss.
//! Non-vowel/y bytes reset the suffix automaton.
//! The 256 KiB Wasm input cap needs at most 256 transitions per refill.
//! Native inputs above that cap use a wider stride. No heap allocation.
use core::num::NonZeroUsize;

use crate::tables::{at, cf, eval_vy_run, is_fd_pair, is_vy_run_byte, F_VY};

const BLOCK: usize = 256;
/// `BLOCK` を非零型で表したもの。`stride` は常にこれ以上なので、除数が 0 になることは型で排除される。
const BLOCK_NZ: NonZeroUsize = NonZeroUsize::MIN.saturating_add(BLOCK - 1);
const CHECKPOINTS: usize = 1024;

type Result = (bool, bool, bool, bool, i32, bool);

pub(crate) struct VyRunCache {
    start: usize,
    end: usize,
    stride: NonZeroUsize,
    mixed: bool,
    local_bytes: usize,
    states: [u8; CHECKPOINTS],
    chunk_start: usize,
    chunk_end: usize,
    values: [u8; BLOCK],
    #[cfg(any(test, feature = "audit-work"))]
    pub(crate) work: u64,
    #[cfg(any(test, feature = "audit-work"))]
    pub(crate) builds: u64,
}

impl VyRunCache {
    pub(crate) const fn new() -> Self {
        Self {
            start: 0,
            end: 0,
            stride: BLOCK_NZ,
            mixed: false,
            local_bytes: 0,
            states: [0; CHECKPOINTS],
            chunk_start: 0,
            chunk_end: 0,
            values: [0; BLOCK],
            #[cfg(any(test, feature = "audit-work"))]
            work: 0,
            #[cfg(any(test, feature = "audit-work"))]
            builds: 0,
        }
    }

    // All queries until the next reset must refer to the same input slice.
    pub(crate) fn clear(&mut self) {
        #[cfg(any(test, feature = "audit-work"))]
        {
            self.work = 0;
            self.builds = 0;
        }
        self.start = 0;
        self.end = 0;
        self.mixed = false;
        self.local_bytes = 0;
        self.chunk_start = 0;
        self.chunk_end = 0;
    }

    #[cfg(any(test, feature = "audit-work"))]
    pub(crate) fn promoted(&self) -> bool {
        self.mixed
    }

    #[inline(always)]
    pub(crate) fn count(&mut self, n: usize) {
        #[cfg(any(test, feature = "audit-work"))]
        {
            self.work += n as u64;
        }
        #[cfg(not(any(test, feature = "audit-work")))]
        let _ = n;
    }

    #[inline]
    pub(crate) fn eval(&mut self, s: &[u8], pos: usize) -> Result {
        self.count(1);
        if pos >= s.len() || cf(at(s, pos)) & F_VY == 0 {
            return eval_vy_run(s, pos, self);
        }
        let in_index = self.start <= pos && pos < self.end;
        let in_chunk = self.chunk_start <= pos && pos < self.chunk_end;
        if !in_index || (self.mixed && !in_chunk) {
            // Short suffixes must remain cheap even after promotion.
            // Probe only on a miss; a cached value costs one query.
            let mut end = pos;
            while end < s.len() && end - pos < 32 && is_vy_run_byte(at(s, end)) {
                self.count(1);
                end += 1;
            }
            if end - pos < 32 {
                return eval_vy_run(s, pos, self);
            }
        }
        if !in_index {
            // A local index of L bytes costs 2L-1 scan/DP iterations.
            // Rent until cumulative L reaches ceil(n/2), then buy on
            // the next long-run miss. No scan of a sparse input merely
            // because its second run was queried.
            if self.local_bytes >= s.len().div_ceil(2) {
                self.build_index::<true>(s, 0, s.len());
            } else {
                self.build_run(s, pos);
            }
        }
        // Re-evaluate chunk bounds: building an index invalidates them.
        if !(self.chunk_start <= pos && pos < self.chunk_end) {
            if self.mixed {
                self.fill_chunk::<true>(s, pos);
            } else {
                self.fill_chunk::<false>(s, pos);
            }
        }
        let v = self.values.get(pos - self.chunk_start);
        decode(v.copied().unwrap_or(0))
    }

    #[cold]
    fn build_run(&mut self, s: &[u8], pos: usize) {
        let mut start = pos;
        while start > 0 && is_vy_run_byte(at(s, start - 1)) {
            self.count(1);
            start -= 1;
        }
        let mut end = pos + 1;
        while end < s.len() && is_vy_run_byte(at(s, end)) {
            self.count(1);
            end += 1;
        }
        self.local_bytes = self.local_bytes.saturating_add(end - start);
        self.build_index::<false>(s, start, end);
    }

    #[cold]
    fn build_index<const MIXED: bool>(&mut self, s: &[u8], start: usize, end: usize) {
        #[cfg(any(test, feature = "audit-work"))]
        {
            self.builds += 1;
        }
        self.mixed = MIXED;
        self.start = start;
        self.end = end;
        // For very large native inputs use wider blocks; within a block
        // only a 256-position chunk is materialized. The Wasm cap fits
        // entirely in the fixed 256-position block layout.
        let want = NonZeroUsize::new((end - start).div_ceil(CHECKPOINTS));
        self.stride = BLOCK_NZ.max(want.unwrap_or(BLOCK_NZ));
        self.chunk_start = 0;
        self.chunk_end = 0;
        let blocks = (end - start).div_ceil(self.stride.get());
        let mut state = 0;
        for block in (0..blocks).rev() {
            if let Some(slot) = self.states.get_mut(block) {
                *slot = state;
            }
            let left = start + block * self.stride.get();
            let right = end.min(left + self.stride.get());
            for q in (left..right).rev() {
                self.count(1);
                state = step::<MIXED>(s, q, state).0;
            }
        }
    }

    fn fill_chunk<const MIXED: bool>(&mut self, s: &[u8], pos: usize) {
        let block = (pos - self.start) / self.stride;
        let left = self.start + block * self.stride.get();
        let right = self.end.min(left + self.stride.get());
        let chunk_start = left + ((pos - left) / BLOCK) * BLOCK;
        let chunk_end = right.min(chunk_start + BLOCK);
        let mut state = self.states.get(block).copied().unwrap_or(0);
        for q in (chunk_end..right).rev() {
            self.count(1);
            state = step::<MIXED>(s, q, state).0;
        }
        for q in (chunk_start..chunk_end).rev() {
            self.count(1);
            let (next, value) = step::<MIXED>(s, q, state);
            state = next;
            if let Some(slot) = self.values.get_mut(q - chunk_start) {
                *slot = value;
            }
        }
        self.chunk_start = chunk_start;
        self.chunk_end = chunk_end;
    }
}

// Same right-to-left recurrence as eval_vy_run. State bits are
// (n1, n2, y1, next letter is i, next letter is u, the letter after the
// next one repeats it); value bits encode the six public DP outputs.
// A comma keeps the state and has no value, as in eval_vy_run.
#[inline(always)]
fn step<const MIXED: bool>(s: &[u8], q: usize, state: u8) -> (u8, u8) {
    let b0 = at(s, q);
    // At a run separator, discard all suffix state. A run's right
    // boundary is therefore indistinguishable from the isolated DP.
    if MIXED && !is_vy_run_byte(b0) {
        return (0, 0);
    }
    if b0 == b',' {
        return (state, 0);
    }
    let n1 = state & 1 != 0;
    let n2 = state & 2 != 0;
    let y1 = state & 4 != 0;
    let i1 = state & 8 != 0;
    let u1 = state & 16 != 0;
    let rep1 = state & 32 != 0;
    let c0 = b0 | 32;
    let y = c0 == b'y' && (y1 || !n1);
    let v = c0 != b'y' && !n1;
    let next_letter = if i1 {
        b'i'
    } else if u1 {
        b'u'
    } else {
        0
    };
    let fd = next_letter != 0 && is_fd_pair(b0, next_letter) && !rep1 && !n2;
    let d = fd;
    let nuc = if v {
        1u8
    } else if d {
        2
    } else if y && !n1 {
        1
    } else {
        0
    };
    let g = (c0 == b'i' || c0 == b'u') && n1;
    let rep = (c0 == b'i' && i1) || (c0 == b'u' && u1);
    let next = u8::from(nuc != 0)
        | (u8::from(n1) << 1)
        | (u8::from(y) << 2)
        | (u8::from(c0 == b'i') << 3)
        | (u8::from(c0 == b'u') << 4)
        | (u8::from(rep) << 5);
    let value = u8::from(v)
        | (u8::from(y) << 1)
        | (u8::from(fd) << 2)
        | (u8::from(d) << 3)
        | (nuc << 4)
        | (u8::from(g) << 6);
    (next, value)
}
#[inline(always)]
fn decode(value: u8) -> Result {
    (
        value & 1 != 0,
        value & 2 != 0,
        value & 4 != 0,
        value & 8 != 0,
        i32::from((value >> 4) & 3),
        value & 64 != 0,
    )
}
