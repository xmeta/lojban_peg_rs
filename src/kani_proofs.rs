//! Kani による形式証明（`cargo kani` で実行）。
//!
//! 各証明は記号値（`kani::any()`）の全域、または明記した有界範囲で成り立つことを
//! モデル検査器で示す。通常のビルド・テストには含まれない（`cfg(kani)`）。

use crate::{LojbanParser, AST_CAP, TOK_SLOTS};

const GEN_MAX: u32 = 0x003F_FFFF;
const RULE_LIMIT: u32 = 1 << 10;

/// INV-K1: メモ表の添字は全入力で表の範囲内（`get_unchecked` の安全性）。
#[kani::proof]
fn memo_index_is_in_bounds() {
    let pos: i32 = kani::any();
    let rule: u32 = kani::any();
    assert!(LojbanParser::memo_idx(pos, rule) < LojbanParser::CACHE_SLOTS);
}

/// INV-K2: 世代 1..=GEN_MAX・規則ID 0..1024 の範囲でメモキーは単射。
/// よって異なる世代・規則・位置の結果を取り違えない。
#[kani::proof]
fn memo_key_is_injective() {
    let (p1, p2): (i32, i32) = (kani::any(), kani::any());
    let (g1, g2): (u32, u32) = (kani::any(), kani::any());
    let (r1, r2): (u32, u32) = (kani::any(), kani::any());
    kani::assume(g1 >= 1 && g1 <= GEN_MAX && g2 >= 1 && g2 <= GEN_MAX);
    kani::assume(r1 < RULE_LIMIT && r2 < RULE_LIMIT);
    let k1 = LojbanParser::compose_key(p1, g1 << 10, r1);
    let k2 = LojbanParser::compose_key(p2, g2 << 10, r2);
    if k1 == k2 {
        assert!(p1 == p2 && g1 == g2 && r1 == r2);
    }
}

/// INV-K3: 有効な世代のキーは 0 にならない。消去済みスロット（key = 0）は決してヒットしない。
#[kani::proof]
fn live_key_never_matches_cleared_slot() {
    let pos: i32 = kani::any();
    let g: u32 = kani::any();
    let r: u32 = kani::any();
    kani::assume(g >= 1 && g <= GEN_MAX && r < RULE_LIMIT);
    assert!(LojbanParser::compose_key(pos, g << 10, r) != 0);
}

/// INV-K4: 世代番号は任意の状態から 1..=GEN_MAX に入り、巡回しない限り厳密に増加する。
/// 巡回時は全消去が要求される。`gen << 10` は規則ID のビットと重ならず溢れない。
#[kani::proof]
fn generation_step_is_monotone_until_wrap() {
    let gen: u32 = kani::any();
    let (next, wrapped) = LojbanParser::next_generation(gen);
    assert!(next >= 1 && next <= GEN_MAX);
    assert!(((next << 10) >> 10) == next);
    assert!((next << 10) & (RULE_LIMIT - 1) == 0);
    if !wrapped {
        assert!(next == gen + 1);
    } else {
        assert!(next == 1 && (gen >= GEN_MAX || gen == u32::MAX));
    }
}

/// INV-K5: 前回の全消去以降の世代はすべて相異なる（巡回なしの区間で単調増加）。
/// K2 と合わせ、別の解析が書いたキャッシュ結果は現在の解析でヒットしない。
#[kani::proof]
#[kani::unwind(6)]
fn generations_since_last_wrap_are_distinct() {
    let start: u32 = kani::any();
    kani::assume(start <= GEN_MAX);
    let mut g = start;
    let mut seen = [0u32; 4];
    let mut n = 0;
    let mut steps = 0;
    while steps < 4 {
        steps += 1;
        let (next, wrapped) = LojbanParser::next_generation(g);
        if wrapped {
            n = 0; // 全消去後は過去の世代のキーが残らない
        }
        let mut i = 0;
        while i < n {
            assert!(seen[i] != next);
            i += 1;
        }
        if n < seen.len() {
            seen[n] = next;
            n += 1;
        }
        g = next;
    }
}

/// INV-K6: トークンキャッシュの枠番号は常に範囲内。
#[kani::proof]
fn token_slot_index_is_in_bounds() {
    let pos: i32 = kani::any();
    assert!((pos as usize & (TOK_SLOTS - 1)) < TOK_SLOTS);
}

fn symbolic_ast_parser() -> LojbanParser {
    let mut p = LojbanParser::new();
    let len: usize = kani::any();
    kani::assume(len <= AST_CAP && len % 2 == 0);
    p.ast_len = len;
    p.ast_truncated = kani::any();
    p
}

fn ast_state_ok(p: &LojbanParser) -> bool {
    p.ast_len <= AST_CAP && p.ast_len % 2 == 0
}

/// INV-K7: AST の記録は全長・全状態で範囲外書き込みをせず、長さは偶数で容量以下を保つ。
/// 打ち切り後は何も記録しない。容量不足なら長さを変えずに打ち切りを立てる。
#[kani::proof]
fn ast_push_preserves_tape_invariants() {
    let mut p = symbolic_ast_parser();
    let before = p.ast_checkpoint();
    let rule: u32 = kani::any();
    kani::assume(rule < RULE_LIMIT);
    let pos: i32 = kani::any();
    let end: i32 = kani::any();
    match kani::any::<u8>() % 3 {
        0 => p.ast_push_enter(rule, pos),
        1 => p.ast_push_exit(rule, end),
        _ => p.ast_push_leaf(rule, pos, end),
    }
    assert!(ast_state_ok(&p));
    if before.1 {
        assert!(p.ast_checkpoint() == before);
    } else if p.ast_truncated {
        assert!(p.ast_len == before.0);
    } else {
        assert!(p.ast_len > before.0);
    }
    assert!(!before.1 || p.ast_truncated); // 打ち切りは単調
}

/// INV-K8: leaf と enter の後の restore は長さ・打ち切りフラグを戻す。
/// 記録内容の一致や任意の操作列はこの harness の対象外。
#[kani::proof]
fn ast_restore_undoes_pushes() {
    let mut p = symbolic_ast_parser();
    let mark = p.ast_checkpoint();
    p.ast_push_leaf(kani::any::<u32>() % RULE_LIMIT, kani::any(), kani::any());
    p.ast_push_enter(kani::any::<u32>() % RULE_LIMIT, kani::any());
    p.ast_restore(mark);
    assert!(p.ast_checkpoint() == mark);
}

/// INV-K9: 有効な初期深さと設定値 <= 2^20 の下で、ガード1回の深さと制限エラーを検証する。
#[kani::proof]
fn recursion_guard_never_exceeds_limit() {
    let mut p = LojbanParser::new();
    let limit: usize = kani::any();
    kani::assume(limit <= 1 << 20);
    p.set_recursion_limit(limit);
    let depth: usize = kani::any();
    kani::assume(depth <= p.recursion_limit);
    p.recursion_depth = depth;
    let had_error = kani::any();
    if had_error {
        p.limit_error = Some(crate::ParseLimit::RecursionLimit);
    }
    let entered = p.enter_recursive_rule();
    assert!(p.recursion_depth <= p.recursion_limit);
    if entered {
        assert!(!had_error && p.recursion_depth == depth + 1);
    } else {
        assert!(p.recursion_depth == depth && p.limit_error.is_some());
    }
}

const ZOI_N: usize = 3;
const ALPHABET: [u8; 6] = [b'h', b'H', b'\'', b',', b'a', b'A'];

fn short_word() -> ([u8; ZOI_N], usize) {
    let mut w = [0u8; ZOI_N];
    let mut i = 0;
    while i < ZOI_N {
        w[i] = ALPHABET[kani::any::<usize>() % ALPHABET.len()];
        i += 1;
    }
    let len: usize = kani::any();
    kani::assume(len <= ZOI_N);
    (w, len)
}

/// INV-K10: ZOI 区切り語の一致は同値関係（反射・対称・推移）。
/// 有界：長さ 3 以下、正規化に関わる全文字クラス（h/H/'/,/a/A）の全組み合わせ。
#[kani::proof]
#[kani::unwind(5)]
fn zoi_delimiter_equality_is_an_equivalence() {
    let (a, la) = short_word();
    let (b, lb) = short_word();
    let (c, lc) = short_word();
    let (a, b, c) = (&a[..la], &b[..lb], &c[..lc]);
    let eq = LojbanParser::zoi_delimiters_equal;
    assert!(eq(a, a));
    assert!(eq(a, b) == eq(b, a));
    if eq(a, b) && eq(b, c) {
        assert!(eq(a, c));
    }
}

/// INV-K11: 入力長が `MAX_INPUT_LEN` 以下なら、0..=len + 59 の位置に字句規則が足す定数（最大 +5）を
/// 足しても i32 は溢れず、`as usize` との相互変換で値が変わらない。
#[kani::proof]
fn position_offsets_never_overflow() {
    let len: usize = kani::any();
    kani::assume(len <= crate::MAX_INPUT_LEN);
    let pos: i32 = kani::any();
    kani::assume(pos >= 0 && (pos as usize) <= len + 59);
    let k: i32 = kani::any();
    kani::assume((0..=5).contains(&k));
    let q = pos.checked_add(k);
    assert!(q.is_some());
    let q = q.unwrap();
    assert!(q >= 0 && (q as usize) as i32 == q);
    assert!((len as i32) >= 0);
}
