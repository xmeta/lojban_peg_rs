//! AOT コンパイル済みロジバン PEG パーサー（固定容量トランザクション AST 記録付き）。
//!
//! 479 規則の文法は `grammar/lojban.peg` に収録されています。外部クレートゼロ依存・
//! `no_std` WebAssembly 対応で、固定 32 KiB メモ化キャッシュと 128 KiB AST バッファを使用します。
//!
//! ```
//! use lojban_peg_rs::{LojbanParser, Outcome, StartRule};
//!
//! // パーサーは固定容量のキャッシュと AST バッファを持つ大きな値なので、ヒープに置く。
//! let mut parser = Box::new(LojbanParser::new());
//! assert!(parser.accepts("mi klama le zarci"));
//! assert!(!parser.accepts("lo gerku cu"));
//!
//! // 開始規則を選び、全体の受理・部分一致・拒否・資源の上限を型で区別する。
//! assert!(parser.parse_outcome("klama", StartRule::Gismu).is_accepted());
//! assert_eq!(parser.parse_outcome("mi", StartRule::Gismu), Outcome::Rejected);
//!
//! // 構文木は開始・終了イベントの列として読む。
//! let input = "mi klama";
//! assert_eq!(parser.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText), 8);
//! let first = parser.ast_events().next().unwrap();
//! assert_eq!(first.rule_name(), Some("text"));
//! ```
//!
//! 導入手順は `docs/QUICKSTART.md`（英語版 `docs/QUICKSTART.en.md`）、変更履歴は `CHANGELOG.md` を参照。

#![cfg_attr(target_arch = "wasm32", no_std)]
// INV-19：ネイティブ側に unsafe は一切ない（unsafe は wasm.rs のエクスポート用静的変数だけ）。
#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]
// INV-21：パニックしうる構文をライブラリ本体で禁止する（範囲外アクセスは `get` で失敗値に倒す）。
#![cfg_attr(
    not(test),
    deny(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented
    )
)]

mod ast_names;
mod costly;
mod diagnose;
#[macro_use]
mod grammar;
mod erasure;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod invariant_tests;
#[cfg(kani)]
mod kani_proofs;
mod landmarks;
mod outcome;
mod phonology;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod phonology_oracle_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod prop_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod rule_contract_tests;
mod tables;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
mod vy_cache;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use crate::ast_names::{ast_rule_id, ast_rule_name, AST_RULE_COUNT, AST_RULE_NAMES};
pub use crate::diagnose::{Cause, Diagnosis};
use crate::landmarks::{Marks, WordRun, RUNS};
pub use crate::outcome::{Ast, AstEvents, Outcome};
use crate::tables::{at, cf, skip_commas, F_CONS, F_H, F_SPACE, F_VOWEL};

/// 字句分類キャッシュの 1 スロット：(世代, 位置, selma'o, 終了位置)。
pub(crate) type TokSlot = (u32, i32, u8, i32);
const TOK_EMPTY: TokSlot = (0, -1, 0, -1);

#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct Slot {
    // 上位 32 ビットに pos、下位 32 ビットに (gen << 10) | rule_id を格納し、1 回の u64 比較で判定する
    key: u64,
    val: i32,
    /// `CostlyMemo` の枠だけで使う。
    cost: u32,
}

impl Slot {
    const ZERO: Self = Self {
        key: 0,
        val: -1,
        cost: 0,
    };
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

    /// 規則名（文法での綴り）を返す。`from_name` で元に戻せる。
    pub const fn name(self) -> &'static str {
        match self {
            Self::LojbanText => "lojban_text",
            Self::Lujvo => "lujvo",
            Self::Fuhivla => "fuhivla",
            Self::Gismu => "gismu",
            Self::Brivla => "BRIVLA",
            Self::Cmevla => "CMEVLA",
            Self::Cmavo => "CMAVO",
        }
    }
}

/// 文法のモード（[`LojbanParser::set_mode`]）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Mode {
    /// 本プロジェクトの文法（`grammar/lojban.peg`）。
    #[default]
    Peg = 0,
    /// ilmentufa の camxes に合わせる文法（`grammar/camxes.peg`）。開発中で、合わせた差は
    /// `docs/EXTERNAL_CORPUS.md` の「camxes モード」に記す。
    Camxes = 1,
}

impl Mode {
    /// 名前（`peg`・`camxes`）からモードを解決する。
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "peg" => Some(Self::Peg),
            "camxes" => Some(Self::Camxes),
            _ => None,
        }
    }

    /// 数値 ID（Wasm ABI 用）からモードを解決する。
    pub fn from_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::Peg),
            1 => Some(Self::Camxes),
            _ => None,
        }
    }

    /// 名前（`peg`・`camxes`）を返す。`from_name` で元に戻せる。
    pub const fn name(self) -> &'static str {
        match self {
            Self::Peg => "peg",
            Self::Camxes => "camxes",
        }
    }
}

/// selma'o 分類キャッシュの枠数（2 の冪）。1 は統合前 main と同じで、再帰上限の到達も旧動作と同一。
pub(crate) const TOK_SLOTS: usize = 1;
const _: () = assert!(TOK_SLOTS.is_power_of_two());

/// AST イベントバッファの固定容量（`u32` 要素数 = 128 KiB）。
pub const AST_CAP: usize = 32_768;

/// 「後で展開する印」を表す、AST ノードの番号に重ねるビット（テープの中だけで使う）。
const DEFERRED: u32 = 1 << 30;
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

/// 解析できる入力の最大バイト数。位置は `i32` で表し、字句規則は位置に小さな定数（最大 +5）を
/// 足してから範囲を確かめるため、`i32::MAX` から余裕を取って加算が溢れないようにする。
pub const MAX_INPUT_LEN: usize = i32::MAX as usize - 64;

/// 文法拒否ではなくリソース上限による解析中断の種別。
///
/// 種別は後の版で増えることがあるので、`match` には `_ =>` が要る。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseLimit {
    /// 入力が [`MAX_INPUT_LEN`] バイトを超える。
    InputTooLong,
    /// 再帰循環ガード規則のネストが [`LojbanParser::set_recursion_limit`] の上限に達した。
    RecursionLimit,
    /// 作業量が [`LojbanParser::set_work_budget`] の予算を超えた。
    WorkBudget,
}

impl ParseLimit {
    /// JSON 出力で使う名前（`docs/PUBLIC_CONTRACT.md`）。
    pub const fn name(self) -> &'static str {
        match self {
            Self::InputTooLong => "input_too_long",
            Self::RecursionLimit => "recursion_limit",
            Self::WorkBudget => "work_budget",
        }
    }
}

/// 固定容量メモ化キャッシュと AST バッファを備えたロジバン PEG パーサー。
#[repr(C)]
pub struct LojbanParser {
    // 頻繁にアクセスするスカラーフィールドを先頭キャッシュライン付近へ集中配置する
    pub(crate) gen_base: u32,
    pub(crate) gen: u32,
    pub(crate) last_sa: i32,
    pub(crate) last_si: i32,
    /// 文中の SI の数の上界（#123）。`last_si` と違い、語の途中の `si` はなるべく数えない。
    /// `si_extent` の早期打ち切りの正しさは、これが上界であることに依存する。
    pub(crate) si_count: usize,
    /// 直前の `si_extent` で閉じずに残った語の位置（昇順）。ここから `si_clause` は始まらない。
    pub(crate) si_unclosed: Marks,
    /// `sa_word`・`LOhU` の中の語の走査の、直前の結果（#122）。
    pub(crate) runs: [WordRun; RUNS],
    /// camxes モードの、SA と SU で消える語の走査の、直前の結果（#96）。
    pub(crate) erasure_runs: [WordRun; erasure::ERASURE_RUNS],
    /// 次の `si_clause` は、範囲が決まった `si_clause` の内側にある（`si_record`）。
    pub(crate) si_inner: bool,
    /// `lerfu_end` の走査中（#127）。
    pub(crate) lerfu_inner: bool,
    pub(crate) last_su: i32,
    pub(crate) last_bahe: i32,
    pub(crate) last_pre: i32,
    pub(crate) last_zei: i32,
    pub(crate) last_bu: i32,
    pub(crate) last_guard: i32,
    pub(crate) last_zohu: i32,
    /// selma'o 分類の小さな直接マップキャッシュ（位置の下位ビットで索引）。
    /// 同じ位置の再分類の多くは 2〜4 回後の分類呼び出しで起きる。
    pub(crate) tok: [TokSlot; TOK_SLOTS],
    pub(crate) max_pos: i32,
    pub(crate) ast_mode: bool,
    pub(crate) ast_truncated: bool,
    pub(crate) limit_error: Option<ParseLimit>,
    pub(crate) ast_len: usize,
    // テープに書ける語数。印の展開中は、展開済みの部分（テープの後ろ側）の手前まで
    ast_limit: usize,
    // 印を置いたか（置いていなければ展開は不要）と、いま展開している規則の (AST ノードの番号, 位置)
    ast_deferred: bool,
    expanding: Option<(u32, i32)>,
    pub(crate) recursion_depth: usize,
    pub(crate) recursion_limit: usize,
    /// 直前の解析で消費した作業単位（[`LojbanParser::work_used`]）。
    pub(crate) work_used: u64,
    /// 作業予算。`u64::MAX` は無制限（既定）。
    pub(crate) work_budget: u64,
    pub(crate) mode: Mode,
    /// テスト専用：ゲート・FIRST 集合の枝刈りを全位置で無効化し、素の PEG 経路と比較する。
    #[cfg(test)]
    pub(crate) no_pruning: bool,
    /// テスト専用のビット：1 でメモ表（手間のかかった結果の表を含む）、2 でトークン分類キャッシュ、4 で手間のかかった結果の表だけを参照しない（キャッシュが意味を変えない検査）。
    #[cfg(test)]
    pub(crate) no_memo: u8,
    cache: [Slot; 2048],
    costly: costly::CostlyMemo,
    pub(crate) vy_cache: vy_cache::VyRunCache,
    pub(crate) ast_buf: [u32; AST_CAP],
}

impl LojbanParser {
    pub const CACHE_SLOTS: usize = 2048;
    const CACHE_MASK: usize = 2047;
    const GEN_MAX: u32 = 0x003F_FFFF;

    pub const fn new() -> Self {
        Self {
            gen_base: 0,
            gen: 0,
            last_sa: -1,
            last_si: -1,
            si_count: 0,
            si_unclosed: Marks::EMPTY,
            runs: [WordRun::EMPTY; RUNS],
            erasure_runs: [WordRun::EMPTY; erasure::ERASURE_RUNS],
            si_inner: false,
            lerfu_inner: false,
            last_su: -1,
            last_bahe: -1,
            last_pre: -1,
            last_zei: -1,
            last_bu: -1,
            last_guard: -1,
            last_zohu: -1,
            tok: [TOK_EMPTY; TOK_SLOTS],
            max_pos: 0,
            ast_mode: false,
            ast_truncated: false,
            limit_error: None,
            ast_len: 0,
            ast_limit: AST_CAP,
            ast_deferred: false,
            expanding: None,
            recursion_depth: 0,
            recursion_limit: DEFAULT_RECURSION_LIMIT,
            work_used: 0,
            work_budget: u64::MAX,
            mode: Mode::Peg,
            #[cfg(test)]
            no_pruning: false,
            #[cfg(test)]
            no_memo: 0,
            cache: [Slot::ZERO; 2048],
            costly: costly::CostlyMemo::EMPTY,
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
        Self::compose_key(pos, self.gen_base, rule_id)
    }

    /// メモキー `pos << 32 | gen << 10 | rule_id`。`gen_base` は `gen << 10`。
    #[inline(always)]
    pub(crate) const fn compose_key(pos: i32, gen_base: u32, rule_id: u32) -> u64 {
        ((pos as u32 as u64) << 32) | ((gen_base | rule_id) as u64)
    }

    #[inline(always)]
    pub(crate) fn memo_get(&self, idx: usize, key: u64) -> Option<i32> {
        #[cfg(test)]
        if self.no_memo & 1 != 0 {
            return None;
        }
        // 添字はここでマスクするので常に範囲内（None 枝は到達不能で、最適化で消える）。
        match self.cache.get(idx & Self::CACHE_MASK) {
            Some(slot) if slot.key == key && (!self.ast_mode || slot.val < 0) => Some(slot.val),
            _ => None,
        }
    }

    #[inline(always)]
    pub(crate) fn memo_get_pure(&self, idx: usize, key: u64) -> Option<i32> {
        // AST 副作用を持たない規則は AST モードでも成功・失敗ともに再利用できる
        #[cfg(test)]
        if self.no_memo & 1 != 0 {
            return None;
        }
        match self.cache.get(idx & Self::CACHE_MASK) {
            Some(slot) if slot.key == key => Some(slot.val),
            _ => None,
        }
    }

    #[inline(always)]
    pub(crate) fn memo_set(&mut self, idx: usize, key: u64, val: i32) {
        if let Some(slot) = self.cache.get_mut(idx & Self::CACHE_MASK) {
            *slot = Slot { key, val, cost: 0 };
        }
    }

    /// 最遠成功位置を更新する。
    #[inline(always)]
    pub(crate) fn note_max_pos(&mut self, end: i32) {
        if end > self.max_pos {
            self.max_pos = end;
        }
    }

    /// メモ化規則の終了処理：最遠位置を更新し、結果を記録して返す。
    #[inline(always)]
    pub(crate) fn memo_finish(&mut self, idx: usize, key: u64, res: i32) -> i32 {
        self.note_max_pos(res);
        self.memo_set(idx, key, res);
        res
    }

    /// 入れ子を作る規則の結果が、手間のかかった結果の表（[`costly`]）にあれば返す。
    #[inline(always)]
    pub(crate) fn costly_get(&self, pos: i32, rule: u32) -> Option<i32> {
        self.costly_get_pure(pos, self.memo_key(pos, rule))
            .filter(|&v| !self.ast_mode || v < 0)
    }

    #[inline(always)]
    fn costly_get_pure(&self, pos: i32, key: u64) -> Option<i32> {
        #[cfg(test)]
        if self.no_memo & 5 != 0 {
            return None;
        }
        self.costly.get(pos, key)
    }

    /// `memo_finish` に加えて、作業量 `start` から始めた評価に手間がかかっていれば、別の表にも残す。
    #[inline(always)]
    pub(crate) fn memo_finish_costly(&mut self, start: u64, idx: usize, key: u64, res: i32) -> i32 {
        let cost = self.work_used.saturating_sub(start);
        if cost >= costly::MIN_COST {
            self.costly.set(key, res, cost);
        }
        self.memo_finish(idx, key, res)
    }

    /// PEG の `e*`：`e` が失敗するか前進しなくなるまで繰り返す。
    /// 最後の（失敗・空成功の）試行の AST は巻き戻す。`(終了位置, 成功回数)` を返す。
    #[inline(always)]
    pub(crate) fn repeat(
        &mut self,
        s: &[u8],
        mut pos: i32,
        e: impl Fn(&mut Self, &[u8], i32) -> i32,
    ) -> (i32, i32) {
        let mut count = 0;
        loop {
            if !self.charge_work() {
                return (-1, count);
            }
            let mark = self.ast_checkpoint();
            let next = e(self, s, pos);
            if next < 0 || next == pos {
                self.ast_restore(mark);
                return (pos, count);
            }
            pos = next;
            count += 1;
        }
    }

    /// 先読みの評価：AST を記録せず、AST 状態を必ず元に戻す。
    #[inline(always)]
    pub(crate) fn lookahead(
        &mut self,
        s: &[u8],
        pos: i32,
        e: impl Fn(&mut Self, &[u8], i32) -> i32,
    ) -> i32 {
        let mark = self.ast_checkpoint();
        let mode = self.ast_mode;
        self.ast_mode = false;
        let end = e(self, s, pos);
        self.ast_mode = mode;
        self.ast_restore(mark);
        end
    }

    /// PEG の `&e`：成功すれば位置を進めずに成功する。
    #[inline(always)]
    pub(crate) fn and_ahead(
        &mut self,
        s: &[u8],
        pos: i32,
        e: impl Fn(&mut Self, &[u8], i32) -> i32,
    ) -> i32 {
        if self.lookahead(s, pos, e) >= 0 {
            pos
        } else {
            -1
        }
    }

    /// PEG の `!e`：失敗すれば位置を進めずに成功する。
    #[inline(always)]
    pub(crate) fn not_ahead(
        &mut self,
        s: &[u8],
        pos: i32,
        e: impl Fn(&mut Self, &[u8], i32) -> i32,
    ) -> i32 {
        if self.lookahead(s, pos, e) < 0 {
            pos
        } else {
            -1
        }
    }

    /// 固定メモ化キャッシュのバイト容量を返す（32,768 バイト）。
    pub const fn memo_bytes(&self) -> usize {
        2048 * core::mem::size_of::<Slot>()
    }

    /// リソース上限による中断があった場合にその種別を返す（文法拒否とは区別する）。
    pub const fn limit_error(&self) -> Option<ParseLimit> {
        self.limit_error
    }

    /// 再帰循環ガード上限を設定する（0 は 1 として扱う）。十分なスタックを確保した上で変更すること。
    pub fn set_recursion_limit(&mut self, limit: usize) {
        self.recursion_limit = limit.max(1);
    }

    /// 作業予算を設定する。`None`（既定）は無制限。予算は解析1回ごとに数え直す。
    ///
    /// 作業単位は、メモ表が外れて規則本体を評価する回数、再帰ガード規則に入る回数、
    /// `*`/`+` の繰り返し1回、手書きの字句走査が空白まで読み進めたバイト数の和である
    /// （`docs/RESOURCES.md`）。`Some(0)` は作業をする解析をすべて止め、`Some(u64::MAX)` は無制限と同じ。予算を超えると解析は中断し、
    /// [`limit_error`](Self::limit_error) が [`ParseLimit::WorkBudget`] を返す（文法拒否とは区別される）。
    pub fn set_work_budget(&mut self, budget: Option<u64>) {
        self.work_budget = budget.unwrap_or(u64::MAX);
    }

    /// 現在の作業予算（`None` は無制限）。
    pub const fn work_budget(&self) -> Option<u64> {
        if self.work_budget == u64::MAX {
            None
        } else {
            Some(self.work_budget)
        }
    }

    /// 直前の解析で消費した作業単位の数。予算切れのときは予算 + 1 になる。
    /// 同じ入力・開始規則・AST 指定なら、Native と Wasm で同じ値になる。
    pub const fn work_used(&self) -> u64 {
        self.work_used
    }

    /// 文法のモードを設定する（既定は [`Mode::Peg`]）。次の解析から有効で、解析をまたいで保持される。
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// 現在の文法のモード。
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// 作業単位を1つ消費する。予算を超えたら `WorkBudget` を記録して `false` を返す。
    #[inline(always)]
    pub(crate) fn charge_work(&mut self) -> bool {
        self.work_used += 1;
        if self.work_used > self.work_budget {
            self.exhaust_work_budget();
            return false;
        }
        true
    }

    /// 手書きの字句走査で読んだ `bytes` バイトを作業単位として消費する（[`charge_work`](Self::charge_work) と同じ規則）。
    #[inline]
    pub(crate) fn charge_scan(&mut self, bytes: usize) -> bool {
        self.work_used = self.work_used.saturating_add(bytes as u64);
        if self.work_used > self.work_budget {
            self.exhaust_work_budget();
            return false;
        }
        true
    }

    #[cold]
    #[inline(never)]
    fn exhaust_work_budget(&mut self) {
        // 予算切れの後に失敗が巻き戻る間の消費は数えない（値は常に予算 + 1）。
        self.work_used = self.work_budget + 1;
        // 先に記録された上限（再帰上限など）を上書きしない。
        if self.limit_error.is_none() {
            self.limit_error = Some(ParseLimit::WorkBudget);
        }
    }

    #[inline]
    pub(crate) fn enter_recursive_rule(&mut self) -> bool {
        if self.limit_error.is_some() || !self.charge_work() {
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
        self.ast_buf.get(..self.ast_len).unwrap_or_default()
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

    /// AST テープの `ast_len + offset` に書く（呼び出し元が容量を確認済み。範囲外なら何もしない）。
    #[inline(always)]
    fn ast_put(&mut self, offset: usize, value: u32) {
        if let Some(slot) = self.ast_buf.get_mut(self.ast_len + offset) {
            *slot = value;
        }
    }

    #[inline(always)]
    pub(crate) fn ast_push_enter(&mut self, rule_id: u32, pos: i32) {
        if self.ast_truncated {
            return;
        }
        if self.ast_len + 2 <= self.ast_limit {
            self.ast_put(0, rule_id << 1);
            self.ast_put(1, pos as u32);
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
        if self.ast_len + 2 <= self.ast_limit {
            self.ast_put(0, (rule_id << 1) | 1);
            self.ast_put(1, end_pos as u32);
            self.ast_len += 2;
        } else {
            self.ast_truncated = true;
        }
    }

    /// AST を記録する規則の開始：開始イベントを積み、失敗時の巻き戻し点を返す。
    #[inline(always)]
    pub(crate) fn ast_begin(&mut self, rule_id: u32, pos: i32) -> (usize, bool) {
        let mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(rule_id, pos);
        }
        mark
    }

    /// AST を記録する規則の終了：成功なら終了イベントを積み、失敗なら規則全体を巻き戻す。
    #[inline(always)]
    pub(crate) fn ast_finish(&mut self, rule_id: u32, res: i32, mark: (usize, bool)) {
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(rule_id, res);
            } else {
                self.ast_restore(mark);
            }
        }
    }

    /// AST モードで、規則 `ast_id` が `pos` で成功すると既に分かっていれば、印を置いて終了位置を返す（#126）。
    ///
    /// 評価し直して記録すると、失敗する選択肢が同じ前置きを読むたびに部分木を記録し直し、入れ子の段ごとに
    /// 作業量が掛け算で増える。印は葉と同じ 4 語で、どの部分木の記録よりも長くない。
    #[inline(always)]
    pub(crate) fn ast_defer_known(&mut self, pos: i32, rule: u32, ast_id: u32) -> Option<i32> {
        if self.ast_mode {
            self.ast_defer_known_slow(pos, rule, ast_id)
        } else {
            None
        }
    }

    #[inline(never)]
    fn ast_defer_known_slow(&mut self, pos: i32, rule: u32, ast_id: u32) -> Option<i32> {
        if self.ast_expanding(ast_id, pos) {
            self.ast_expanded(); // 展開する規則自身は、本体を評価する
            return None;
        }
        let key = self.memo_key(pos, rule);
        let end = self
            .memo_get_pure(Self::memo_idx(pos, rule), key)
            .or_else(|| self.costly_get_pure(pos, key))?;
        if end >= 0 {
            self.ast_defer(ast_id, pos, end);
        }
        Some(end)
    }

    /// `pos` で成功した規則 `ast_id` の印を置く。
    pub(crate) fn ast_defer(&mut self, ast_id: u32, pos: i32, end: i32) {
        self.ast_push_leaf(ast_id | DEFERRED, pos, end);
        self.ast_deferred = true;
    }

    /// 展開する規則の本体に入った。以後の評価は、通常どおり印を使う。
    pub(crate) fn ast_expanded(&mut self) {
        self.expanding = None;
    }

    /// いま、規則 `ast_id` の `pos` の印を展開しているか。
    pub(crate) fn ast_expanding(&self, ast_id: u32, pos: i32) -> bool {
        self.expanding == Some((ast_id, pos))
    }

    /// 解析の成功後に、残った印を部分木に置き換える（#126）。
    ///
    /// テープを末尾から読み、印の後ろのイベントはテープの後ろ側へ移し、印は取り除いてその場所で規則を
    /// 評価する。評価で新しくできた印も、続けて同じように展開する。印は展開後の部分木より長くないので、
    /// 途中でテープが足りなくなるのは、展開後の AST が `AST_CAP` に収まらないときだけである。
    fn expand_deferred(&mut self, s: &[u8]) {
        while self.limit_error.is_none() && !self.ast_truncated {
            // 印は「開始・終了」の 2 イベントで、どちらにも DEFERRED が付く。最後の印の終了イベントを探す。
            let tape = self.ast_slice();
            let last = tape
                .as_chunks::<2>()
                .0
                .iter()
                .rposition(|[id, _]| id & (DEFERRED << 1) != 0);
            let from = last.map_or(0, |i| 2 * i + 2);
            self.ast_limit -= self.ast_len - from;
            self.ast_buf.copy_within(from..self.ast_len, self.ast_limit);
            if from == 0 {
                self.ast_buf.copy_within(self.ast_limit.., 0);
                self.ast_len = AST_CAP - self.ast_limit;
                return;
            }
            self.ast_len = from - 4;
            if let Some(&[id, pos, ..]) = self.ast_buf.get(from - 4..from) {
                let (ast_id, pos) = ((id >> 1) & !DEFERRED, pos as i32);
                self.expanding = Some((ast_id, pos));
                let end = self.eval_deferred(s, ast_id, pos);
                debug_assert!(end >= 0 || self.limit_error.is_some());
            }
        }
    }

    #[inline(always)]
    pub(crate) fn ast_push_leaf(&mut self, rule_id: u32, pos: i32, end_pos: i32) {
        if self.ast_truncated {
            return;
        }
        if self.ast_len + 4 <= self.ast_limit {
            self.ast_put(0, rule_id << 1);
            self.ast_put(1, pos as u32);
            self.ast_put(2, (rule_id << 1) | 1);
            self.ast_put(3, end_pos as u32);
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

    /// 次の世代番号と、キャッシュ全消去が必要かを返す（1..=GEN_MAX を巡回する）。
    #[inline(always)]
    pub(crate) const fn next_generation(gen: u32) -> (u32, bool) {
        let g = gen.wrapping_add(1);
        if g > Self::GEN_MAX || g == 0 {
            (1, true)
        } else {
            (g, false)
        }
    }

    fn begin_generation(&mut self) {
        let (gen, wrapped) = Self::next_generation(self.gen);
        self.gen = gen;
        if wrapped {
            for slot in self.cache.iter_mut() {
                slot.key = 0;
            }
            self.costly.clear();
            self.tok = [TOK_EMPTY; TOK_SLOTS];
        }
        self.gen_base = self.gen << 10;
        self.costly.begin();
    }

    // post_word <- pause / !nucleus lojban_word. A vowel immediately
    // before whitespace or EOF is a nucleus and cannot start a pause.
    // Longer vowel runs (e.g. the 'iy' in 'saiy') need the full probe.
    // A comma before the vowel (`si,a`) needs the full probe.
    fn isolated_vowel(suffix: &[u8]) -> bool {
        match suffix {
            [vowel] => cf(*vowel) & F_VOWEL != 0,
            [vowel, next, ..] => cf(*vowel) & F_VOWEL != 0 && cf(*next) & F_SPACE != 0,
            [] => false,
        }
    }

    /// `suffix` が（文字の前のコンマを飛ばして）h と母音 `vowel` で始まるか。
    fn matches_h_vowel(suffix: &[u8], vowel: u8) -> bool {
        let h = skip_commas(suffix, 0);
        let v = skip_commas(suffix, h + 1);
        cf(at(suffix, h)) & F_H != 0 && (at(suffix, v) | 32) == vowel
    }

    fn keep_gate_probe(&mut self, end: i32) -> bool {
        // 作業予算が切れていれば、ここで上限を消しても本解析の最初の消費で再び WorkBudget になる。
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
            let first = at(s, i) | 32;
            if !matches!(first, b's' | b'b' | b'z') {
                continue;
            }
            // 語の中の文字の前にはコンマを置ける（`s,i`、#81）。2 文字目はコンマを飛ばして見る。
            let second = skip_commas(s, i + 1);
            let suffix = s.get(second + 1..).unwrap_or_default();
            let pos = i as i32;
            match (first, at(s, second) | 32) {
                (b's', b'a') if self.last_sa < 0 && !Self::isolated_vowel(suffix) => {
                    let end = self.r_SA(s, pos);
                    if self.keep_gate_probe(end) {
                        self.last_sa = pos;
                    }
                }
                (b's', b'i') if !Self::isolated_vowel(suffix) => {
                    // 最後の SI が決まった後は、綴りだけで数える。1 回の判定は空白まで読み進めるので、
                    // すべての候補を判定すると、空白のない入力で作業量が長さの 2 乗になる。
                    let known = self.last_si >= 0;
                    let end = if known { pos } else { self.r_SI(s, pos) };
                    if known || self.keep_gate_probe(end) {
                        self.last_si = self.last_si.max(pos);
                        // cmavo は子音の直後から始まらないので、`valsi` の末尾などは数えない（#123）。
                        if i == 0 || cf(at(s, i - 1)) & F_CONS == 0 {
                            self.si_count += 1;
                        }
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
                    if self.last_zei < 0 && at(suffix, skip_commas(suffix, 0)) | 32 == b'i' =>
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
        }
        let lp = self.last_sa.max(self.last_si).max(self.last_bahe);
        self.last_pre = lp;
        self.last_guard = lp.max(self.last_bu).max(self.last_zei);
        self.begin_generation();
        self.max_pos = 0;
    }

    fn parse_internal(&mut self, s: &[u8], rule: StartRule, record_ast: bool) -> i32 {
        self.begin_generation();
        self.vy_cache.clear();
        self.max_pos = 0;
        self.ast_mode = false;
        self.ast_len = 0;
        self.ast_limit = AST_CAP;
        self.ast_truncated = false;
        self.ast_deferred = false;
        self.expanding = None;
        self.last_sa = -1;
        self.last_si = -1;
        self.si_count = 0;
        self.si_unclosed = Marks::EMPTY;
        self.runs = [WordRun::EMPTY; RUNS];
        if self.mode == Mode::Camxes {
            for run in &mut self.erasure_runs {
                run.marks.clear();
            }
        }
        self.si_inner = false;
        self.lerfu_inner = false;
        self.last_su = -1;
        self.last_bahe = -1;
        self.last_pre = -1;
        self.last_zei = -1;
        self.last_bu = -1;
        self.last_guard = -1;
        self.last_zohu = -1;
        self.recursion_depth = 0;
        self.work_used = 0;
        self.limit_error = None;
        if s.len() > MAX_INPUT_LEN {
            self.limit_error = Some(ParseLimit::InputTooLong);
            return -1;
        }
        if matches!(rule, StartRule::LojbanText) {
            self.scan_erasures(s);
        }
        #[cfg(test)]
        if self.no_pruning {
            // 全ゲートを「全位置に候補あり」とみなす（最も保守的な走査結果と同値）。
            self.last_sa = i32::MAX;
            self.last_si = i32::MAX;
            self.si_count = usize::MAX;
            self.last_su = i32::MAX;
            self.last_bahe = i32::MAX;
            self.last_pre = i32::MAX;
            self.last_zei = i32::MAX;
            self.last_bu = i32::MAX;
            self.last_guard = i32::MAX;
            self.last_zohu = i32::MAX;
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
        if self.ast_deferred && res >= 0 && self.limit_error.is_none() {
            self.expand_deferred(s);
        }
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

// コンパイル時に証明する不変条件（docs/INVARIANTS.md）。
// INV-1: 世代ビットは規則 ID の 10 ビットと重ならず、キーの下位 32 ビットに収まる。
const _: () = assert!((LojbanParser::GEN_MAX as u64) << 10 <= u32::MAX as u64);
const _: () = assert!(LojbanParser::GEN_MAX.leading_zeros() >= 10);
// メモ表の添字はアクセス箇所でマスクするので常に範囲内（境界検査は消える）。
const _: () = assert!(LojbanParser::CACHE_SLOTS.is_power_of_two());
const _: () = assert!(LojbanParser::CACHE_MASK == LojbanParser::CACHE_SLOTS - 1);
const _: () = assert!(core::mem::size_of::<Slot>() == 16);
// AST は (tag, pos) の対で積むため容量は偶数。規則 ID は tag の 31 ビットに収まる。
const _: () = assert!(AST_CAP.is_multiple_of(2));
const _: () = assert!(MAX_INPUT_LEN + 64 <= i32::MAX as usize);
const _: () = assert!(AST_RULE_COUNT < (1 << 31));

impl Default for LojbanParser {
    fn default() -> Self {
        Self::new()
    }
}
