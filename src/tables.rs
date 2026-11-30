//! 音韻論・字句判定・selma'o 分類用の静的参照テーブルと純粋ヘルパ関数群。

// 0x01: 有声子音 (voiced), 0x02: 無声子音 (unvoiced), 0x10: y/Y
pub(crate) const F_SYLLABIC: u8 = 0x04;
pub(crate) const F_CONS: u8 = 0x07;
pub(crate) const F_VOWEL: u8 = 0x08;
pub(crate) const F_VY: u8 = 0x18;
pub(crate) const F_H: u8 = 0x20;
pub(crate) const F_SPACE: u8 = 0x40;
pub(crate) const F_STRESSED: u8 = 0x80;

#[rustfmt::skip]
pub(crate) const CHAR_FLAGS: [u8; 256] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x40, 0x00, 0x00, 0x40, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x40, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
    0x00, 0x88, 0x01, 0x02, 0x01, 0x88, 0x02, 0x01, 0x20, 0x88, 0x01, 0x02, 0x04, 0x04, 0x04, 0x88,
    0x02, 0x00, 0x04, 0x02, 0x02, 0x88, 0x01, 0x00, 0x02, 0x10, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x08, 0x01, 0x02, 0x01, 0x08, 0x02, 0x01, 0x20, 0x08, 0x01, 0x02, 0x04, 0x04, 0x04, 0x08,
    0x02, 0x00, 0x04, 0x02, 0x02, 0x08, 0x01, 0x00, 0x02, 0x10, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

#[rustfmt::skip]
pub(crate) const FORBIDDEN_PAIR_MASK: [u32; 32] = [
    0x00000000, 0x00000000, 0x0119084C, 0x0548049C, 0x01190858, 0x00000000, 0x044004D4, 0x011908C8,
    0x00000000, 0x00000000, 0x05190C48, 0x05400C94, 0x00001000, 0x04002000, 0x00004000, 0x00000000,
    0x04410494, 0x00000000, 0x00040000, 0x0448049C, 0x04500494, 0x00000000, 0x01590848, 0x00000000,
    0x05400C9C, 0x00000000, 0x05190C48, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

#[rustfmt::skip]
pub(crate) const INITIAL_PAIR_MASK: [u32; 32] = [
    0x00000000, 0x00000000, 0x00041000, 0x00157840, 0x04040400, 0x00000000, 0x00041000, 0x00041000,
    0x00000000, 0x00000000, 0x00402094, 0x00041000, 0x00000000, 0x00041000, 0x00000000, 0x00000000,
    0x00041000, 0x00000000, 0x00000000, 0x00157840, 0x000C0008, 0x00000000, 0x00041000, 0x00000000,
    0x00041000, 0x00000000, 0x00402094, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

/// 全 121 selma'o（597語）の最小フラット Trie ノード（16バイト境界）。
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TrieNode {
    pub(crate) next: [u16; 7],
    pub(crate) selmao: u8,
    pub(crate) has_child: u8,
}

include!("selmao_generated.rs");

/// 128-bit FIRST-SET ビットマスクに `sid` が含まれるか判定する。
#[inline(always)]
pub(crate) const fn mask128_has(lo: u64, hi: u64, sid: u8) -> bool {
    if sid < 64 {
        ((lo >> sid) & 1) != 0
    } else {
        ((hi >> (sid - 64)) & 1) != 0
    }
}

/// 下降二重母音 (`ai`, `au`, `ei`, `oi`) 判定。
#[inline(always)]
pub(crate) const fn is_fd_pair(c0: u8, c1: u8) -> bool {
    let a = c0 | 32;
    let b = c1 | 32;
    (b == b'i' && (a == b'a' || a == b'e' || a == b'o')) || (a == b'a' && b == b'u')
}

/// 全二重母音判定。
#[inline(always)]
pub(crate) const fn is_d_pair(c0: u8, c1: u8) -> bool {
    let a = c0 | 32;
    let b = c1 | 32;
    let b_is_v = (CHAR_FLAGS[b as usize] & F_VOWEL) != 0;
    ((a == b'i' || a == b'u') && b_is_v)
        || (b == b'i' && (a == b'a' || a == b'e' || a == b'o'))
        || (a == b'a' && b == b'u')
}

/// 歯擦音 (`c`, `s`, `j`, `z`) 判定。
#[inline(always)]
pub(crate) const fn is_sibilant_byte(b: u8) -> bool {
    let c = b | 32;
    c == b'c' || c == b's' || c == b'j' || c == b'z'
}

/// 母音・y 連続列に対する非再帰・O(1) 空間の厳密 DP（長さ 3 以上のレアケース用）。
/// 戻り値: `(vowel_ok, y_ok, fd_ok, d_ok, nuc_len, glide_ok)`
#[inline(never)]
pub(crate) fn eval_vy_run(s: &[u8], pos: usize, audit: &mut crate::vy_cache::VyRunCache) -> (bool, bool, bool, bool, i32, bool) {
    let len = s.len();
    let mut end = pos;
    while end < len && (CHAR_FLAGS[s[end] as usize] & F_VY) != 0 {
        audit.count(1);
        end += 1;
    }
    let mut n1 = false;
    let mut n2 = false;
    let mut g1 = false;
    let mut g2 = false;
    let mut y1 = false;
    let mut cur_v = false;
    let mut cur_y = false;
    let mut cur_fd = false;
    let mut cur_d = false;
    let mut cur_nuc_len = 0i32;
    let mut cur_g = false;
    let mut q = end;
    while q > pos {
        audit.count(1);
        q -= 1;
        let b0 = s[q];
        let c0 = b0 | 32;
        let has_next = q + 1 < end;
        let b1 = if has_next { s[q + 1] } else { 0 };
        cur_y = c0 == b'y' && (y1 || !n1);
        cur_v = c0 != b'y' && !n1;
        cur_fd = has_next && is_fd_pair(b0, b1) && !n2 && !g2;
        cur_d = cur_fd || (has_next && is_d_pair(b0, b1) && !n2 && !g2);
        cur_nuc_len = if cur_v {
            1
        } else if cur_d {
            2
        } else if cur_y && !n1 {
            1
        } else {
            0
        };
        let cur_nuc = cur_nuc_len != 0;
        cur_g = (c0 == b'i' || c0 == b'u') && n1 && !g1;
        n2 = n1;
        n1 = cur_nuc;
        g2 = g1;
        g1 = cur_g;
        y1 = cur_y;
    }
    (cur_v, cur_y, cur_fd, cur_d, cur_nuc_len, cur_g)
}

/// `FUhE` / `CAI` / `UI` / `DAhO` / `FUhO` が位置 `pos` から開始しうるかの厳密な必要条件（偽陰性ゼロ）。
#[inline(always)]
pub(crate) fn could_start_indicator(s: &[u8], pos: i32) -> bool {
    let p = pos as usize;
    let len = s.len();
    if p >= len {
        return false;
    }
    let b0 = s[p];
    let f0 = CHAR_FLAGS[b0 as usize];
    if (f0 & F_VOWEL) != 0 {
        return true;
    }
    if (f0 & F_CONS) == 0 || p + 1 >= len {
        return false;
    }
    let b1 = s[p + 1];
    if (CHAR_FLAGS[b1 as usize] & F_VOWEL) == 0 {
        return false;
    }
    let c0 = b0 | 32;
    let c1 = b1 | 32;
    if c0 == b'x' && c1 == b'u' {
        return true;
    }
    if p + 2 >= len {
        return false;
    }
    let b2 = s[p + 2];
    if b2 == b',' || (CHAR_FLAGS[b2 as usize] & F_H) != 0 {
        return true;
    }
    let c2 = b2 | 32;
    if c2 == b'i' {
        return (c1 == b'e' && c0 == b'p')
            || (c1 == b'a' && (c0 == b'c' || c0 == b's' || c0 == b'd'));
    }
    if c2 == b'u' {
        return c1 == b'a' && (c0 == b'k' || c0 == b'p');
    }
    false
}

/// `BRIVLA` (`gismu` / `lujvo` / `fuhivla`) は必ず次の空白/EOF までに母音を 2 個以上含む。
#[inline(always)]
pub(crate) fn has_2_vowels_in_word(s: &[u8], pos: i32) -> bool {
    let mut p = pos as usize;
    let len = s.len();
    let mut v = 0u32;
    while p < len {
        let f = CHAR_FLAGS[s[p] as usize];
        if (f & F_SPACE) != 0 {
            break;
        }
        if (f & F_VOWEL) != 0 {
            v += 1;
            if v >= 2 {
                return true;
            }
        }
        p += 1;
    }
    false
}
