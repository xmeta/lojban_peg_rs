//! AOT コンパイル済みロジバン PEG パーサー（固定容量トランザクション AST 記録付き）。
//!
//! 475 規則の文法は `grammar/lojban.peg` に収録されています。外部クレートゼロ依存・
//! `no_std` WebAssembly 対応で、標準32 KiB（省メモリ実験では24 KiB）の
//! 固定メモ化キャッシュと 128 KiB AST バッファを使用します。

#![cfg_attr(target_arch = "wasm32", no_std)]

mod ast_names;
mod grammar;
mod phonology;
mod tables;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
mod vy_cache;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use crate::ast_names::{ast_rule_id, ast_rule_name, AST_RULE_COUNT, AST_RULE_NAMES};
use crate::tables::{CHAR_FLAGS, F_H, F_SPACE, F_VOWEL};

#[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "compact-memo-packed", repr(C, packed(4)))]
#[cfg_attr(not(feature = "compact-memo-packed"), repr(C, align(16)))]
struct Slot {
    // 上位 32 ビットに pos、下位 32 ビットに (gen << 10) | rule_id を格納し、1 回の u64 比較で判定する
    key: u64,
    val: i32,
    #[cfg(not(feature = "compact-memo-packed"))]
    _pad: u32,
}

#[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
impl Slot {
    const ZERO: Self = Self {
        key: 0,
        val: -1,
        #[cfg(not(feature = "compact-memo-packed"))]
        _pad: 0,
    };
}

#[cfg(feature = "compact-memo-tag")]
#[derive(Clone, Copy)]
#[repr(C)]
struct TagSlot {
    tag: u32,
    val: i32,
}

#[cfg(feature = "compact-memo-tag")]
impl TagSlot {
    const ZERO: Self = Self { tag: 0, val: -1 };
}

/// 解析の開始規則。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StartRule {
    LojbanText = 0,
    Lujvo = 1,
    Fuhivla = 2,
    Gismu = 3,
    Brivla = 4,
    Cmevla = 5,
    Cmavo = 6,
}

impl StartRule {
    /// 規則名文字列から開始規則を解決する。
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "lojban_text" => Some(Self::LojbanText),
            "lujvo" => Some(Self::Lujvo),
            "fuhivla" => Some(Self::Fuhivla),
            "gismu" => Some(Self::Gismu),
            "BRIVLA" | "brivla" => Some(Self::Brivla),
            "CMEVLA" | "cmevla" => Some(Self::Cmevla),
            "CMAVO" | "cmavo" => Some(Self::Cmavo),
            _ => None,
        }
    }

    /// 数値 ID（Wasm ABI 用）から開始規則を解決する。
    pub fn from_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::LojbanText),
            1 => Some(Self::Lujvo),
            2 => Some(Self::Fuhivla),
            3 => Some(Self::Gismu),
            4 => Some(Self::Brivla),
            5 => Some(Self::Cmevla),
            6 => Some(Self::Cmavo),
            _ => None,
        }
    }
}

/// AST イベントバッファの固定容量（`u32` 要素数 = 128 KiB）。
pub const AST_CAP: usize = 32_768;
/// 再帰循環ガード規則の既定最大ネスト数。
pub const DEFAULT_RECURSION_LIMIT: usize = 128;

/// `ast_slice()` の `u32` ペア 1 組を復号した AST イベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AstEvent {
    /// 規則 ID（`ast_rule_name` で規則名に変換できる）。
    pub rule_id: u32,
    /// `true` なら規則の終了、`false` なら開始。
    pub is_exit: bool,
    /// 開始イベントでは開始バイト位置、終了イベントでは終了バイト位置。
    pub pos: u32,
}

impl AstEvent {
    /// `(rule_id << 1 | exit_bit, byte_position)` のペアを復号する。
    #[inline]
    pub const fn decode(tag: u32, pos: u32) -> Self {
        Self {
            rule_id: tag >> 1,
            is_exit: tag & 1 != 0,
            pos,
        }
    }

    /// 規則名を返す（未知の ID では `None`）。
    #[inline]
    pub const fn rule_name(&self) -> Option<&'static str> {
        ast_rule_name(self.rule_id)
    }
}

/// 文法拒否ではなくリソース上限による解析中断の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseLimit {
    InputTooLong,
    RecursionLimit,
}

/// 固定容量メモ化キャッシュと AST バッファを備えたロジバン PEG パーサー。
#[repr(C)]
pub struct LojbanParser {
    // 頻繁にアクセスするスカラーフィールドを先頭キャッシュライン付近へ集中配置する
    pub(crate) gen_base: u32,
    pub(crate) gen: u32,
    #[cfg(feature = "compact-memo-tag")]
    memo_tag_shift: u32,
    #[cfg(feature = "compact-memo-tag")]
    memo_epoch_tag: u32,
    #[cfg(feature = "compact-memo-tag-precomputed")]
    memo_tag_context: u32,
    #[cfg(feature = "compact-memo-tag-precomputed")]
    memo_tag_limit: u32,
    pub(crate) last_sa: i32,
    pub(crate) last_si: i32,
    pub(crate) last_su: i32,
    pub(crate) last_bahe: i32,
    pub(crate) last_pre: i32,
    pub(crate) last_zei: i32,
    pub(crate) last_bu: i32,
    pub(crate) last_guard: i32,
    pub(crate) last_zohu: i32,
    pub(crate) tok_gen: u32,
    pub(crate) tok_pos: i32,
    pub(crate) tok_end: i32,
    pub(crate) tok_selmao: u8,
    pub(crate) max_pos: i32,
    pub(crate) ast_mode: bool,
    pub(crate) ast_truncated: bool,
    pub(crate) limit_error: Option<ParseLimit>,
    pub(crate) ast_len: usize,
    pub(crate) recursion_depth: usize,
    pub(crate) recursion_limit: usize,
    #[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
    cache: [Slot; LojbanParser::CACHE_SLOTS],
    #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
    cache_keys: [u64; 2048],
    #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
    cache_values: [i32; 2048],
    #[cfg(feature = "compact-memo-tag")]
    memo_tags: [TagSlot; 2048],
    pub(crate) vy_cache: vy_cache::VyRunCache,
    pub(crate) ast_buf: [u32; AST_CAP],
}

impl LojbanParser {
    pub const CACHE_SLOTS: usize = if cfg!(all(
        feature = "compact-memo-half",
        not(any(feature = "compact-memo", feature = "compact-memo-tag"))
    )) {
        1024
    } else {
        2048
    };
    const CACHE_MASK: usize = Self::CACHE_SLOTS - 1;
    const GEN_MAX: u32 = 0x003F_FFFF;

    pub const fn new() -> Self {
        Self {
            gen_base: 0,
            gen: 0,
            last_sa: -1,
            last_si: -1,
            last_su: -1,
            last_bahe: -1,
            last_pre: -1,
            last_zei: -1,
            last_bu: -1,
            last_guard: -1,
            last_zohu: -1,
            tok_gen: 0,
            tok_pos: -1,
            tok_end: -1,
            tok_selmao: 0,
            max_pos: 0,
            ast_mode: false,
            ast_truncated: false,
            limit_error: None,
            ast_len: 0,
            recursion_depth: 0,
            recursion_limit: DEFAULT_RECURSION_LIMIT,
            #[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
            cache: [Slot::ZERO; Self::CACHE_SLOTS],
            #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
            cache_keys: [0; 2048],
            #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
            cache_values: [-1; 2048],
            #[cfg(feature = "compact-memo-tag")]
            memo_tags: [TagSlot::ZERO; 2048],
            // The internal-rule test entry points do not configure input length.
            // Initially represent all u32 positions (including negative i32).
            #[cfg(feature = "compact-memo-tag")]
            memo_tag_shift: 31,
            #[cfg(feature = "compact-memo-tag")]
            memo_epoch_tag: 0,
            #[cfg(feature = "compact-memo-tag-precomputed")]
            memo_tag_context: 0,
            #[cfg(feature = "compact-memo-tag-precomputed")]
            memo_tag_limit: 1u32 << 31,
            vy_cache: vy_cache::VyRunCache::new(),
            ast_buf: [0u32; AST_CAP],
        }
    }

    #[inline(always)]
    pub(crate) const fn memo_idx(pos: i32, rule_id: u32) -> usize {
        (((pos as u32).wrapping_mul(2654435761) ^ (rule_id.wrapping_mul(40503))) as usize)
            & Self::CACHE_MASK
    }

    #[inline(always)]
    pub(crate) fn memo_key(&self, pos: i32, rule_id: u32) -> u64 {
        #[cfg(not(feature = "compact-memo-tag-precomputed"))]
        {
            ((pos as u32 as u64) << 32) | ((self.gen_base | rule_id) as u64)
        }
        #[cfg(feature = "compact-memo-tag-precomputed")]
        {
            let low = ((pos as u32 >> 11) << 10) | rule_id;
            if low >= self.memo_tag_limit || self.memo_epoch_tag == 0 {
                return 0;
            }
            // Carry the full logical generation and class in the temporary
            // key. Recursive calls can invalidate the generation before set.
            ((self.memo_tag_context as u64) << 32) | ((self.memo_epoch_tag | low) as u64)
        }
    }

    // For a fixed rule the bucket determines pos mod 2048: multiplication
    // by an odd number is bijective modulo 2^11. The tag stores the rest
    // of the position and the full 10-bit rule. No probabilistic hash match.
    #[cfg(all(
        feature = "compact-memo-tag",
        not(feature = "compact-memo-tag-precomputed")
    ))]
    #[inline(always)]
    fn compact_tag(&self, key: u64) -> u32 {
        let low = ((key >> 43) as u32) << 10 | (key as u32 & 1023);
        if self.memo_epoch_tag == 0
            || low >= (1u32 << self.memo_tag_shift)
            || (key as u32 & !1023) != self.gen_base
        {
            return 0;
        }
        self.memo_epoch_tag | low
    }

    #[cfg(feature = "compact-memo-tag-precomputed")]
    #[inline(always)]
    fn compact_tag(&self, key: u64) -> u32 {
        if (key >> 32) as u32 == self.memo_tag_context {
            key as u32
        } else {
            0
        }
    }

    #[cfg(feature = "compact-memo-tag")]
    fn configure_tag(&mut self, input_len: usize) {
        let high = (input_len.min(i32::MAX as usize) as u32) >> 11;
        let shift = 10 + (u32::BITS - high.leading_zeros());
        if shift != self.memo_tag_shift {
            // The interpretation of every existing tag changes.
            self.memo_tags.fill(TagSlot::ZERO);
            self.memo_tag_shift = shift;
            self.memo_epoch_tag = 0;
            #[cfg(feature = "compact-memo-tag-precomputed")]
            {
                self.memo_tag_limit = 1u32 << shift;
                self.memo_tag_context = 0;
            }
        }
    }

    #[inline(always)]
    pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {
        #[cfg(feature = "compact-memo-tag")]
        {
            self.memo_get_pure(idx, key)
                .filter(|&val| !self.ast_mode || val < 0)
        }
        #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
        {
            self.memo_get_pure(idx, key)
                .filter(|&val| !self.ast_mode || val < 0)
        }
        #[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
        {
            // SAFETY: idx は CACHE_MASK (2047) でマスク済み
            // Copy by value: never create a reference to the potentially unaligned key field.
            let slot = unsafe { *self.cache.get_unchecked(idx) };
            if slot.key == key && (!self.ast_mode || slot.val < 0) {
                Some(slot.val)
            } else {
                None
            }
        }
    }

    #[inline(always)]
    pub(crate) fn memo_get_pure(&self, idx: usize, key: u64) -> Option<i32> {
        #[cfg(feature = "compact-memo-tag")]
        {
            let tag = self.compact_tag(key);
            // SAFETY: idx comes from memo_idx, which masks to 2047.
            let slot = unsafe { *self.memo_tags.get_unchecked(idx) };
            if tag != 0 && slot.tag == tag {
                Some(slot.val)
            } else {
                None
            }
        }
        // AST 副作用を持たない規則は AST モードでも成功・失敗ともに再利用できる
        #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
        {
            // SAFETY: idx is produced by memo_idx, bounded by CACHE_MASK.
            // A miss never loads the value array; keys retain their full width.
            if unsafe { *self.cache_keys.get_unchecked(idx) } == key {
                Some(unsafe { *self.cache_values.get_unchecked(idx) })
            } else {
                None
            }
        }
        #[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
        {
            // Copy by value: never create a reference to the potentially unaligned key field.
            let slot = unsafe { *self.cache.get_unchecked(idx) };
            if slot.key == key {
                Some(slot.val)
            } else {
                None
            }
        }
    }

    #[inline(always)]
    pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {
        #[cfg(feature = "compact-memo-tag")]
        {
            let tag = self.compact_tag(key);
            if tag != 0 {
                // SAFETY: idx comes from memo_idx, which masks to 2047.
                unsafe { *self.memo_tags.get_unchecked_mut(idx) = TagSlot { tag, val } };
            }
        }
        // SAFETY: idx is produced by memo_idx, bounded by CACHE_MASK.
        #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
        unsafe {
            *self.cache_values.get_unchecked_mut(idx) = val;
            *self.cache_keys.get_unchecked_mut(idx) = key;
        }
        #[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
        unsafe {
            *self.cache.get_unchecked_mut(idx) = Slot {
                key,
                val,
                #[cfg(not(feature = "compact-memo-packed"))]
                _pad: 0,
            };
        }
    }

    /// 固定メモ化キャッシュのバイト容量を返す（標準32 KiB、省メモリ実験24/16/12 KiB）。
    pub const fn memo_bytes(&self) -> usize {
        #[cfg(feature = "compact-memo-tag")]
        {
            2048 * core::mem::size_of::<TagSlot>()
        }
        #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
        {
            core::mem::size_of::<[u64; 2048]>() + core::mem::size_of::<[i32; 2048]>()
        }
        #[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
        {
            Self::CACHE_SLOTS * core::mem::size_of::<Slot>()
        }
    }

    /// リソース上限による中断があった場合にその種別を返す（文法拒否とは区別する）。
    pub const fn limit_error(&self) -> Option<ParseLimit> {
        self.limit_error
    }

    /// 再帰循環ガード上限を設定する（0 は 1 として扱う）。十分なスタックを確保した上で変更すること。
    pub fn set_recursion_limit(&mut self, limit: usize) {
        self.recursion_limit = limit.max(1);
    }

    #[inline]
    pub(crate) fn enter_recursive_rule(&mut self) -> bool {
        if self.limit_error.is_some() {
            return false;
        }
        if self.recursion_depth >= self.recursion_limit {
            self.limit_error = Some(ParseLimit::RecursionLimit);
            return false;
        }
        self.recursion_depth += 1;
        true
    }

    /// 投機的先読みを含む最遠成功バイト位置（厳密な構文エラー位置とは限らない）。
    #[inline]
    pub const fn max_pos(&self) -> i32 {
        self.max_pos
    }

    /// 直前の成功した AST 解析イベント列を返す。失敗時・容量超過時は空スライス。
    #[inline]
    pub fn ast_slice(&self) -> &[u32] {
        &self.ast_buf[..self.ast_len]
    }

    /// 直前の成功した AST 解析イベント列を [`AstEvent`] として列挙する。
    pub fn ast_events(&self) -> impl Iterator<Item = AstEvent> + '_ {
        self.ast_slice()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[tag, pos]| AstEvent::decode(tag, pos))
    }

    /// 成功した解析が固定 AST 容量を超過した場合に `true` を返す（超過時 `ast_slice()` は空）。
    pub const fn ast_truncated(&self) -> bool {
        self.ast_truncated
    }

    #[inline(always)]
    pub(crate) fn ast_checkpoint(&self) -> (usize, bool) {
        (self.ast_len, self.ast_truncated)
    }

    #[inline(always)]
    pub(crate) fn ast_restore(&mut self, mark: (usize, bool)) {
        self.ast_len = mark.0;
        self.ast_truncated = mark.1;
    }

    #[inline(always)]
    pub(crate) fn ast_push_enter(&mut self, rule_id: u32, pos: i32) {
        if self.ast_truncated {
            return;
        }
        if self.ast_len + 2 <= AST_CAP {
            self.ast_buf[self.ast_len] = rule_id << 1;
            self.ast_buf[self.ast_len + 1] = pos as u32;
            self.ast_len += 2;
        } else {
            self.ast_truncated = true;
        }
    }

    #[inline(always)]
    pub(crate) fn ast_push_exit(&mut self, rule_id: u32, end_pos: i32) {
        if self.ast_truncated {
            return;
        }
        if self.ast_len + 2 <= AST_CAP {
            self.ast_buf[self.ast_len] = (rule_id << 1) | 1;
            self.ast_buf[self.ast_len + 1] = end_pos as u32;
            self.ast_len += 2;
        } else {
            self.ast_truncated = true;
        }
    }

    #[inline(always)]
    pub(crate) fn ast_push_leaf(&mut self, rule_id: u32, pos: i32, end_pos: i32) {
        if self.ast_truncated {
            return;
        }
        if self.ast_len + 4 <= AST_CAP {
            self.ast_buf[self.ast_len] = rule_id << 1;
            self.ast_buf[self.ast_len + 1] = pos as u32;
            self.ast_buf[self.ast_len + 2] = (rule_id << 1) | 1;
            self.ast_buf[self.ast_len + 3] = end_pos as u32;
            self.ast_len += 4;
        } else {
            self.ast_truncated = true;
        }
    }

    #[inline]
    pub(crate) fn zoi_delimiters_equal(a: &[u8], b: &[u8]) -> bool {
        fn normalize(b: u8) -> u8 {
            match b.to_ascii_lowercase() {
                b'h' => b'\'',
                c => c,
            }
        }
        a.iter().copied().filter(|&b| b != b',').map(normalize).eq(b
            .iter()
            .copied()
            .filter(|&b| b != b',')
            .map(normalize))
    }

    fn begin_generation(&mut self) {
        self.gen = self.gen.wrapping_add(1);
        if self.gen > Self::GEN_MAX || self.gen == 0 {
            #[cfg(not(any(feature = "compact-memo", feature = "compact-memo-tag")))]
            for slot in self.cache.iter_mut() {
                slot.key = 0;
            }
            #[cfg(all(feature = "compact-memo", not(feature = "compact-memo-tag")))]
            self.cache_keys.fill(0);
            self.tok_gen = 0;
            self.tok_pos = -1;
            self.tok_end = -1;
            self.tok_selmao = 0;
            self.gen = 1;
        }
        self.gen_base = self.gen << 10;
        #[cfg(feature = "compact-memo-tag")]
        {
            // The epoch occupies all remaining high bits. At the zero
            // epoch, clear and skip caching for that generation. A full
            // generation rollover also clears, including forced wrap tests.
            self.memo_epoch_tag = self.gen << self.memo_tag_shift;
            #[cfg(feature = "compact-memo-tag-precomputed")]
            {
                self.memo_tag_context = self.gen_base | self.memo_tag_shift;
            }
            if self.memo_epoch_tag == 0 || self.gen == 1 {
                self.memo_tags.fill(TagSlot::ZERO);
            }
        }
    }

    // post_word <- pause / !nucleus lojban_word. A vowel immediately
    // before whitespace or EOF is a nucleus and cannot start a pause.
    // Longer vowel runs (e.g. the 'iy' in 'saiy') need the full probe.
    fn isolated_vowel(suffix: &[u8]) -> bool {
        match suffix {
            [vowel] => CHAR_FLAGS[*vowel as usize] & F_VOWEL != 0,
            [vowel, next, ..] => {
                CHAR_FLAGS[*vowel as usize] & F_VOWEL != 0
                    && CHAR_FLAGS[*next as usize] & F_SPACE != 0
            }
            [] => false,
        }
    }

    fn matches_h_vowel(suffix: &[u8], vowel: u8) -> bool {
        match suffix {
            [b',', h, v, ..] | [h, v, ..] => {
                CHAR_FLAGS[*h as usize] & F_H != 0 && (*v | 32) == vowel
            }
            _ => false,
        }
    }

    fn keep_gate_probe(&mut self, end: i32) -> bool {
        if self.limit_error.take().is_some() {
            self.begin_generation();
            return true;
        }
        end >= 0
    }

    /// 消去語 (`SA`/`SI`/`SU`) および前置・後置・接続ゲート語 (`BAhE`/`ZEI`/`BU`/`ZOhU`) の
    /// 最終出現位置を単一の逆方向スキャンで厳密プローブする。
    /// プローブがリソース上限に達した場合は保守的に候補を保持し、本解析のメモ化世代とは分離する。
    #[inline(never)]
    fn scan_erasures(&mut self, s: &[u8]) {
        self.ast_mode = false;
        for i in (0..s.len().saturating_sub(1)).rev() {
            let first = s[i] | 32;
            if !matches!(first, b's' | b'b' | b'z') {
                continue;
            }
            let suffix = &s[i + 2..];
            let pos = i as i32;
            match (first, s[i + 1] | 32) {
                (b's', b'a') if self.last_sa < 0 && !Self::isolated_vowel(suffix) => {
                    let end = self.r_SA(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_sa = pos;
                    }
                }
                (b's', b'i') if self.last_si < 0 && !Self::isolated_vowel(suffix) => {
                    let end = self.r_SI(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_si = pos;
                    }
                }
                (b's', b'u') if self.last_su < 0 && !Self::isolated_vowel(suffix) => {
                    let end = self.r_SU(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_su = pos;
                    }
                }
                (b'b', b'u') if self.last_bu < 0 && !Self::isolated_vowel(suffix) => {
                    let end = self.r_BU(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_bu = pos;
                    }
                }
                (b'b' | b'z', b'a')
                    if self.last_bahe < 0 && Self::matches_h_vowel(suffix, b'e') =>
                {
                    let end = self.r_BAhE(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_bahe = pos;
                    }
                }
                (b'z', b'e')
                    if self.last_zei < 0 && suffix.first().is_some_and(|b| b | 32 == b'i') =>
                {
                    let end = self.r_ZEI(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_zei = pos;
                    }
                }
                (b'z', b'o') if self.last_zohu < 0 && Self::matches_h_vowel(suffix, b'u') => {
                    let end = self.r_ZOhU(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_zohu = pos;
                    }
                }
                _ => continue,
            }
            if self.last_sa >= 0
                && self.last_si >= 0
                && self.last_su >= 0
                && self.last_bahe >= 0
                && self.last_zei >= 0
                && self.last_bu >= 0
                && self.last_zohu >= 0
            {
                break;
            }
        }
        let lp = self.last_sa.max(self.last_si).max(self.last_bahe);
        self.last_pre = lp;
        self.last_guard = lp.max(self.last_bu).max(self.last_zei);
        self.begin_generation();
        self.max_pos = 0;
    }

    fn parse_internal(&mut self, s: &[u8], rule: StartRule, record_ast: bool) -> i32 {
        #[cfg(feature = "compact-memo-tag")]
        self.configure_tag(s.len());
        self.begin_generation();
        self.vy_cache.clear();
        self.max_pos = 0;
        self.ast_mode = false;
        self.ast_len = 0;
        self.ast_truncated = false;
        self.last_sa = -1;
        self.last_si = -1;
        self.last_su = -1;
        self.last_bahe = -1;
        self.last_pre = -1;
        self.last_zei = -1;
        self.last_bu = -1;
        self.last_guard = -1;
        self.last_zohu = -1;
        self.recursion_depth = 0;
        self.limit_error = None;
        if s.len() > i32::MAX as usize {
            self.limit_error = Some(ParseLimit::InputTooLong);
            return -1;
        }
        if matches!(rule, StartRule::LojbanText) {
            self.scan_erasures(s);
        }
        self.ast_mode = record_ast;
        let res = match rule {
            StartRule::LojbanText => self.r_lojban_text(s, 0),
            StartRule::Lujvo => self.r_lujvo(s, 0),
            StartRule::Fuhivla => self.r_fuhivla(s, 0),
            StartRule::Gismu => self.r_gismu(s, 0),
            StartRule::Brivla => self.r_BRIVLA(s, 0),
            StartRule::Cmevla => self.r_CMEVLA(s, 0),
            StartRule::Cmavo => self.r_CMAVO(s, 0),
        };
        self.ast_mode = false;
        if res < 0 || self.limit_error.is_some() {
            self.ast_len = 0;
            self.ast_truncated = false;
            return -1;
        }
        if self.ast_truncated {
            self.ast_len = 0;
        }
        res
    }

    /// バイト列を指定の開始規則で解析する（AST 記録なし）。失敗時は -1。
    #[inline]
    pub fn parse_bytes(&mut self, s: &[u8], rule: StartRule) -> i32 {
        self.parse_internal(s, rule, false)
    }

    /// バイト列を指定の開始規則で解析し、AST イベント列を記録する。失敗時は -1。
    #[inline]
    pub fn parse_bytes_ast(&mut self, s: &[u8], rule: StartRule) -> i32 {
        self.parse_internal(s, rule, true)
    }

    /// UTF-8 文字列を指定の開始規則で解析する（AST 記録なし）。失敗時は -1。
    #[inline]
    pub fn parse(&mut self, input: &str, rule: StartRule) -> i32 {
        self.parse_internal(input.as_bytes(), rule, false)
    }

    /// 文字列全体が `lojban_text` として受理されるか判定する。
    #[inline]
    pub fn accepts(&mut self, input: &str) -> bool {
        let end = self.parse_internal(input.as_bytes(), StartRule::LojbanText, false);
        end >= 0 && end as usize == input.len()
    }
}

impl Default for LojbanParser {
    fn default() -> Self {
        Self::new()
    }
}
