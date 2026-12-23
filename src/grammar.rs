//! AOT コンパイル済みロジバン PEG 構文・形態素規則群（`grammar/lojban.peg` 由来）。
//!
//! 生成コード由来の識別子規約・一時変数の許容のみをこのモジュールに局所化しています。

#![allow(non_snake_case, unused_variables, unused_mut, unused_assignments)]

use crate::tables::{at, first::*, has_2_vowels_in_word, mask128_has, selmao::*, skip_commas};

/// Position after the letter `lower` (ASCII lowercase) at `pos`, skipping the
/// commas before it as `comma* [xX]` does (#81); -1 when it is not there.
#[inline]
fn letter_after_commas(s: &[u8], pos: i32, lower: u8) -> i32 {
    if pos < 0 {
        return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
    }
    let p = skip_commas(s, pos as usize);
    if (at(s, p) | 32) == lower {
        p as i32 + 1
    } else {
        -1
    }
}
use crate::{LojbanParser, ParseLimit, SI_UNCLOSED};

/// PEG の連接の 1 要素：直前までが成功していれば次の要素を評価する。
macro_rules! step {
    ($q:ident = $e:expr) => {
        if $q >= 0 {
            $q = $e;
        }
    };
}

/// PEG の連接の開始：位置変数 `$q` と、連接全体が失敗したときの AST 巻き戻し点 `$mark`。
macro_rules! seq_start {
    ($self:ident, $q:ident = $pos:expr, $mark:ident) => {
        let mut $q: i32 = $pos;
        let $mark = $self.ast_checkpoint();
    };
}

/// 失敗（負の位置）なら AST を巻き戻し点まで戻す。
macro_rules! restore_if_failed {
    ($self:ident, $pos:expr, $mark:expr) => {
        if $pos < 0 {
            $self.ast_restore($mark);
        }
    };
}

/// メモ表を引き、当たれば呼び出し元の規則関数から即座に返す。外れたら作業単位を1つ消費して `(添字, キー)`。
/// 作業予算が切れていれば失敗（-1）を返す。
macro_rules! memo_lookup {
    ($self:ident, $pos:expr, $rule:expr) => {{
        let idx = Self::memo_idx($pos, $rule);
        let key = $self.memo_key($pos, $rule);
        if let Some(v) = $self.memo_get(idx, key) {
            return v;
        }
        if !$self.charge_work() {
            return -1;
        }
        (idx, key)
    }};
}

/// PEG の `e?`（`e` は単一の規則呼び出し）：失敗時は AST を巻き戻し、位置を進めない。
/// 関数ではなくマクロにして、展開後のコードを従来の生成コードと同一に保つ。
macro_rules! optional {
    ($self:ident, $s:ident, $pos:expr, $rule:ident) => {{
        let start = $pos;
        let mark = $self.ast_checkpoint();
        let next = $self.$rule($s, start);
        if next < 0 {
            $self.ast_restore(mark);
        }
        if next >= 0 {
            next
        } else {
            start
        }
    }};
}

/// `memo_lookup!` と同じだが、AST 副作用を持たない規則として成功も再利用する。
macro_rules! memo_lookup_pure {
    ($self:ident, $pos:expr, $rule:expr) => {{
        let idx = Self::memo_idx($pos, $rule);
        let key = $self.memo_key($pos, $rule);
        if let Some(v) = $self.memo_get_pure(idx, key) {
            return v;
        }
        if !$self.charge_work() {
            return -1;
        }
        (idx, key)
    }};
}

/// `si_extent` の走査で、開いたままの語の位置（外側から順）。
///
/// 枠が足りなくなったら、外側の半分は全部、残りは等間隔に間引いて覚える。間引いた語の間は
/// 後で走査し直すが、次に覚えている語で止まるので、文末まで走査し直すことはない。
struct SiOpen {
    at: [i32; SI_UNCLOSED],
    len: usize,
    room: usize,
    stride: usize,
}

impl SiOpen {
    fn new(room: usize) -> Self {
        Self {
            at: [0; SI_UNCLOSED],
            len: 0,
            room: room.clamp(8, SI_UNCLOSED),
            stride: 1,
        }
    }
    /// `index` 番目の枠に入る語の深さ。
    fn depth(&self, index: usize) -> usize {
        let dense = self.room / 2;
        index.min(dense) + index.saturating_sub(dense) * self.stride
    }
    /// 深さ `depth` の語が `pos` で開いた。
    fn push(&mut self, depth: usize, pos: i32) {
        if self.len >= self.room && depth == self.depth(self.len) {
            let dense = self.room / 2;
            let mut len = dense;
            for from in (dense..self.len).step_by(2) {
                if let Some(&q) = self.at.get(from) {
                    if let Some(slot) = self.at.get_mut(len) {
                        *slot = q;
                        len += 1;
                    }
                }
            }
            self.len = len;
            self.stride = self.stride.saturating_mul(2);
        }
        if depth == self.depth(self.len) {
            if let Some(slot) = self.at.get_mut(self.len) {
                *slot = pos;
                self.len += 1;
            }
        }
    }
    /// 深さ `depth` 以上の語が閉じた。
    fn close(&mut self, depth: usize) {
        while self.len > 0 && self.depth(self.len - 1) >= depth {
            self.len -= 1;
        }
    }
}

impl LojbanParser {
    pub(crate) fn r_lojban_text(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 193);
        seq_start!(self, q1 = pos, sv2);
        q1 = self.r_text(s, q1);
        step!(q1 = self.r_EOF(s, q1));
        restore_if_failed!(self, q1, sv2);
        let res = q1;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_text(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 284);
        let ast_mark = self.ast_begin(180, pos);
        seq_start!(self, q5 = pos, sv6);
        q5 = self.r_intro_null(s, q5);
        step!(q5 = self.repeat(s, q5, Self::r_NAI_clause).0);
        step!(q5 = self.r_text_part_2(s, q5));
        if q5 >= 0 {
            let mut r16: i32 = q5;
            seq_start!(self, q20 = r16, sv21);
            q20 = self.not_ahead(s, q20, Self::r_text_1);
            step!(q20 = self.r_joik_jek(s, q20));
            restore_if_failed!(self, q20, sv21);
            let n18 = q20;
            q5 = if n18 >= 0 { n18 } else { r16 };
        }
        step!(q5 = optional!(self, s, q5, r_text_1));
        step!(q5 = optional!(self, s, q5, r_si_clause));
        step!(q5 = self.r_faho_clause(s, q5));
        restore_if_failed!(self, q5, sv6);
        let res = q5;
        self.ast_finish(180, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_intro_null(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 184);
        seq_start!(self, q38 = pos, sv39);
        // 繰り返しの1回目が失敗する通常の文では、作業単位を消費しない。
        let n = self.intro_space(s, q38);
        if n > q38 {
            q38 = self.repeat(s, n, Self::intro_space).0;
        }
        step!(q38 = self.repeat(s, q38, Self::r_su_clause).0);
        // SI は、走査で見つけた最後の SI（last_si）より後では一致しない。
        if q38 >= 0 && q38 <= self.last_si {
            q38 = self.repeat(s, q38, Self::intro_si_word).0;
        }
        restore_if_failed!(self, q38, sv39);
        let res = q38;
        self.memo_finish(memo_idx, memo_key, res)
    }
    /// `intro_null` の `(initial_spaces / !ybu y+ !BU !h !nucleus)` の1回分（#77）。
    fn intro_space(&mut self, s: &[u8], pos: i32) -> i32 {
        let n = self.r_initial_spaces(s, pos);
        if n >= 0 {
            return n;
        }
        let p = skip_commas(s, pos as usize);
        if p >= s.len() || (at(s, p) | 32) != b'y' {
            return -1;
        }
        let mut q = self.not_ahead(s, pos, Self::r_ybu);
        step!(q = self.repeat(s, q, Self::r_y).0);
        if q == pos {
            return -1;
        }
        step!(q = self.not_ahead(s, q, Self::r_BU));
        step!(q = self.not_ahead(s, q, Self::r_h));
        step!(q = self.not_ahead(s, q, Self::r_nucleus));
        q
    }
    /// `intro_null` の `(SI spaces?)` の1回分（#75）。
    fn intro_si_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let q = self.r_SI(s, pos);
        if q < 0 {
            return -1;
        }
        optional!(self, s, q, r_spaces)
    }
    pub(crate) fn r_text_part_2(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 286);
        seq_start!(self, q51 = pos, sv52);
        let mut t53: i32 = -1;
        let sv55 = self.ast_checkpoint();
        let sa60 = self.ast_checkpoint();
        let (r56, k57) = self.repeat(s, q51, Self::r_CMENE_clause);
        if k57 < 1 {
            self.ast_restore(sa60);
        }
        let a54 = if k57 >= 1 { r56 } else { -1 };
        restore_if_failed!(self, a54, sv55);
        t53 = a54;
        if t53 < 0 {
            let sv62 = self.ast_checkpoint();
            let mut r63: i32 = q51;
            let sv66 = self.ast_checkpoint();
            let n65 = self.r_indicators(s, r63);
            restore_if_failed!(self, n65, sv66);
            let a61 = if n65 >= 0 { n65 } else { r63 };
            restore_if_failed!(self, a61, sv62);
            t53 = a61;
        }
        q51 = t53;
        step!(q51 = self.repeat(s, q51, Self::r_free).0);
        restore_if_failed!(self, q51, sv52);
        let res = q51;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_text_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_text_1_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_text_1_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 285);
        let mut res: i32 = -1;
        seq_start!(self, q75 = pos, sv76);
        q75 = self.r_I_clause(s, q75);
        if q75 >= 0 {
            let mut r79: i32 = q75;
            let sv82 = self.ast_checkpoint();
            let mut n81: i32 = -1;
            let sv84 = self.ast_checkpoint();
            let a83 = self.r_jek(s, r79);
            restore_if_failed!(self, a83, sv84);
            n81 = a83;
            if n81 < 0 {
                let sv86 = self.ast_checkpoint();
                let a85 = self.r_joik(s, r79);
                restore_if_failed!(self, a85, sv86);
                n81 = a85;
            }
            restore_if_failed!(self, n81, sv82);
            q75 = if n81 >= 0 { n81 } else { r79 };
        }
        if q75 >= 0 {
            let mut r88: i32 = q75;
            seq_start!(self, q92 = r88, sv93);
            q92 = optional!(self, s, q92, r_stag);
            step!(q92 = self.r_BO_clause(s, q92));
            restore_if_failed!(self, q92, sv93);
            let n90 = q92;
            q75 = if n90 >= 0 { n90 } else { r88 };
        }
        step!(q75 = self.repeat(s, q75, Self::r_free).0);
        step!(q75 = optional!(self, s, q75, r_text_1));
        restore_if_failed!(self, q75, sv76);
        res = q75;
        if res < 0 {
            seq_start!(self, q113 = pos, sv114);
            q113 = self.niho_free(s, q113);
            step!(q113 = self.repeat(s, q113, Self::r_after_su).0);
            step!(q113 = optional!(self, s, q113, r_paragraphs));
            restore_if_failed!(self, q113, sv114);
            res = q113;
        }
        if res < 0 {
            let sv135 = self.ast_checkpoint();
            let a134 = self.r_paragraphs(s, pos);
            restore_if_failed!(self, a134, sv135);
            res = a134;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    /// `NIhO_clause+ free*`
    fn niho_free(&mut self, s: &[u8], pos: i32) -> i32 {
        let mark = self.ast_checkpoint();
        let mut next = self.r_NIhO_clause(s, pos);
        if next < 0 {
            self.ast_restore(mark);
            return -1;
        }
        next = self.repeat(s, next, Self::r_NIhO_clause).0;
        step!(next = self.repeat(s, next, Self::r_free).0);
        next
    }
    /// `after_su <- su_clause+ NIhO_clause* free*`
    pub(crate) fn r_after_su(&mut self, s: &[u8], pos: i32) -> i32 {
        let (mut q, count) = self.repeat(s, pos, Self::r_su_clause);
        if count == 0 {
            return -1;
        }
        q = self.repeat(s, q, Self::r_NIhO_clause).0;
        step!(q = self.repeat(s, q, Self::r_free).0);
        q
    }
    #[inline]
    pub(crate) fn r_paragraphs(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_paragraphs_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    // paragraphs <- paragraph (NIhO_clause+ free* (after_su+ paragraphs? / paragraphs))?
    // Flatten only the direct tail recursion. Embedded texts still use the
    // normal cycle guard; AST events retain the original nested rule shape.
    pub(crate) fn r_paragraphs_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 212);
        let initial = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(154, pos);
        }
        let mut end = self.r_paragraph(s, pos);
        if end < 0 {
            self.ast_restore(initial);
        } else {
            let mut open_count = 1usize;
            loop {
                let mark = self.ast_checkpoint();
                let head = self.niho_free(s, end);
                if head < 0 {
                    self.ast_restore(mark);
                    break;
                }
                let (next, su_count) = self.repeat(s, head, Self::r_after_su);
                let after_su = self.ast_checkpoint();
                if self.ast_mode {
                    self.ast_push_enter(154, next);
                }
                let n = self.r_paragraph(s, next);
                if n < next {
                    if su_count > 0 {
                        self.ast_restore(after_su);
                        end = next;
                    } else {
                        self.ast_restore(mark);
                    }
                    break;
                }
                end = n;
                open_count += 1;
            }
            if self.ast_mode && !self.ast_truncated {
                for _ in 0..open_count {
                    self.ast_push_exit(154, end);
                }
            }
        }
        self.note_max_pos(end);
        self.memo_set(memo_idx, memo_key, end);
        end
    }
    pub(crate) fn r_paragraph(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 211);
        let ast_mark = self.ast_begin(153, pos);
        seq_start!(self, q165 = pos, sv166);
        let mut t167: i32 = -1;
        let sv169 = self.ast_checkpoint();
        let a168 = self.r_statement(s, q165);
        restore_if_failed!(self, a168, sv169);
        t167 = a168;
        if t167 < 0 {
            let sv171 = self.ast_checkpoint();
            let a170 = self.r_fragment(s, q165);
            restore_if_failed!(self, a170, sv171);
            t167 = a170;
        }
        q165 = t167;
        if q165 >= 0 {
            let mut r173: i32 = q165;
            let sa177 = self.ast_checkpoint();
            let mut k174: i32 = 0;
            loop {
                let sv176 = self.ast_checkpoint();
                seq_start!(self, q178 = r173, sv179);
                q178 = self.r_I_clause(s, q178);
                step!(q178 = self.not_ahead(s, q178, Self::r_jek));
                step!(q178 = self.not_ahead(s, q178, Self::r_joik));
                step!(q178 = self.not_ahead(s, q178, Self::r_joik_jek));
                step!(q178 = self.repeat(s, q178, Self::r_free).0);
                if q178 >= 0 {
                    let mut r200: i32 = q178;
                    let sv203 = self.ast_checkpoint();
                    let mut n202: i32 = -1;
                    let sv205 = self.ast_checkpoint();
                    let a204 = self.r_statement(s, r200);
                    restore_if_failed!(self, a204, sv205);
                    n202 = a204;
                    if n202 < 0 {
                        let sv207 = self.ast_checkpoint();
                        let a206 = self.r_fragment(s, r200);
                        restore_if_failed!(self, a206, sv207);
                        n202 = a206;
                    }
                    restore_if_failed!(self, n202, sv203);
                    q178 = if n202 >= 0 { n202 } else { r200 };
                }
                restore_if_failed!(self, q178, sv179);
                let n175 = q178;
                if n175 < 0 || n175 == r173 {
                    self.ast_restore(sv176);
                    break;
                }
                r173 = n175;
                k174 += 1;
            }
            q165 = r173;
        }
        restore_if_failed!(self, q165, sv166);
        let res = q165;
        self.ast_finish(153, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_statement(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_statement_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_statement_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 245);
        let ast_mark = self.ast_begin(166, pos);
        let mut res: i32 = -1;
        let sv209 = self.ast_checkpoint();
        let a208 = self.r_statement_1(s, pos);
        restore_if_failed!(self, a208, sv209);
        res = a208;
        if res < 0 {
            seq_start!(self, q212 = pos, sv213);
            q212 = self.r_prenex(s, q212);
            step!(q212 = self.r_statement(s, q212));
            restore_if_failed!(self, q212, sv213);
            res = q212;
        }
        self.ast_finish(166, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_statement_1(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q216 = pos, sv217);
        q216 = self.r_statement_2(s, q216);
        if q216 >= 0 {
            let mut r220: i32 = q216;
            let sa224 = self.ast_checkpoint();
            let mut k221: i32 = 0;
            loop {
                let sv223 = self.ast_checkpoint();
                seq_start!(self, q225 = r220, sv226);
                q225 = self.r_I_clause(s, q225);
                step!(q225 = self.r_joik_jek(s, q225));
                step!(q225 = optional!(self, s, q225, r_statement_2));
                restore_if_failed!(self, q225, sv226);
                let n222 = q225;
                if n222 < 0 || n222 == r220 {
                    self.ast_restore(sv223);
                    break;
                }
                r220 = n222;
                k221 += 1;
            }
            q216 = r220;
        }
        restore_if_failed!(self, q216, sv217);
        let res = q216;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_statement_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_statement_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_statement_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q234 = pos, sv235);
        q234 = self.r_statement_3(s, q234);
        if q234 >= 0 {
            let mut r238: i32 = q234;
            seq_start!(self, q242 = r238, sv243);
            q242 = self.r_I_clause(s, q242);
            if q242 >= 0 {
                let mut r246: i32 = q242;
                let sv249 = self.ast_checkpoint();
                let mut n248: i32 = -1;
                let sv251 = self.ast_checkpoint();
                let a250 = self.r_jek(s, r246);
                restore_if_failed!(self, a250, sv251);
                n248 = a250;
                if n248 < 0 {
                    let sv253 = self.ast_checkpoint();
                    let a252 = self.r_joik(s, r246);
                    restore_if_failed!(self, a252, sv253);
                    n248 = a252;
                }
                restore_if_failed!(self, n248, sv249);
                q242 = if n248 >= 0 { n248 } else { r246 };
            }
            step!(q242 = optional!(self, s, q242, r_stag));
            step!(q242 = self.r_BO_clause(s, q242));
            step!(q242 = self.repeat(s, q242, Self::r_free).0);
            step!(q242 = self.r_statement_2(s, q242));
            restore_if_failed!(self, q242, sv243);
            let n240 = q242;
            q234 = if n240 >= 0 { n240 } else { r238 };
        }
        restore_if_failed!(self, q234, sv235);
        let res = q234;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_statement_3(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv268 = self.ast_checkpoint();
        let a267 = self.r_sentence(s, pos);
        restore_if_failed!(self, a267, sv268);
        res = a267;
        if res < 0 {
            seq_start!(self, q271 = pos, sv272);
            q271 = optional!(self, s, q271, r_tag);
            step!(q271 = self.r_TUhE_clause(s, q271));
            // (su_clause+ free* text_1? / free* text_1)
            if q271 >= 0 {
                let (su_end, su_count) = self.repeat(s, q271, Self::r_su_clause);
                q271 = self.repeat(s, su_end, Self::r_free).0;
                q271 = if su_count > 0 {
                    optional!(self, s, q271, r_text_1)
                } else {
                    self.r_text_1(s, q271)
                };
            }
            step!(q271 = optional!(self, s, q271, r_TUhU_elidable));
            step!(q271 = self.repeat(s, q271, Self::r_free).0);
            restore_if_failed!(self, q271, sv272);
            res = q271;
        }
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_fragment(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_FRAGMENT, sid) {
                return -1;
            }
        }
        self.r_fragment_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_fragment_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 162);
        let ast_mark = self.ast_begin(130, pos);
        let sv353 = self.ast_checkpoint();
        let a352 = self.r_prenex(s, pos);
        restore_if_failed!(self, a352, sv353);
        let mut res: i32 = a352;
        if res < 0 {
            seq_start!(self, q338 = pos, sv339);
            q338 = self.r_terms(s, q338);
            step!(q338 = optional!(self, s, q338, r_VAU_elidable));
            step!(q338 = self.repeat(s, q338, Self::r_free).0);
            restore_if_failed!(self, q338, sv339);
            res = q338;
        }
        if res < 0 {
            seq_start!(self, q299 = pos, sv300);
            q299 = self.r_ek(s, q299);
            step!(q299 = self.repeat(s, q299, Self::r_free).0);
            restore_if_failed!(self, q299, sv300);
            res = q299;
        }
        if res < 0 {
            seq_start!(self, q310 = pos, sv311);
            q310 = self.r_gihek(s, q310);
            step!(q310 = self.repeat(s, q310, Self::r_free).0);
            restore_if_failed!(self, q310, sv311);
            res = q310;
        }
        if res < 0 {
            let sv320 = self.ast_checkpoint();
            let a319 = self.r_quantifier(s, pos);
            restore_if_failed!(self, a319, sv320);
            res = a319;
        }
        if res < 0 {
            seq_start!(self, q323 = pos, sv324);
            q323 = self.r_NA_clause(s, q323);
            step!(q323 = self.not_ahead(s, q323, Self::r_JA_clause));
            step!(q323 = self.repeat(s, q323, Self::r_free).0);
            restore_if_failed!(self, q323, sv324);
            res = q323;
        }
        if res < 0 {
            let sv355 = self.ast_checkpoint();
            let a354 = self.r_relative_clauses(s, pos);
            restore_if_failed!(self, a354, sv355);
            res = a354;
        }
        if res < 0 {
            let sv357 = self.ast_checkpoint();
            let a356 = self.r_links(s, pos);
            restore_if_failed!(self, a356, sv357);
            res = a356;
        }
        if res < 0 {
            let sv359 = self.ast_checkpoint();
            let a358 = self.r_linkargs(s, pos);
            restore_if_failed!(self, a358, sv359);
            res = a358;
        }
        self.ast_finish(130, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_prenex(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_zohu {
            return -1;
        }
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_PRENEX, sid) {
                return -1;
            }
        }
        self.r_prenex_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_prenex_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 217);
        let ast_mark = self.ast_begin(155, pos);
        seq_start!(self, q360 = pos, sv361);
        q360 = self.r_terms(s, q360);
        step!(q360 = self.r_ZOhU_clause(s, q360));
        step!(q360 = self.repeat(s, q360, Self::r_free).0);
        restore_if_failed!(self, q360, sv361);
        let res = q360;
        self.ast_finish(155, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sentence(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 234);
        let ast_mark = self.ast_begin(162, pos);
        seq_start!(self, q370 = pos, sv371);
        let mut r373: i32 = q370;
        let sv376 = self.ast_checkpoint();
        seq_start!(self, q377 = r373, sv378);
        q377 = self.r_terms(s, q377);
        step!(q377 = optional!(self, s, q377, r_CU_elidable));
        step!(q377 = self.repeat(s, q377, Self::r_free).0);
        restore_if_failed!(self, q377, sv378);
        let n375 = q377;
        restore_if_failed!(self, n375, sv376);
        q370 = if n375 >= 0 { n375 } else { r373 };
        step!(q370 = self.r_bridi_tail(s, q370));
        restore_if_failed!(self, q370, sv371);
        let res = q370;
        self.ast_finish(162, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_subsentence(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_subsentence_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_subsentence_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 261);
        let ast_mark = self.ast_begin(168, pos);
        let mut res: i32 = -1;
        let sv393 = self.ast_checkpoint();
        let a392 = self.r_sentence(s, pos);
        restore_if_failed!(self, a392, sv393);
        res = a392;
        if res < 0 {
            seq_start!(self, q396 = pos, sv397);
            q396 = self.r_prenex(s, q396);
            step!(q396 = self.r_subsentence(s, q396));
            restore_if_failed!(self, q396, sv397);
            res = q396;
        }
        self.ast_finish(168, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_bridi_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_BRIDI_TAIL, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_bridi_tail_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_bridi_tail_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 136);
        let ast_mark = self.ast_begin(127, pos);
        seq_start!(self, q400 = pos, sv401);
        q400 = self.r_bridi_tail_1(s, q400);
        if q400 >= 0 {
            let mut r404: i32 = q400;
            seq_start!(self, q408 = r404, sv409);
            q408 = self.r_gihek(s, q408);
            step!(q408 = optional!(self, s, q408, r_stag));
            step!(q408 = self.r_KE_clause(s, q408));
            step!(q408 = self.repeat(s, q408, Self::r_free).0);
            step!(q408 = self.r_bridi_tail(s, q408));
            step!(q408 = optional!(self, s, q408, r_KEhE_elidable));
            step!(q408 = self.repeat(s, q408, Self::r_free).0);
            step!(q408 = self.r_tail_terms(s, q408));
            restore_if_failed!(self, q408, sv409);
            let n406 = q408;
            q400 = if n406 >= 0 { n406 } else { r404 };
        }
        restore_if_failed!(self, q400, sv401);
        let res = q400;
        self.ast_finish(127, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_bridi_tail_1(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q436 = pos, sv437);
        q436 = self.r_bridi_tail_2(s, q436);
        if q436 >= 0 {
            let mut r440: i32 = q436;
            let sa444 = self.ast_checkpoint();
            let mut k441: i32 = 0;
            loop {
                let sv443 = self.ast_checkpoint();
                seq_start!(self, q445 = r440, sv446);
                q445 = self.r_gihek(s, q445);
                if q445 >= 0 {
                    let sv450 = self.ast_checkpoint();
                    let sm451 = self.ast_mode;
                    self.ast_mode = false;
                    seq_start!(self, q452 = q445, sv453);
                    q452 = optional!(self, s, q452, r_stag);
                    step!(q452 = self.r_BO_clause(s, q452));
                    restore_if_failed!(self, q452, sv453);
                    let l449 = q452;
                    self.ast_mode = sm451;
                    self.ast_restore(sv450);
                    q445 = if l449 < 0 { q445 } else { -1 };
                }
                if q445 >= 0 {
                    let sv462 = self.ast_checkpoint();
                    let sm463 = self.ast_mode;
                    self.ast_mode = false;
                    seq_start!(self, q464 = q445, sv465);
                    q464 = optional!(self, s, q464, r_stag);
                    step!(q464 = self.r_KE_clause(s, q464));
                    restore_if_failed!(self, q464, sv465);
                    let l461 = q464;
                    self.ast_mode = sm463;
                    self.ast_restore(sv462);
                    q445 = if l461 < 0 { q445 } else { -1 };
                }
                step!(q445 = self.repeat(s, q445, Self::r_free).0);
                step!(q445 = self.r_bridi_tail_2(s, q445));
                step!(q445 = self.r_tail_terms(s, q445));
                restore_if_failed!(self, q445, sv446);
                let n442 = q445;
                if n442 < 0 || n442 == r440 {
                    self.ast_restore(sv443);
                    break;
                }
                r440 = n442;
                k441 += 1;
            }
            q436 = r440;
        }
        restore_if_failed!(self, q436, sv437);
        let res = q436;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_bridi_tail_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_BRIDI_TAIL_2, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_bridi_tail_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_bridi_tail_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q480 = pos, sv481);
        q480 = self.r_bridi_tail_3(s, q480);
        if q480 >= 0 {
            let mut r484: i32 = q480;
            seq_start!(self, q488 = r484, sv489);
            q488 = self.r_gihek(s, q488);
            step!(q488 = optional!(self, s, q488, r_stag));
            step!(q488 = self.r_BO_clause(s, q488));
            step!(q488 = self.repeat(s, q488, Self::r_free).0);
            step!(q488 = self.r_bridi_tail_2(s, q488));
            step!(q488 = self.r_tail_terms(s, q488));
            restore_if_failed!(self, q488, sv489);
            let n486 = q488;
            q480 = if n486 >= 0 { n486 } else { r484 };
        }
        restore_if_failed!(self, q480, sv481);
        let res = q480;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_bridi_tail_3(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        seq_start!(self, q507 = pos, sv508);
        q507 = self.r_selbri(s, q507);
        step!(q507 = self.r_tail_terms(s, q507));
        restore_if_failed!(self, q507, sv508);
        res = q507;
        if res < 0 {
            let sv512 = self.ast_checkpoint();
            let a511 = self.r_gek_sentence(s, pos);
            restore_if_failed!(self, a511, sv512);
            res = a511;
        }
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_gek_sentence(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_GEK_SENTENCE, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_gek_sentence_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_gek_sentence_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 167);
        let ast_mark = self.ast_begin(134, pos);
        let mut res: i32 = -1;
        seq_start!(self, q515 = pos, sv516);
        q515 = self.r_gek(s, q515);
        step!(q515 = self.r_subsentence(s, q515));
        step!(q515 = self.r_gik(s, q515));
        step!(q515 = self.r_subsentence(s, q515));
        step!(q515 = self.r_tail_terms(s, q515));
        restore_if_failed!(self, q515, sv516);
        res = q515;
        if res < 0 {
            seq_start!(self, q524 = pos, sv525);
            q524 = optional!(self, s, q524, r_tag);
            step!(q524 = self.r_KE_clause(s, q524));
            step!(q524 = self.repeat(s, q524, Self::r_free).0);
            step!(q524 = self.r_gek_sentence(s, q524));
            step!(q524 = optional!(self, s, q524, r_KEhE_elidable));
            step!(q524 = self.repeat(s, q524, Self::r_free).0);
            restore_if_failed!(self, q524, sv525);
            res = q524;
        }
        if res < 0 {
            seq_start!(self, q552 = pos, sv553);
            q552 = self.r_NA_clause(s, q552);
            step!(q552 = self.repeat(s, q552, Self::r_free).0);
            step!(q552 = self.r_gek_sentence(s, q552));
            restore_if_failed!(self, q552, sv553);
            res = q552;
        }
        self.ast_finish(134, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_tail_terms(&mut self, s: &[u8], pos: i32) -> i32 {
        let ast_mark = self.ast_begin(173, pos);
        seq_start!(self, q562 = pos, sv563);
        q562 = optional!(self, s, q562, r_terms);
        step!(q562 = optional!(self, s, q562, r_VAU_elidable));
        step!(q562 = self.repeat(s, q562, Self::r_free).0);
        restore_if_failed!(self, q562, sv563);
        let res = q562;
        self.ast_finish(173, res, ast_mark);
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_terms(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_TERMS, sid) {
                return -1;
            }
        }
        self.r_terms_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_terms_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 280);
        let ast_mark = self.ast_begin(178, pos);
        let sa584 = self.ast_checkpoint();
        let (r580, k581) = self.repeat(s, pos, Self::r_terms_1);
        if k581 < 1 {
            self.ast_restore(sa584);
        }
        let res = if k581 >= 1 { r580 } else { -1 };
        self.ast_finish(178, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_terms_1(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q585 = pos, sv586);
        q585 = self.r_terms_2(s, q585);
        if q585 >= 0 {
            let mut r589: i32 = q585;
            let sa593 = self.ast_checkpoint();
            let mut k590: i32 = 0;
            loop {
                let sv592 = self.ast_checkpoint();
                seq_start!(self, q594 = r589, sv595);
                q594 = self.r_PEhE_clause(s, q594);
                step!(q594 = self.repeat(s, q594, Self::r_free).0);
                step!(q594 = self.r_joik_jek(s, q594));
                step!(q594 = self.r_terms_2(s, q594));
                restore_if_failed!(self, q594, sv595);
                let n591 = q594;
                if n591 < 0 || n591 == r589 {
                    self.ast_restore(sv592);
                    break;
                }
                r589 = n591;
                k590 += 1;
            }
            q585 = r589;
        }
        restore_if_failed!(self, q585, sv586);
        let res = q585;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_terms_2(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q605 = pos, sv606);
        q605 = self.r_term(s, q605);
        if q605 >= 0 {
            let mut r609: i32 = q605;
            let sa613 = self.ast_checkpoint();
            let mut k610: i32 = 0;
            loop {
                let sv612 = self.ast_checkpoint();
                seq_start!(self, q614 = r609, sv615);
                q614 = self.r_CEhE_clause(s, q614);
                step!(q614 = self.repeat(s, q614, Self::r_free).0);
                step!(q614 = self.r_term(s, q614));
                restore_if_failed!(self, q614, sv615);
                let n611 = q614;
                if n611 < 0 || n611 == r609 {
                    self.ast_restore(sv612);
                    break;
                }
                r609 = n611;
                k610 += 1;
            }
            q605 = r609;
        }
        restore_if_failed!(self, q605, sv606);
        let res = q605;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_term(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_TERM, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_term_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_term_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 278);
        let ast_mark = self.ast_begin(177, pos);
        let res = self.r_term_1(s, pos);
        self.ast_finish(177, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_term_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv625 = self.ast_checkpoint();
        let a624 = self.r_sumti(s, pos);
        restore_if_failed!(self, a624, sv625);
        res = a624;
        if res < 0 {
            seq_start!(self, q628 = pos, sv629);
            q628 = self.not_ahead(s, q628, Self::r_gek);
            if q628 >= 0 {
                let mut t634: i32 = -1;
                let sv636 = self.ast_checkpoint();
                let a635 = self.r_tag(s, q628);
                restore_if_failed!(self, a635, sv636);
                t634 = a635;
                if t634 < 0 {
                    seq_start!(self, q639 = q628, sv640);
                    q639 = self.r_FA_clause(s, q639);
                    step!(q639 = self.repeat(s, q639, Self::r_free).0);
                    restore_if_failed!(self, q639, sv640);
                    t634 = q639;
                }
                q628 = t634;
            }
            if q628 >= 0 {
                let mut t648: i32 = -1;
                let sv650 = self.ast_checkpoint();
                let a649 = self.r_sumti(s, q628);
                restore_if_failed!(self, a649, sv650);
                t648 = a649;
                if t648 < 0 {
                    seq_start!(self, q653 = q628, sv654);
                    q653 = optional!(self, s, q653, r_KU_elidable);
                    step!(q653 = self.repeat(s, q653, Self::r_free).0);
                    restore_if_failed!(self, q653, sv654);
                    t648 = q653;
                }
                q628 = t648;
            }
            restore_if_failed!(self, q628, sv629);
            res = q628;
        }
        if res < 0 {
            let sv667 = self.ast_checkpoint();
            let a666 = self.r_termset(s, pos);
            restore_if_failed!(self, a666, sv667);
            res = a666;
        }
        if res < 0 {
            seq_start!(self, q670 = pos, sv671);
            q670 = self.r_NA_clause(s, q670);
            step!(q670 = self.r_KU_clause(s, q670));
            step!(q670 = self.repeat(s, q670, Self::r_free).0);
            restore_if_failed!(self, q670, sv671);
            res = q670;
        }
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_termset(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 82 {
            return -1;
        }
        self.r_termset_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_termset_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 283);
        let ast_mark = self.ast_begin(179, pos);
        let mut res: i32 = -1;
        seq_start!(self, q682 = pos, sv683);
        q682 = self.r_NUhI_clause(s, q682);
        step!(q682 = self.repeat(s, q682, Self::r_free).0);
        step!(q682 = self.r_gek(s, q682));
        step!(q682 = self.r_terms(s, q682));
        step!(q682 = optional!(self, s, q682, r_NUhU_elidable));
        step!(q682 = self.repeat(s, q682, Self::r_free).0);
        step!(q682 = self.r_gik(s, q682));
        step!(q682 = self.r_terms(s, q682));
        step!(q682 = optional!(self, s, q682, r_NUhU_elidable));
        step!(q682 = self.repeat(s, q682, Self::r_free).0);
        restore_if_failed!(self, q682, sv683);
        res = q682;
        if res < 0 {
            seq_start!(self, q719 = pos, sv720);
            q719 = self.r_NUhI_clause(s, q719);
            step!(q719 = self.repeat(s, q719, Self::r_free).0);
            step!(q719 = self.r_terms(s, q719));
            step!(q719 = optional!(self, s, q719, r_NUhU_elidable));
            step!(q719 = self.repeat(s, q719, Self::r_free).0);
            restore_if_failed!(self, q719, sv720);
            res = q719;
        }
        self.ast_finish(179, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_sumti(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SUMTI, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_sumti_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_sumti_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 262);
        let ast_mark = self.ast_begin(169, pos);
        seq_start!(self, q740 = pos, sv741);
        q740 = self.r_sumti_1(s, q740);
        if q740 >= 0 {
            let mut r744: i32 = q740;
            seq_start!(self, q748 = r744, sv749);
            q748 = self.r_VUhO_clause(s, q748);
            step!(q748 = self.repeat(s, q748, Self::r_free).0);
            step!(q748 = self.r_relative_clauses(s, q748));
            restore_if_failed!(self, q748, sv749);
            let n746 = q748;
            q740 = if n746 >= 0 { n746 } else { r744 };
        }
        restore_if_failed!(self, q740, sv741);
        let res = q740;
        self.ast_finish(169, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_sumti_1(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q758 = pos, sv759);
        q758 = self.r_sumti_2(s, q758);
        if q758 >= 0 {
            let mut r762: i32 = q758;
            seq_start!(self, q766 = r762, sv767);
            q766 = self.r_joik_ek(s, q766);
            step!(q766 = optional!(self, s, q766, r_stag));
            step!(q766 = self.r_KE_clause(s, q766));
            step!(q766 = self.repeat(s, q766, Self::r_free).0);
            step!(q766 = self.r_sumti(s, q766));
            step!(q766 = optional!(self, s, q766, r_KEhE_elidable));
            step!(q766 = self.repeat(s, q766, Self::r_free).0);
            restore_if_failed!(self, q766, sv767);
            let n764 = q766;
            q758 = if n764 >= 0 { n764 } else { r762 };
        }
        restore_if_failed!(self, q758, sv759);
        let res = q758;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_sumti_2(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q793 = pos, sv794);
        q793 = self.r_sumti_3(s, q793);
        if q793 >= 0 {
            let mut r797: i32 = q793;
            let sa801 = self.ast_checkpoint();
            let mut k798: i32 = 0;
            loop {
                let sv800 = self.ast_checkpoint();
                seq_start!(self, q802 = r797, sv803);
                q802 = self.r_joik_ek(s, q802);
                step!(q802 = self.r_sumti_3(s, q802));
                restore_if_failed!(self, q802, sv803);
                let n799 = q802;
                if n799 < 0 || n799 == r797 {
                    self.ast_restore(sv800);
                    break;
                }
                r797 = n799;
                k798 += 1;
            }
            q793 = r797;
        }
        restore_if_failed!(self, q793, sv794);
        let res = q793;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_sumti_3(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SUMTI_3, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_sumti_3_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_sumti_3_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q806 = pos, sv807);
        q806 = self.r_sumti_4(s, q806);
        if q806 >= 0 {
            let mut r810: i32 = q806;
            seq_start!(self, q814 = r810, sv815);
            q814 = self.r_joik_ek(s, q814);
            step!(q814 = optional!(self, s, q814, r_stag));
            step!(q814 = self.r_BO_clause(s, q814));
            step!(q814 = self.repeat(s, q814, Self::r_free).0);
            step!(q814 = self.r_sumti_3(s, q814));
            restore_if_failed!(self, q814, sv815);
            let n812 = q814;
            q806 = if n812 >= 0 { n812 } else { r810 };
        }
        restore_if_failed!(self, q806, sv807);
        let res = q806;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_sumti_4(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SUMTI_4, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_sumti_4_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_sumti_4_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv831 = self.ast_checkpoint();
        let a830 = self.r_sumti_5(s, pos);
        restore_if_failed!(self, a830, sv831);
        res = a830;
        if res < 0 {
            seq_start!(self, q834 = pos, sv835);
            q834 = self.r_gek(s, q834);
            step!(q834 = self.r_sumti(s, q834));
            step!(q834 = self.r_gik(s, q834));
            step!(q834 = self.r_sumti_4(s, q834));
            restore_if_failed!(self, q834, sv835);
            res = q834;
        }
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_sumti_5(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        seq_start!(self, q842 = pos, sv843);
        q842 = optional!(self, s, q842, r_quantifier);
        step!(q842 = self.r_sumti_6(s, q842));
        step!(q842 = optional!(self, s, q842, r_relative_clauses));
        restore_if_failed!(self, q842, sv843);
        res = q842;
        if res < 0 {
            seq_start!(self, q857 = pos, sv858);
            q857 = self.r_quantifier(s, q857);
            step!(q857 = self.r_selbri(s, q857));
            step!(q857 = optional!(self, s, q857, r_KU_elidable));
            step!(q857 = self.repeat(s, q857, Self::r_free).0);
            step!(q857 = optional!(self, s, q857, r_relative_clauses));
            restore_if_failed!(self, q857, sv858);
            res = q857;
        }
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_sumti_6(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SUMTI_6, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_sumti_6_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_sumti_6_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 268);
        let ast_mark = self.ast_begin(170, pos);
        let mut res: i32 = -1;
        seq_start!(self, q879 = pos, sv880);
        q879 = self.r_ZO_clause(s, q879);
        step!(q879 = self.repeat(s, q879, Self::r_free).0);
        restore_if_failed!(self, q879, sv880);
        res = q879;
        if res < 0 {
            seq_start!(self, q890 = pos, sv891);
            q890 = self.r_ZOI_clause(s, q890);
            step!(q890 = self.repeat(s, q890, Self::r_free).0);
            restore_if_failed!(self, q890, sv891);
            res = q890;
        }
        if res < 0 {
            seq_start!(self, q901 = pos, sv902);
            q901 = self.r_LOhU_clause(s, q901);
            step!(q901 = self.repeat(s, q901, Self::r_free).0);
            restore_if_failed!(self, q901, sv902);
            res = q901;
        }
        if res < 0 {
            seq_start!(self, q912 = pos, sv913);
            q912 = self.r_lerfu_string(s, q912);
            step!(q912 = self.not_ahead(s, q912, Self::r_MOI_clause));
            step!(q912 = optional!(self, s, q912, r_BOI_elidable));
            step!(q912 = self.repeat(s, q912, Self::r_free).0);
            restore_if_failed!(self, q912, sv913);
            res = q912;
        }
        if res < 0 {
            seq_start!(self, q932 = pos, sv933);
            q932 = self.r_LU_clause(s, q932);
            step!(q932 = self.r_text(s, q932));
            step!(q932 = optional!(self, s, q932, r_LIhU_elidable));
            step!(q932 = self.repeat(s, q932, Self::r_free).0);
            restore_if_failed!(self, q932, sv933);
            res = q932;
        }
        if res < 0 {
            seq_start!(self, q949 = pos, sv950);
            let mut t951: i32 = -1;
            seq_start!(self, q954 = q949, sv955);
            q954 = self.r_LAhE_clause(s, q954);
            step!(q954 = self.repeat(s, q954, Self::r_free).0);
            restore_if_failed!(self, q954, sv955);
            t951 = q954;
            if t951 < 0 {
                seq_start!(self, q965 = q949, sv966);
                q965 = self.r_NAhE_clause(s, q965);
                step!(q965 = self.r_BO_clause(s, q965));
                step!(q965 = self.repeat(s, q965, Self::r_free).0);
                restore_if_failed!(self, q965, sv966);
                t951 = q965;
            }
            q949 = t951;
            step!(q949 = optional!(self, s, q949, r_relative_clauses));
            step!(q949 = self.r_sumti(s, q949));
            step!(q949 = optional!(self, s, q949, r_LUhU_elidable));
            step!(q949 = self.repeat(s, q949, Self::r_free).0);
            restore_if_failed!(self, q949, sv950);
            res = q949;
        }
        if res < 0 {
            seq_start!(self, q994 = pos, sv995);
            q994 = self.r_KOhA_clause(s, q994);
            step!(q994 = self.repeat(s, q994, Self::r_free).0);
            restore_if_failed!(self, q994, sv995);
            res = q994;
        }
        if res < 0 {
            seq_start!(self, q1005 = pos, sv1006);
            q1005 = self.r_LA_clause(s, q1005);
            step!(q1005 = self.repeat(s, q1005, Self::r_free).0);
            step!(q1005 = optional!(self, s, q1005, r_relative_clauses));
            if q1005 >= 0 {
                let sa1024 = self.ast_checkpoint();
                let (r1020, k1021) = self.repeat(s, q1005, Self::r_CMENE_clause);
                if k1021 < 1 {
                    self.ast_restore(sa1024);
                }
                q1005 = if k1021 >= 1 { r1020 } else { -1 };
            }
            step!(q1005 = self.repeat(s, q1005, Self::r_free).0);
            restore_if_failed!(self, q1005, sv1006);
            res = q1005;
        }
        if res < 0 {
            seq_start!(self, q1033 = pos, sv1034);
            let mut t1035: i32 = -1;
            let sv1037 = self.ast_checkpoint();
            let a1036 = self.r_LA_clause(s, q1033);
            restore_if_failed!(self, a1036, sv1037);
            t1035 = a1036;
            if t1035 < 0 {
                let sv1039 = self.ast_checkpoint();
                let a1038 = self.r_LE_clause(s, q1033);
                restore_if_failed!(self, a1038, sv1039);
                t1035 = a1038;
            }
            q1033 = t1035;
            step!(q1033 = self.repeat(s, q1033, Self::r_free).0);
            step!(q1033 = self.r_sumti_tail(s, q1033));
            step!(q1033 = optional!(self, s, q1033, r_KU_elidable));
            step!(q1033 = self.repeat(s, q1033, Self::r_free).0);
            restore_if_failed!(self, q1033, sv1034);
            res = q1033;
        }
        if res < 0 {
            seq_start!(self, q1060 = pos, sv1061);
            q1060 = self.r_LI_clause(s, q1060);
            step!(q1060 = self.repeat(s, q1060, Self::r_free).0);
            step!(q1060 = self.r_mex(s, q1060));
            step!(q1060 = optional!(self, s, q1060, r_LOhO_elidable));
            step!(q1060 = self.repeat(s, q1060, Self::r_free).0);
            restore_if_failed!(self, q1060, sv1061);
            res = q1060;
        }
        self.ast_finish(170, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sumti_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 269);
        let ast_mark = self.ast_begin(171, pos);
        let mut res: i32 = -1;
        seq_start!(self, q1083 = pos, sv1084);
        let mut r1086: i32 = q1083;
        let sv1089 = self.ast_checkpoint();
        seq_start!(self, q1090 = r1086, sv1091);
        q1090 = self.r_sumti_6(s, q1090);
        step!(q1090 = optional!(self, s, q1090, r_relative_clauses));
        restore_if_failed!(self, q1090, sv1091);
        let n1088 = q1090;
        restore_if_failed!(self, n1088, sv1089);
        q1083 = if n1088 >= 0 { n1088 } else { r1086 };
        step!(q1083 = self.r_sumti_tail_1(s, q1083));
        restore_if_failed!(self, q1083, sv1084);
        res = q1083;
        if res < 0 {
            seq_start!(self, q1101 = pos, sv1102);
            q1101 = self.r_relative_clauses(s, q1101);
            step!(q1101 = self.r_sumti_tail_1(s, q1101));
            restore_if_failed!(self, q1101, sv1102);
            res = q1101;
        }
        self.ast_finish(171, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_sumti_tail_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        seq_start!(self, q1107 = pos, sv1108);
        q1107 = self.r_selbri(s, q1107);
        step!(q1107 = optional!(self, s, q1107, r_relative_clauses));
        restore_if_failed!(self, q1107, sv1108);
        res = q1107;
        if res < 0 {
            seq_start!(self, q1117 = pos, sv1118);
            q1117 = self.r_quantifier(s, q1117);
            step!(q1117 = self.r_selbri(s, q1117));
            step!(q1117 = optional!(self, s, q1117, r_relative_clauses));
            restore_if_failed!(self, q1117, sv1118);
            res = q1117;
        }
        if res < 0 {
            seq_start!(self, q1128 = pos, sv1129);
            q1128 = self.r_quantifier(s, q1128);
            step!(q1128 = self.r_sumti(s, q1128));
            restore_if_failed!(self, q1128, sv1129);
            res = q1128;
        }
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_relative_clauses(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_RELATIVE_CLAUSES, sid) {
                return -1;
            }
        }
        self.r_relative_clauses_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_relative_clauses_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 222);
        let ast_mark = self.ast_begin(158, pos);
        seq_start!(self, q1132 = pos, sv1133);
        q1132 = self.r_relative_clause(s, q1132);
        if q1132 >= 0 {
            let mut r1136: i32 = q1132;
            let sa1140 = self.ast_checkpoint();
            let mut k1137: i32 = 0;
            loop {
                let sv1139 = self.ast_checkpoint();
                seq_start!(self, q1141 = r1136, sv1142);
                q1141 = self.r_ZIhE_clause(s, q1141);
                step!(q1141 = self.repeat(s, q1141, Self::r_free).0);
                step!(q1141 = self.r_relative_clause(s, q1141));
                restore_if_failed!(self, q1141, sv1142);
                let n1138 = q1141;
                if n1138 < 0 || n1138 == r1136 {
                    self.ast_restore(sv1139);
                    break;
                }
                r1136 = n1138;
                k1137 += 1;
            }
            q1132 = r1136;
        }
        restore_if_failed!(self, q1132, sv1133);
        let res = q1132;
        self.ast_finish(158, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_relative_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_RELATIVE_CLAUSE, sid) {
                return -1;
            }
        }
        self.r_relative_clause_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_relative_clause_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 221);
        let ast_mark = self.ast_begin(157, pos);
        let mut res: i32 = -1;
        seq_start!(self, q1153 = pos, sv1154);
        q1153 = self.r_GOI_clause(s, q1153);
        step!(q1153 = self.repeat(s, q1153, Self::r_free).0);
        step!(q1153 = self.r_term(s, q1153));
        step!(q1153 = optional!(self, s, q1153, r_GEhU_elidable));
        step!(q1153 = self.repeat(s, q1153, Self::r_free).0);
        restore_if_failed!(self, q1153, sv1154);
        res = q1153;
        if res < 0 {
            seq_start!(self, q1176 = pos, sv1177);
            q1176 = self.r_NOI_clause(s, q1176);
            step!(q1176 = self.repeat(s, q1176, Self::r_free).0);
            step!(q1176 = self.r_subsentence(s, q1176));
            step!(q1176 = optional!(self, s, q1176, r_KUhO_elidable));
            step!(q1176 = self.repeat(s, q1176, Self::r_free).0);
            restore_if_failed!(self, q1176, sv1177);
            res = q1176;
        }
        self.ast_finish(157, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_selbri(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SELBRI, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_selbri_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_selbri_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 227);
        let ast_mark = self.ast_begin(161, pos);
        seq_start!(self, q1197 = pos, sv1198);
        q1197 = optional!(self, s, q1197, r_tag);
        step!(q1197 = self.r_selbri_1(s, q1197));
        restore_if_failed!(self, q1197, sv1198);
        let res = q1197;
        self.ast_finish(161, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_selbri_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv1206 = self.ast_checkpoint();
        let a1205 = self.r_selbri_2(s, pos);
        restore_if_failed!(self, a1205, sv1206);
        res = a1205;
        if res < 0 {
            seq_start!(self, q1209 = pos, sv1210);
            q1209 = self.r_NA_clause(s, q1209);
            step!(q1209 = self.repeat(s, q1209, Self::r_free).0);
            step!(q1209 = self.r_selbri(s, q1209));
            restore_if_failed!(self, q1209, sv1210);
            res = q1209;
        }
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_selbri_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SELBRI_2, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_selbri_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_selbri_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q1219 = pos, sv1220);
        q1219 = self.r_selbri_3(s, q1219);
        if q1219 >= 0 {
            let mut r1223: i32 = q1219;
            seq_start!(self, q1227 = r1223, sv1228);
            q1227 = self.r_CO_clause(s, q1227);
            step!(q1227 = self.repeat(s, q1227, Self::r_free).0);
            step!(q1227 = self.r_selbri_2(s, q1227));
            restore_if_failed!(self, q1227, sv1228);
            let n1225 = q1227;
            q1219 = if n1225 >= 0 { n1225 } else { r1223 };
        }
        restore_if_failed!(self, q1219, sv1220);
        let res = q1219;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_selbri_3(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SELBRI_3, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_selbri_3_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_selbri_3_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let sa1241 = self.ast_checkpoint();
        let (r1237, k1238) = self.repeat(s, pos, Self::r_selbri_4);
        if k1238 < 1 {
            self.ast_restore(sa1241);
        }
        let res = if k1238 >= 1 { r1237 } else { -1 };
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_selbri_4(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q1242 = pos, sv1243);
        q1242 = self.r_selbri_5(s, q1242);
        if q1242 >= 0 {
            let mut r1246: i32 = q1242;
            let sa1250 = self.ast_checkpoint();
            let mut k1247: i32 = 0;
            loop {
                let sv1249 = self.ast_checkpoint();
                let mut n1248: i32 = -1;
                seq_start!(self, q1253 = r1246, sv1254);
                q1253 = self.r_joik_jek(s, q1253);
                step!(q1253 = self.r_selbri_5(s, q1253));
                restore_if_failed!(self, q1253, sv1254);
                n1248 = q1253;
                if n1248 < 0 {
                    seq_start!(self, q1259 = r1246, sv1260);
                    q1259 = self.r_joik(s, q1259);
                    step!(q1259 = optional!(self, s, q1259, r_stag));
                    step!(q1259 = self.r_KE_clause(s, q1259));
                    step!(q1259 = self.repeat(s, q1259, Self::r_free).0);
                    step!(q1259 = self.r_selbri_3(s, q1259));
                    step!(q1259 = optional!(self, s, q1259, r_KEhE_elidable));
                    step!(q1259 = self.repeat(s, q1259, Self::r_free).0);
                    restore_if_failed!(self, q1259, sv1260);
                    n1248 = q1259;
                }
                if n1248 < 0 || n1248 == r1246 {
                    self.ast_restore(sv1249);
                    break;
                }
                r1246 = n1248;
                k1247 += 1;
            }
            q1242 = r1246;
        }
        restore_if_failed!(self, q1242, sv1243);
        let res = q1242;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_selbri_5(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SELBRI_5, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_selbri_5_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_selbri_5_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q1286 = pos, sv1287);
        q1286 = self.r_selbri_6(s, q1286);
        if q1286 >= 0 {
            let mut r1290: i32 = q1286;
            seq_start!(self, q1294 = r1290, sv1295);
            let mut t1296: i32 = -1;
            let sv1298 = self.ast_checkpoint();
            let a1297 = self.r_jek(s, q1294);
            restore_if_failed!(self, a1297, sv1298);
            t1296 = a1297;
            if t1296 < 0 {
                let sv1300 = self.ast_checkpoint();
                let a1299 = self.r_joik(s, q1294);
                restore_if_failed!(self, a1299, sv1300);
                t1296 = a1299;
            }
            q1294 = t1296;
            step!(q1294 = optional!(self, s, q1294, r_stag));
            step!(q1294 = self.r_BO_clause(s, q1294));
            step!(q1294 = self.repeat(s, q1294, Self::r_free).0);
            step!(q1294 = self.r_selbri_5(s, q1294));
            restore_if_failed!(self, q1294, sv1295);
            let n1292 = q1294;
            q1286 = if n1292 >= 0 { n1292 } else { r1290 };
        }
        restore_if_failed!(self, q1286, sv1287);
        let res = q1286;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_selbri_6(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SELBRI_6, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_selbri_6_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    #[inline]
    pub(crate) fn r_selbri_6_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        seq_start!(self, q1316 = pos, sv1317);
        q1316 = self.r_tanru_unit(s, q1316);
        if q1316 >= 0 {
            let mut r1320: i32 = q1316;
            seq_start!(self, q1324 = r1320, sv1325);
            q1324 = self.r_BO_clause(s, q1324);
            step!(q1324 = self.repeat(s, q1324, Self::r_free).0);
            step!(q1324 = self.r_selbri_6(s, q1324));
            restore_if_failed!(self, q1324, sv1325);
            let n1322 = q1324;
            q1316 = if n1322 >= 0 { n1322 } else { r1320 };
        }
        restore_if_failed!(self, q1316, sv1317);
        res = q1316;
        if res < 0 {
            seq_start!(self, q1336 = pos, sv1337);
            q1336 = optional!(self, s, q1336, r_NAhE_clause);
            step!(q1336 = self.repeat(s, q1336, Self::r_free).0);
            step!(q1336 = self.r_guhek(s, q1336));
            step!(q1336 = self.r_selbri(s, q1336));
            step!(q1336 = self.r_gik(s, q1336));
            step!(q1336 = self.r_selbri_6(s, q1336));
            restore_if_failed!(self, q1336, sv1337);
            res = q1336;
        }
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_tanru_unit(&mut self, s: &[u8], pos: i32) -> i32 {
        let ast_mark = self.ast_begin(174, pos);
        seq_start!(self, q1353 = pos, sv1354);
        q1353 = self.r_tanru_unit_1(s, q1353);
        if q1353 >= 0 {
            let mut r1357: i32 = q1353;
            let sa1361 = self.ast_checkpoint();
            let mut k1358: i32 = 0;
            loop {
                let sv1360 = self.ast_checkpoint();
                seq_start!(self, q1362 = r1357, sv1363);
                q1362 = self.r_CEI_clause(s, q1362);
                step!(q1362 = self.repeat(s, q1362, Self::r_free).0);
                step!(q1362 = self.r_tanru_unit_1(s, q1362));
                restore_if_failed!(self, q1362, sv1363);
                let n1359 = q1362;
                if n1359 < 0 || n1359 == r1357 {
                    self.ast_restore(sv1360);
                    break;
                }
                r1357 = n1359;
                k1358 += 1;
            }
            q1353 = r1357;
        }
        restore_if_failed!(self, q1353, sv1354);
        let res = q1353;
        self.ast_finish(174, res, ast_mark);
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_tanru_unit_1(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q1372 = pos, sv1373);
        q1372 = self.r_tanru_unit_2(s, q1372);
        step!(q1372 = optional!(self, s, q1372, r_linkargs));
        restore_if_failed!(self, q1372, sv1373);
        let res = q1372;
        self.note_max_pos(res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_tanru_unit_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_TANRU_UNIT_2, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_tanru_unit_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_tanru_unit_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 276);
        let ast_mark = self.ast_begin(175, pos);
        let mut res: i32 = -1;
        seq_start!(self, q1382 = pos, sv1383);
        q1382 = self.r_GOhA_clause(s, q1382);
        step!(q1382 = optional!(self, s, q1382, r_RAhO_clause));
        step!(q1382 = self.repeat(s, q1382, Self::r_free).0);
        restore_if_failed!(self, q1382, sv1383);
        res = q1382;
        if res < 0 {
            seq_start!(self, q1398 = pos, sv1399);
            q1398 = self.r_BRIVLA_clause(s, q1398);
            step!(q1398 = self.repeat(s, q1398, Self::r_free).0);
            restore_if_failed!(self, q1398, sv1399);
            res = q1398;
        }
        if res < 0 {
            seq_start!(self, q1409 = pos, sv1410);
            q1409 = self.r_KE_clause(s, q1409);
            step!(q1409 = self.repeat(s, q1409, Self::r_free).0);
            step!(q1409 = self.r_selbri_3(s, q1409));
            step!(q1409 = optional!(self, s, q1409, r_KEhE_elidable));
            step!(q1409 = self.repeat(s, q1409, Self::r_free).0);
            restore_if_failed!(self, q1409, sv1410);
            res = q1409;
        }
        if res < 0 {
            seq_start!(self, q1432 = pos, sv1433);
            q1432 = self.r_ME_clause(s, q1432);
            step!(q1432 = self.repeat(s, q1432, Self::r_free).0);
            if q1432 >= 0 {
                let mut t1441: i32 = -1;
                let sv1443 = self.ast_checkpoint();
                let a1442 = self.r_sumti(s, q1432);
                restore_if_failed!(self, a1442, sv1443);
                t1441 = a1442;
                if t1441 < 0 {
                    let sv1445 = self.ast_checkpoint();
                    let a1444 = self.r_lerfu_string(s, q1432);
                    restore_if_failed!(self, a1444, sv1445);
                    t1441 = a1444;
                }
                q1432 = t1441;
            }
            step!(q1432 = optional!(self, s, q1432, r_MEhU_elidable));
            step!(q1432 = self.repeat(s, q1432, Self::r_free).0);
            step!(q1432 = optional!(self, s, q1432, r_MOI_clause));
            step!(q1432 = self.repeat(s, q1432, Self::r_free).0);
            restore_if_failed!(self, q1432, sv1433);
            res = q1432;
        }
        if res < 0 {
            seq_start!(self, q1470 = pos, sv1471);
            let mut t1472: i32 = -1;
            let sv1474 = self.ast_checkpoint();
            let a1473 = self.r_number(s, q1470);
            restore_if_failed!(self, a1473, sv1474);
            t1472 = a1473;
            if t1472 < 0 {
                let sv1476 = self.ast_checkpoint();
                let a1475 = self.r_lerfu_string(s, q1470);
                restore_if_failed!(self, a1475, sv1476);
                t1472 = a1475;
            }
            q1470 = t1472;
            step!(q1470 = self.r_MOI_clause(s, q1470));
            step!(q1470 = self.repeat(s, q1470, Self::r_free).0);
            restore_if_failed!(self, q1470, sv1471);
            res = q1470;
        }
        if res < 0 {
            seq_start!(self, q1486 = pos, sv1487);
            q1486 = self.r_NUhA_clause(s, q1486);
            step!(q1486 = self.repeat(s, q1486, Self::r_free).0);
            step!(q1486 = self.r_mex_operator(s, q1486));
            restore_if_failed!(self, q1486, sv1487);
            res = q1486;
        }
        if res < 0 {
            seq_start!(self, q1498 = pos, sv1499);
            q1498 = self.r_SE_clause(s, q1498);
            step!(q1498 = self.repeat(s, q1498, Self::r_free).0);
            step!(q1498 = self.r_tanru_unit_2(s, q1498));
            restore_if_failed!(self, q1498, sv1499);
            res = q1498;
        }
        if res < 0 {
            seq_start!(self, q1510 = pos, sv1511);
            q1510 = self.r_JAI_clause(s, q1510);
            step!(q1510 = self.repeat(s, q1510, Self::r_free).0);
            step!(q1510 = optional!(self, s, q1510, r_tag));
            step!(q1510 = self.r_tanru_unit_2(s, q1510));
            restore_if_failed!(self, q1510, sv1511);
            res = q1510;
        }
        if res < 0 {
            seq_start!(self, q1527 = pos, sv1528);
            q1527 = self.r_NAhE_clause(s, q1527);
            step!(q1527 = self.repeat(s, q1527, Self::r_free).0);
            step!(q1527 = self.r_tanru_unit_2(s, q1527));
            restore_if_failed!(self, q1527, sv1528);
            res = q1527;
        }
        if res < 0 {
            seq_start!(self, q1539 = pos, sv1540);
            q1539 = self.r_NU_clause(s, q1539);
            step!(q1539 = optional!(self, s, q1539, r_NAI_clause));
            step!(q1539 = self.repeat(s, q1539, Self::r_free).0);
            if q1539 >= 0 {
                let mut r1554: i32 = q1539;
                let sa1558 = self.ast_checkpoint();
                let mut k1555: i32 = 0;
                loop {
                    let sv1557 = self.ast_checkpoint();
                    seq_start!(self, q1559 = r1554, sv1560);
                    q1559 = self.r_joik_jek(s, q1559);
                    step!(q1559 = self.r_NU_clause(s, q1559));
                    step!(q1559 = optional!(self, s, q1559, r_NAI_clause));
                    step!(q1559 = self.repeat(s, q1559, Self::r_free).0);
                    restore_if_failed!(self, q1559, sv1560);
                    let n1556 = q1559;
                    if n1556 < 0 || n1556 == r1554 {
                        self.ast_restore(sv1557);
                        break;
                    }
                    r1554 = n1556;
                    k1555 += 1;
                }
                q1539 = r1554;
            }
            step!(q1539 = self.r_subsentence(s, q1539));
            step!(q1539 = optional!(self, s, q1539, r_KEI_elidable));
            step!(q1539 = self.repeat(s, q1539, Self::r_free).0);
            restore_if_failed!(self, q1539, sv1540);
            res = q1539;
        }
        self.ast_finish(175, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_linkargs(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 4 {
            return -1;
        }
        self.r_linkargs_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_linkargs_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 191);
        let ast_mark = self.ast_begin(145, pos);
        seq_start!(self, q1586 = pos, sv1587);
        q1586 = self.r_BE_clause(s, q1586);
        step!(q1586 = self.repeat(s, q1586, Self::r_free).0);
        step!(q1586 = self.r_term(s, q1586));
        step!(q1586 = optional!(self, s, q1586, r_links));
        step!(q1586 = optional!(self, s, q1586, r_BEhO_elidable));
        step!(q1586 = self.repeat(s, q1586, Self::r_free).0);
        restore_if_failed!(self, q1586, sv1587);
        let res = q1586;
        self.ast_finish(145, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_links(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 5 {
            return -1;
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_links_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_links_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 192);
        let ast_mark = self.ast_begin(146, pos);
        seq_start!(self, q1612 = pos, sv1613);
        q1612 = self.r_BEI_clause(s, q1612);
        step!(q1612 = self.repeat(s, q1612, Self::r_free).0);
        step!(q1612 = self.r_term(s, q1612));
        step!(q1612 = optional!(self, s, q1612, r_links));
        restore_if_failed!(self, q1612, sv1613);
        let res = q1612;
        self.ast_finish(146, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_quantifier(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_QUANTIFIER, sid) {
                return -1;
            }
        }
        self.r_quantifier_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_quantifier_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 218);
        let ast_mark = self.ast_begin(156, pos);
        let mut res: i32 = -1;
        seq_start!(self, q1629 = pos, sv1630);
        q1629 = self.r_number(s, q1629);
        step!(q1629 = self.not_ahead(s, q1629, Self::r_MOI_clause));
        step!(q1629 = optional!(self, s, q1629, r_BOI_elidable));
        step!(q1629 = self.repeat(s, q1629, Self::r_free).0);
        restore_if_failed!(self, q1629, sv1630);
        res = q1629;
        if res < 0 {
            seq_start!(self, q1649 = pos, sv1650);
            q1649 = self.r_VEI_clause(s, q1649);
            step!(q1649 = self.repeat(s, q1649, Self::r_free).0);
            step!(q1649 = self.r_mex(s, q1649));
            step!(q1649 = optional!(self, s, q1649, r_VEhO_elidable));
            step!(q1649 = self.repeat(s, q1649, Self::r_free).0);
            restore_if_failed!(self, q1649, sv1650);
            res = q1649;
        }
        self.ast_finish(156, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_mex(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_MEX, sid) {
                return -1;
            }
        }
        self.r_mex_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_mex_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 197);
        let ast_mark = self.ast_begin(148, pos);
        let mut res: i32 = -1;
        seq_start!(self, q1672 = pos, sv1673);
        q1672 = self.r_mex_1(s, q1672);
        if q1672 >= 0 {
            let mut r1676: i32 = q1672;
            let sa1680 = self.ast_checkpoint();
            let mut k1677: i32 = 0;
            loop {
                let sv1679 = self.ast_checkpoint();
                seq_start!(self, q1681 = r1676, sv1682);
                q1681 = self.r_operator(s, q1681);
                step!(q1681 = self.r_mex_1(s, q1681));
                restore_if_failed!(self, q1681, sv1682);
                let n1678 = q1681;
                if n1678 < 0 || n1678 == r1676 {
                    self.ast_restore(sv1679);
                    break;
                }
                r1676 = n1678;
                k1677 += 1;
            }
            q1672 = r1676;
        }
        restore_if_failed!(self, q1672, sv1673);
        res = q1672;
        if res < 0 {
            let sv1686 = self.ast_checkpoint();
            let a1685 = self.r_rp_clause(s, pos);
            restore_if_failed!(self, a1685, sv1686);
            res = a1685;
        }
        self.ast_finish(148, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_mex_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_MEX_1, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_mex_1_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_mex_1_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 198);
        seq_start!(self, q1687 = pos, sv1688);
        q1687 = self.r_mex_2(s, q1687);
        if q1687 >= 0 {
            let mut r1691: i32 = q1687;
            seq_start!(self, q1695 = r1691, sv1696);
            q1695 = self.r_BIhE_clause(s, q1695);
            step!(q1695 = self.repeat(s, q1695, Self::r_free).0);
            step!(q1695 = self.r_operator(s, q1695));
            step!(q1695 = self.r_mex_1(s, q1695));
            restore_if_failed!(self, q1695, sv1696);
            let n1693 = q1695;
            q1687 = if n1693 >= 0 { n1693 } else { r1691 };
        }
        restore_if_failed!(self, q1687, sv1688);
        let res = q1687;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_mex_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_MEX_2, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_mex_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_mex_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 199);
        let mut res: i32 = -1;
        let sv1707 = self.ast_checkpoint();
        let a1706 = self.r_operand(s, pos);
        restore_if_failed!(self, a1706, sv1707);
        res = a1706;
        if res < 0 {
            seq_start!(self, q1710 = pos, sv1711);
            q1710 = optional!(self, s, q1710, r_PEhO_clause);
            step!(q1710 = self.repeat(s, q1710, Self::r_free).0);
            step!(q1710 = self.r_operator(s, q1710));
            if q1710 >= 0 {
                let sa1729 = self.ast_checkpoint();
                let (r1725, k1726) = self.repeat(s, q1710, Self::r_mex_2);
                if k1726 < 1 {
                    self.ast_restore(sa1729);
                }
                q1710 = if k1726 >= 1 { r1725 } else { -1 };
            }
            step!(q1710 = optional!(self, s, q1710, r_KUhE_elidable));
            step!(q1710 = self.repeat(s, q1710, Self::r_free).0);
            restore_if_failed!(self, q1710, sv1711);
            res = q1710;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_rp_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 31 {
            return -1;
        }
        self.r_rp_clause_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_rp_clause_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 223);
        let ast_mark = self.ast_begin(159, pos);
        seq_start!(self, q1741 = pos, sv1742);
        q1741 = self.r_FUhA_clause(s, q1741);
        step!(q1741 = self.repeat(s, q1741, Self::r_free).0);
        step!(q1741 = self.r_rp_expression(s, q1741));
        restore_if_failed!(self, q1741, sv1742);
        let res = q1741;
        self.ast_finish(159, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_rp_expression(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_RP_EXPRESSION, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_rp_expression_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_rp_expression_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 224);
        seq_start!(self, q1751 = pos, sv1752);
        q1751 = self.r_operand(s, q1751);
        if q1751 >= 0 {
            let mut r1755: i32 = q1751;
            let sa1759 = self.ast_checkpoint();
            let mut k1756: i32 = 0;
            loop {
                let sv1758 = self.ast_checkpoint();
                seq_start!(self, q1760 = r1755, sv1761);
                q1760 = self.r_rp_expression(s, q1760);
                step!(q1760 = self.r_operator(s, q1760));
                restore_if_failed!(self, q1760, sv1761);
                let n1757 = q1760;
                if n1757 < 0 || n1757 == r1755 {
                    self.ast_restore(sv1758);
                    break;
                }
                r1755 = n1757;
                k1756 += 1;
            }
            q1751 = r1755;
        }
        restore_if_failed!(self, q1751, sv1752);
        let res = q1751;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_operator(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_OPERATOR, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_operator_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_operator_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 208);
        let ast_mark = self.ast_begin(152, pos);
        seq_start!(self, q1764 = pos, sv1765);
        q1764 = self.r_operator_1(s, q1764);
        if q1764 >= 0 {
            let mut r1768: i32 = q1764;
            let sa1772 = self.ast_checkpoint();
            let mut k1769: i32 = 0;
            loop {
                let sv1771 = self.ast_checkpoint();
                let mut n1770: i32 = -1;
                seq_start!(self, q1775 = r1768, sv1776);
                q1775 = self.r_joik_jek(s, q1775);
                step!(q1775 = self.r_operator_1(s, q1775));
                restore_if_failed!(self, q1775, sv1776);
                n1770 = q1775;
                if n1770 < 0 {
                    seq_start!(self, q1781 = r1768, sv1782);
                    q1781 = self.r_joik(s, q1781);
                    step!(q1781 = optional!(self, s, q1781, r_stag));
                    step!(q1781 = self.r_KE_clause(s, q1781));
                    step!(q1781 = self.repeat(s, q1781, Self::r_free).0);
                    step!(q1781 = self.r_operator(s, q1781));
                    step!(q1781 = optional!(self, s, q1781, r_KEhE_elidable));
                    step!(q1781 = self.repeat(s, q1781, Self::r_free).0);
                    restore_if_failed!(self, q1781, sv1782);
                    n1770 = q1781;
                }
                if n1770 < 0 || n1770 == r1768 {
                    self.ast_restore(sv1771);
                    break;
                }
                r1768 = n1770;
                k1769 += 1;
            }
            q1764 = r1768;
        }
        restore_if_failed!(self, q1764, sv1765);
        let res = q1764;
        self.ast_finish(152, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_operator_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_OPERATOR_1, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_operator_1_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_operator_1_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 209);
        let mut res: i32 = -1;
        let sv1809 = self.ast_checkpoint();
        let a1808 = self.r_operator_2(s, pos);
        restore_if_failed!(self, a1808, sv1809);
        res = a1808;
        if res < 0 {
            seq_start!(self, q1812 = pos, sv1813);
            q1812 = self.r_guhek(s, q1812);
            step!(q1812 = self.r_operator_1(s, q1812));
            step!(q1812 = self.r_gik(s, q1812));
            step!(q1812 = self.r_operator_2(s, q1812));
            restore_if_failed!(self, q1812, sv1813);
            res = q1812;
        }
        if res < 0 {
            seq_start!(self, q1820 = pos, sv1821);
            q1820 = self.r_operator_2(s, q1820);
            if q1820 >= 0 {
                let mut t1823: i32 = -1;
                let sv1825 = self.ast_checkpoint();
                let a1824 = self.r_jek(s, q1820);
                restore_if_failed!(self, a1824, sv1825);
                t1823 = a1824;
                if t1823 < 0 {
                    let sv1827 = self.ast_checkpoint();
                    let a1826 = self.r_joik(s, q1820);
                    restore_if_failed!(self, a1826, sv1827);
                    t1823 = a1826;
                }
                q1820 = t1823;
            }
            step!(q1820 = optional!(self, s, q1820, r_stag));
            step!(q1820 = self.r_BO_clause(s, q1820));
            step!(q1820 = self.repeat(s, q1820, Self::r_free).0);
            step!(q1820 = self.r_operator_1(s, q1820));
            restore_if_failed!(self, q1820, sv1821);
            res = q1820;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_operator_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_OPERATOR_2, sid) {
                return -1;
            }
        }
        self.r_operator_2_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_operator_2_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 210);
        let mut res: i32 = -1;
        let sv1842 = self.ast_checkpoint();
        let a1841 = self.r_mex_operator(s, pos);
        restore_if_failed!(self, a1841, sv1842);
        res = a1841;
        if res < 0 {
            seq_start!(self, q1845 = pos, sv1846);
            q1845 = self.r_KE_clause(s, q1845);
            step!(q1845 = self.repeat(s, q1845, Self::r_free).0);
            step!(q1845 = self.r_operator(s, q1845));
            step!(q1845 = optional!(self, s, q1845, r_KEhE_elidable));
            step!(q1845 = self.repeat(s, q1845, Self::r_free).0);
            restore_if_failed!(self, q1845, sv1846);
            res = q1845;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_mex_operator(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_MEX_OPERATOR, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_mex_operator_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_mex_operator_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 200);
        let ast_mark = self.ast_begin(149, pos);
        let mut res: i32 = -1;
        seq_start!(self, q1868 = pos, sv1869);
        q1868 = self.r_SE_clause(s, q1868);
        step!(q1868 = self.repeat(s, q1868, Self::r_free).0);
        step!(q1868 = self.r_mex_operator(s, q1868));
        restore_if_failed!(self, q1868, sv1869);
        res = q1868;
        if res < 0 {
            seq_start!(self, q1880 = pos, sv1881);
            q1880 = self.r_NAhE_clause(s, q1880);
            step!(q1880 = self.repeat(s, q1880, Self::r_free).0);
            step!(q1880 = self.r_mex_operator(s, q1880));
            restore_if_failed!(self, q1880, sv1881);
            res = q1880;
        }
        if res < 0 {
            seq_start!(self, q1892 = pos, sv1893);
            q1892 = self.r_MAhO_clause(s, q1892);
            step!(q1892 = self.repeat(s, q1892, Self::r_free).0);
            step!(q1892 = self.r_mex(s, q1892));
            step!(q1892 = optional!(self, s, q1892, r_TEhU_elidable));
            step!(q1892 = self.repeat(s, q1892, Self::r_free).0);
            restore_if_failed!(self, q1892, sv1893);
            res = q1892;
        }
        if res < 0 {
            seq_start!(self, q1915 = pos, sv1916);
            q1915 = self.r_NAhU_clause(s, q1915);
            step!(q1915 = self.repeat(s, q1915, Self::r_free).0);
            step!(q1915 = self.r_selbri(s, q1915));
            step!(q1915 = optional!(self, s, q1915, r_TEhU_elidable));
            step!(q1915 = self.repeat(s, q1915, Self::r_free).0);
            restore_if_failed!(self, q1915, sv1916);
            res = q1915;
        }
        if res < 0 {
            seq_start!(self, q1938 = pos, sv1939);
            q1938 = self.r_VUhU_clause(s, q1938);
            step!(q1938 = self.repeat(s, q1938, Self::r_free).0);
            restore_if_failed!(self, q1938, sv1939);
            res = q1938;
        }
        self.ast_finish(149, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_operand(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_OPERAND, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_operand_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_operand_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 204);
        let ast_mark = self.ast_begin(151, pos);
        seq_start!(self, q1947 = pos, sv1948);
        q1947 = self.r_operand_1(s, q1947);
        if q1947 >= 0 {
            let mut r1951: i32 = q1947;
            seq_start!(self, q1955 = r1951, sv1956);
            q1955 = self.r_joik_ek(s, q1955);
            step!(q1955 = optional!(self, s, q1955, r_stag));
            step!(q1955 = self.r_KE_clause(s, q1955));
            step!(q1955 = self.repeat(s, q1955, Self::r_free).0);
            step!(q1955 = self.r_operand(s, q1955));
            step!(q1955 = optional!(self, s, q1955, r_KEhE_elidable));
            step!(q1955 = self.repeat(s, q1955, Self::r_free).0);
            restore_if_failed!(self, q1955, sv1956);
            let n1953 = q1955;
            q1947 = if n1953 >= 0 { n1953 } else { r1951 };
        }
        restore_if_failed!(self, q1947, sv1948);
        let res = q1947;
        self.ast_finish(151, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_operand_1(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_OPERAND_1, sid) {
                return -1;
            }
        }
        self.r_operand_1_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_operand_1_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 205);
        seq_start!(self, q1982 = pos, sv1983);
        q1982 = self.r_operand_2(s, q1982);
        if q1982 >= 0 {
            let mut r1986: i32 = q1982;
            let sa1990 = self.ast_checkpoint();
            let mut k1987: i32 = 0;
            loop {
                let sv1989 = self.ast_checkpoint();
                seq_start!(self, q1991 = r1986, sv1992);
                q1991 = self.r_joik_ek(s, q1991);
                step!(q1991 = self.r_operand_2(s, q1991));
                restore_if_failed!(self, q1991, sv1992);
                let n1988 = q1991;
                if n1988 < 0 || n1988 == r1986 {
                    self.ast_restore(sv1989);
                    break;
                }
                r1986 = n1988;
                k1987 += 1;
            }
            q1982 = r1986;
        }
        restore_if_failed!(self, q1982, sv1983);
        let res = q1982;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_operand_2(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_OPERAND_2, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_operand_2_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_operand_2_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 206);
        seq_start!(self, q1995 = pos, sv1996);
        q1995 = self.r_operand_3(s, q1995);
        if q1995 >= 0 {
            let mut r1999: i32 = q1995;
            seq_start!(self, q2003 = r1999, sv2004);
            q2003 = self.r_joik_ek(s, q2003);
            step!(q2003 = optional!(self, s, q2003, r_stag));
            step!(q2003 = self.r_BO_clause(s, q2003));
            step!(q2003 = self.repeat(s, q2003, Self::r_free).0);
            step!(q2003 = self.r_operand_2(s, q2003));
            restore_if_failed!(self, q2003, sv2004);
            let n2001 = q2003;
            q1995 = if n2001 >= 0 { n2001 } else { r1999 };
        }
        restore_if_failed!(self, q1995, sv1996);
        let res = q1995;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_operand_3(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_OPERAND_3, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_operand_3_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_operand_3_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 207);
        let mut res: i32 = -1;
        let sv2020 = self.ast_checkpoint();
        let a2019 = self.r_quantifier(s, pos);
        restore_if_failed!(self, a2019, sv2020);
        res = a2019;
        if res < 0 {
            seq_start!(self, q2023 = pos, sv2024);
            q2023 = self.r_lerfu_string(s, q2023);
            step!(q2023 = self.not_ahead(s, q2023, Self::r_MOI_clause));
            step!(q2023 = optional!(self, s, q2023, r_BOI_elidable));
            step!(q2023 = self.repeat(s, q2023, Self::r_free).0);
            restore_if_failed!(self, q2023, sv2024);
            res = q2023;
        }
        if res < 0 {
            seq_start!(self, q2043 = pos, sv2044);
            q2043 = self.r_NIhE_clause(s, q2043);
            step!(q2043 = self.repeat(s, q2043, Self::r_free).0);
            step!(q2043 = self.r_selbri(s, q2043));
            step!(q2043 = optional!(self, s, q2043, r_TEhU_elidable));
            step!(q2043 = self.repeat(s, q2043, Self::r_free).0);
            restore_if_failed!(self, q2043, sv2044);
            res = q2043;
        }
        if res < 0 {
            seq_start!(self, q2066 = pos, sv2067);
            q2066 = self.r_MOhE_clause(s, q2066);
            step!(q2066 = self.repeat(s, q2066, Self::r_free).0);
            step!(q2066 = self.r_sumti(s, q2066));
            step!(q2066 = optional!(self, s, q2066, r_TEhU_elidable));
            step!(q2066 = self.repeat(s, q2066, Self::r_free).0);
            restore_if_failed!(self, q2066, sv2067);
            res = q2066;
        }
        if res < 0 {
            seq_start!(self, q2089 = pos, sv2090);
            q2089 = self.r_JOhI_clause(s, q2089);
            step!(q2089 = self.repeat(s, q2089, Self::r_free).0);
            if q2089 >= 0 {
                let sa2103 = self.ast_checkpoint();
                let (r2099, k2100) = self.repeat(s, q2089, Self::r_mex_2);
                if k2100 < 1 {
                    self.ast_restore(sa2103);
                }
                q2089 = if k2100 >= 1 { r2099 } else { -1 };
            }
            step!(q2089 = optional!(self, s, q2089, r_TEhU_elidable));
            step!(q2089 = self.repeat(s, q2089, Self::r_free).0);
            restore_if_failed!(self, q2089, sv2090);
            res = q2089;
        }
        if res < 0 {
            seq_start!(self, q2117 = pos, sv2118);
            q2117 = self.r_gek(s, q2117);
            step!(q2117 = self.r_operand(s, q2117));
            step!(q2117 = self.r_gik(s, q2117));
            step!(q2117 = self.r_operand_3(s, q2117));
            restore_if_failed!(self, q2117, sv2118);
            res = q2117;
        }
        if res < 0 {
            seq_start!(self, q2125 = pos, sv2126);
            let mut t2127: i32 = -1;
            seq_start!(self, q2130 = q2125, sv2131);
            q2130 = self.r_LAhE_clause(s, q2130);
            step!(q2130 = self.repeat(s, q2130, Self::r_free).0);
            restore_if_failed!(self, q2130, sv2131);
            t2127 = q2130;
            if t2127 < 0 {
                seq_start!(self, q2141 = q2125, sv2142);
                q2141 = self.r_NAhE_clause(s, q2141);
                step!(q2141 = self.r_BO_clause(s, q2141));
                step!(q2141 = self.repeat(s, q2141, Self::r_free).0);
                restore_if_failed!(self, q2141, sv2142);
                t2127 = q2141;
            }
            q2125 = t2127;
            step!(q2125 = self.r_operand(s, q2125));
            step!(q2125 = optional!(self, s, q2125, r_LUhU_elidable));
            step!(q2125 = self.repeat(s, q2125, Self::r_free).0);
            restore_if_failed!(self, q2125, sv2126);
            res = q2125;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_number(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 84 {
            return -1;
        }
        self.r_number_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_number_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 202);
        let ast_mark = self.ast_begin(150, pos);
        seq_start!(self, q2163 = pos, sv2164);
        q2163 = self.r_PA_clause(s, q2163);
        if q2163 >= 0 {
            let mut r2167: i32 = q2163;
            let sa2171 = self.ast_checkpoint();
            let mut k2168: i32 = 0;
            loop {
                let sv2170 = self.ast_checkpoint();
                let mut n2169: i32 = -1;
                let sv2173 = self.ast_checkpoint();
                let a2172 = self.r_PA_clause(s, r2167);
                restore_if_failed!(self, a2172, sv2173);
                n2169 = a2172;
                if n2169 < 0 {
                    let sv2175 = self.ast_checkpoint();
                    let a2174 = self.r_lerfu_word(s, r2167);
                    restore_if_failed!(self, a2174, sv2175);
                    n2169 = a2174;
                }
                if n2169 < 0 || n2169 == r2167 {
                    self.ast_restore(sv2170);
                    break;
                }
                r2167 = n2169;
                k2168 += 1;
            }
            q2163 = r2167;
        }
        restore_if_failed!(self, q2163, sv2164);
        let res = q2163;
        self.ast_finish(150, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_lerfu_string(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_LERFU_STRING, sid) {
                return -1;
            }
        }
        self.r_lerfu_string_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_lerfu_string_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 189);
        let ast_mark = self.ast_begin(143, pos);
        seq_start!(self, q2176 = pos, sv2177);
        q2176 = self.r_lerfu_word(s, q2176);
        if q2176 >= 0 {
            let mut r2180: i32 = q2176;
            let sa2184 = self.ast_checkpoint();
            let mut k2181: i32 = 0;
            loop {
                let sv2183 = self.ast_checkpoint();
                let mut n2182: i32 = -1;
                let sv2186 = self.ast_checkpoint();
                let a2185 = self.r_PA_clause(s, r2180);
                restore_if_failed!(self, a2185, sv2186);
                n2182 = a2185;
                if n2182 < 0 {
                    let sv2188 = self.ast_checkpoint();
                    let a2187 = self.r_lerfu_word(s, r2180);
                    restore_if_failed!(self, a2187, sv2188);
                    n2182 = a2187;
                }
                if n2182 < 0 || n2182 == r2180 {
                    self.ast_restore(sv2183);
                    break;
                }
                r2180 = n2182;
                k2181 += 1;
            }
            q2176 = r2180;
        }
        restore_if_failed!(self, q2176, sv2177);
        let res = q2176;
        self.ast_finish(143, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_lerfu_word(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_LERFU_WORD, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_lerfu_word_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_lerfu_word_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 190);
        let ast_mark = self.ast_begin(144, pos);
        let mut res: i32 = -1;
        let sv2190 = self.ast_checkpoint();
        let a2189 = self.r_BY_clause(s, pos);
        restore_if_failed!(self, a2189, sv2190);
        res = a2189;
        if res < 0 {
            seq_start!(self, q2193 = pos, sv2194);
            q2193 = self.r_LAU_clause(s, q2193);
            step!(q2193 = self.r_lerfu_word(s, q2193));
            restore_if_failed!(self, q2193, sv2194);
            res = q2193;
        }
        if res < 0 {
            seq_start!(self, q2199 = pos, sv2200);
            q2199 = self.r_TEI_clause(s, q2199);
            step!(q2199 = self.r_lerfu_string(s, q2199));
            step!(q2199 = self.r_FOI_clause(s, q2199));
            restore_if_failed!(self, q2199, sv2200);
            res = q2199;
        }
        self.ast_finish(144, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_ek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_EK, sid) {
                return -1;
            }
        }
        self.r_ek_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_ek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 155);
        let ast_mark = self.ast_begin(129, pos);
        seq_start!(self, q2204 = pos, sv2205);
        q2204 = optional!(self, s, q2204, r_NA_clause);
        step!(q2204 = optional!(self, s, q2204, r_SE_clause));
        step!(q2204 = self.r_A_clause(s, q2204));
        step!(q2204 = optional!(self, s, q2204, r_NAI_clause));
        restore_if_failed!(self, q2204, sv2205);
        let res = q2204;
        self.ast_finish(129, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_gihek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_GIHEK, sid) {
                return -1;
            }
        }
        self.r_gihek_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_gihek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 168);
        let ast_mark = self.ast_begin(135, pos);
        seq_start!(self, q2222 = pos, sv2223);
        q2222 = optional!(self, s, q2222, r_NA_clause);
        step!(q2222 = optional!(self, s, q2222, r_SE_clause));
        step!(q2222 = self.r_GIhA_clause(s, q2222));
        step!(q2222 = optional!(self, s, q2222, r_NAI_clause));
        restore_if_failed!(self, q2222, sv2223);
        let res = q2222;
        self.ast_finish(135, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_jek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_JEK, sid) {
                return -1;
            }
        }
        self.r_jek_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_jek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 185);
        let ast_mark = self.ast_begin(141, pos);
        seq_start!(self, q2240 = pos, sv2241);
        q2240 = optional!(self, s, q2240, r_NA_clause);
        step!(q2240 = optional!(self, s, q2240, r_SE_clause));
        step!(q2240 = self.r_JA_clause(s, q2240));
        step!(q2240 = optional!(self, s, q2240, r_NAI_clause));
        restore_if_failed!(self, q2240, sv2241);
        let res = q2240;
        self.ast_finish(141, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_joik(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_JOIK, sid) {
                return -1;
            }
        }
        self.r_joik_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_joik_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 186);
        let ast_mark = self.ast_begin(142, pos);
        let mut res: i32 = -1;
        seq_start!(self, q2260 = pos, sv2261);
        q2260 = optional!(self, s, q2260, r_SE_clause);
        step!(q2260 = self.r_JOI_clause(s, q2260));
        step!(q2260 = optional!(self, s, q2260, r_NAI_clause));
        restore_if_failed!(self, q2260, sv2261);
        res = q2260;
        if res < 0 {
            let sv2274 = self.ast_checkpoint();
            let a2273 = self.r_interval(s, pos);
            restore_if_failed!(self, a2273, sv2274);
            res = a2273;
        }
        if res < 0 {
            seq_start!(self, q2277 = pos, sv2278);
            q2277 = self.r_GAhO_clause(s, q2277);
            step!(q2277 = self.r_interval(s, q2277));
            step!(q2277 = self.r_GAhO_clause(s, q2277));
            restore_if_failed!(self, q2277, sv2278);
            res = q2277;
        }
        self.ast_finish(142, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_interval(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_INTERVAL, sid) {
                return -1;
            }
        }
        self.r_interval_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_interval_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 182);
        seq_start!(self, q2282 = pos, sv2283);
        q2282 = optional!(self, s, q2282, r_SE_clause);
        step!(q2282 = self.r_BIhI_clause(s, q2282));
        step!(q2282 = optional!(self, s, q2282, r_NAI_clause));
        restore_if_failed!(self, q2282, sv2283);
        let res = q2282;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_joik_ek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_JOIK_EK, sid) {
                return -1;
            }
        }
        self.r_joik_ek_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_joik_ek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 187);
        let mut res: i32 = -1;
        seq_start!(self, q2297 = pos, sv2298);
        q2297 = self.r_joik(s, q2297);
        step!(q2297 = self.repeat(s, q2297, Self::r_free).0);
        restore_if_failed!(self, q2297, sv2298);
        res = q2297;
        if res < 0 {
            seq_start!(self, q2308 = pos, sv2309);
            q2308 = self.r_ek(s, q2308);
            step!(q2308 = self.repeat(s, q2308, Self::r_free).0);
            restore_if_failed!(self, q2308, sv2309);
            res = q2308;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_joik_jek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_JOIK_JEK, sid) {
                return -1;
            }
        }
        self.r_joik_jek_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_joik_jek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 188);
        let mut res: i32 = -1;
        seq_start!(self, q2319 = pos, sv2320);
        q2319 = self.r_joik(s, q2319);
        step!(q2319 = self.repeat(s, q2319, Self::r_free).0);
        restore_if_failed!(self, q2319, sv2320);
        res = q2319;
        if res < 0 {
            seq_start!(self, q2330 = pos, sv2331);
            q2330 = self.r_jek(s, q2330);
            step!(q2330 = self.repeat(s, q2330, Self::r_free).0);
            restore_if_failed!(self, q2330, sv2331);
            res = q2330;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_gek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_GEK, sid) {
                return -1;
            }
        }
        self.r_gek_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_gek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 166);
        let ast_mark = self.ast_begin(133, pos);
        let mut res: i32 = -1;
        seq_start!(self, q2341 = pos, sv2342);
        q2341 = optional!(self, s, q2341, r_SE_clause);
        step!(q2341 = self.r_GA_clause(s, q2341));
        step!(q2341 = optional!(self, s, q2341, r_NAI_clause));
        step!(q2341 = self.repeat(s, q2341, Self::r_free).0);
        restore_if_failed!(self, q2341, sv2342);
        res = q2341;
        if res < 0 {
            seq_start!(self, q2362 = pos, sv2363);
            q2362 = self.r_joik(s, q2362);
            step!(q2362 = self.r_GI_clause(s, q2362));
            step!(q2362 = self.repeat(s, q2362, Self::r_free).0);
            restore_if_failed!(self, q2362, sv2363);
            res = q2362;
        }
        if res < 0 {
            seq_start!(self, q2374 = pos, sv2375);
            q2374 = self.r_stag(s, q2374);
            step!(q2374 = self.r_gik(s, q2374));
            restore_if_failed!(self, q2374, sv2375);
            res = q2374;
        }
        self.ast_finish(133, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_guhek(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_GUHEK, sid) {
                return -1;
            }
        }
        self.r_guhek_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_guhek_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 172);
        let ast_mark = self.ast_begin(138, pos);
        seq_start!(self, q2378 = pos, sv2379);
        q2378 = optional!(self, s, q2378, r_SE_clause);
        step!(q2378 = self.r_GUhA_clause(s, q2378));
        step!(q2378 = optional!(self, s, q2378, r_NAI_clause));
        step!(q2378 = self.repeat(s, q2378, Self::r_free).0);
        restore_if_failed!(self, q2378, sv2379);
        let res = q2378;
        self.ast_finish(138, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_gik(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 37 {
            return -1;
        }
        self.r_gik_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_gik_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 169);
        let ast_mark = self.ast_begin(136, pos);
        seq_start!(self, q2397 = pos, sv2398);
        q2397 = self.r_GI_clause(s, q2397);
        step!(q2397 = optional!(self, s, q2397, r_NAI_clause));
        step!(q2397 = self.repeat(s, q2397, Self::r_free).0);
        restore_if_failed!(self, q2397, sv2398);
        let res = q2397;
        self.ast_finish(136, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_tag(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_TAG, sid) {
                return -1;
            }
        }
        self.r_tag_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_tag_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 272);
        let ast_mark = self.ast_begin(172, pos);
        seq_start!(self, q2411 = pos, sv2412);
        q2411 = self.r_tense_modal(s, q2411);
        if q2411 >= 0 {
            let mut r2415: i32 = q2411;
            let sa2419 = self.ast_checkpoint();
            let mut k2416: i32 = 0;
            loop {
                let sv2418 = self.ast_checkpoint();
                seq_start!(self, q2420 = r2415, sv2421);
                q2420 = self.r_joik_jek(s, q2420);
                step!(q2420 = self.r_tense_modal(s, q2420));
                restore_if_failed!(self, q2420, sv2421);
                let n2417 = q2420;
                if n2417 < 0 || n2417 == r2415 {
                    self.ast_restore(sv2418);
                    break;
                }
                r2415 = n2417;
                k2416 += 1;
            }
            q2411 = r2415;
        }
        restore_if_failed!(self, q2411, sv2412);
        let res = q2411;
        self.ast_finish(172, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_stag(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_STAG, sid) {
                return -1;
            }
        }
        self.r_stag_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_stag_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 244);
        let ast_mark = self.ast_begin(165, pos);
        let mut res: i32 = -1;
        seq_start!(self, q2426 = pos, sv2427);
        q2426 = self.r_simple_tense_modal(s, q2426);
        if q2426 >= 0 {
            let mut r2430: i32 = q2426;
            let sa2434 = self.ast_checkpoint();
            let mut k2431: i32 = 0;
            loop {
                let sv2433 = self.ast_checkpoint();
                seq_start!(self, q2435 = r2430, sv2436);
                let mut t2437: i32 = -1;
                let sv2439 = self.ast_checkpoint();
                let a2438 = self.r_jek(s, q2435);
                restore_if_failed!(self, a2438, sv2439);
                t2437 = a2438;
                if t2437 < 0 {
                    let sv2441 = self.ast_checkpoint();
                    let a2440 = self.r_joik(s, q2435);
                    restore_if_failed!(self, a2440, sv2441);
                    t2437 = a2440;
                }
                q2435 = t2437;
                step!(q2435 = self.r_simple_tense_modal(s, q2435));
                restore_if_failed!(self, q2435, sv2436);
                let n2432 = q2435;
                if n2432 < 0 || n2432 == r2430 {
                    self.ast_restore(sv2433);
                    break;
                }
                r2430 = n2432;
                k2431 += 1;
            }
            q2426 = r2430;
        }
        restore_if_failed!(self, q2426, sv2427);
        res = q2426;
        if res < 0 {
            seq_start!(self, q2445 = pos, sv2446);
            q2445 = self.r_tense_modal(s, q2445);
            if q2445 >= 0 {
                let mut r2449: i32 = q2445;
                let sa2453 = self.ast_checkpoint();
                let mut k2450: i32 = 0;
                loop {
                    let sv2452 = self.ast_checkpoint();
                    seq_start!(self, q2454 = r2449, sv2455);
                    q2454 = self.r_joik_jek(s, q2454);
                    step!(q2454 = self.r_tense_modal(s, q2454));
                    restore_if_failed!(self, q2454, sv2455);
                    let n2451 = q2454;
                    if n2451 < 0 || n2451 == r2449 {
                        self.ast_restore(sv2452);
                        break;
                    }
                    r2449 = n2451;
                    k2450 += 1;
                }
                q2445 = r2449;
            }
            restore_if_failed!(self, q2445, sv2446);
            res = q2445;
        }
        self.ast_finish(165, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_tense_modal(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_TENSE_MODAL, sid) {
                return -1;
            }
        }
        self.r_tense_modal_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_tense_modal_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 277);
        let ast_mark = self.ast_begin(176, pos);
        let mut res: i32 = -1;
        seq_start!(self, q2460 = pos, sv2461);
        q2460 = self.r_simple_tense_modal(s, q2460);
        step!(q2460 = self.repeat(s, q2460, Self::r_free).0);
        restore_if_failed!(self, q2460, sv2461);
        res = q2460;
        if res < 0 {
            seq_start!(self, q2471 = pos, sv2472);
            q2471 = self.r_FIhO_clause(s, q2471);
            step!(q2471 = self.repeat(s, q2471, Self::r_free).0);
            step!(q2471 = self.r_selbri(s, q2471));
            step!(q2471 = optional!(self, s, q2471, r_FEhU_elidable));
            step!(q2471 = self.repeat(s, q2471, Self::r_free).0);
            restore_if_failed!(self, q2471, sv2472);
            res = q2471;
        }
        self.ast_finish(176, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_simple_tense_modal(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SIMPLE_TENSE_MODAL, sid) {
                return -1;
            }
        }
        self.r_simple_tense_modal_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_simple_tense_modal_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 237);
        let mut res: i32 = -1;
        seq_start!(self, q2494 = pos, sv2495);
        q2494 = optional!(self, s, q2494, r_NAhE_clause);
        step!(q2494 = optional!(self, s, q2494, r_SE_clause));
        step!(q2494 = self.r_BAI_clause(s, q2494));
        step!(q2494 = optional!(self, s, q2494, r_NAI_clause));
        step!(q2494 = optional!(self, s, q2494, r_KI_clause));
        restore_if_failed!(self, q2494, sv2495);
        res = q2494;
        if res < 0 {
            seq_start!(self, q2519 = pos, sv2520);
            q2519 = optional!(self, s, q2519, r_NAhE_clause);
            if q2519 >= 0 {
                let mut t2526: i32 = -1;
                seq_start!(self, q2529 = q2519, sv2530);
                q2529 = self.r_time(s, q2529);
                step!(q2529 = optional!(self, s, q2529, r_space));
                restore_if_failed!(self, q2529, sv2530);
                t2526 = q2529;
                if t2526 < 0 {
                    seq_start!(self, q2539 = q2519, sv2540);
                    q2539 = self.r_space(s, q2539);
                    step!(q2539 = optional!(self, s, q2539, r_time));
                    restore_if_failed!(self, q2539, sv2540);
                    t2526 = q2539;
                }
                q2519 = t2526;
            }
            step!(q2519 = optional!(self, s, q2519, r_CAhA_clause));
            restore_if_failed!(self, q2519, sv2520);
            res = q2519;
        }
        if res < 0 {
            seq_start!(self, q2554 = pos, sv2555);
            q2554 = optional!(self, s, q2554, r_NAhE_clause);
            if q2554 >= 0 {
                let mut r2562: i32 = q2554;
                let sv2565 = self.ast_checkpoint();
                let mut n2564: i32 = -1;
                seq_start!(self, q2568 = r2562, sv2569);
                q2568 = self.r_time(s, q2568);
                step!(q2568 = optional!(self, s, q2568, r_space));
                restore_if_failed!(self, q2568, sv2569);
                n2564 = q2568;
                if n2564 < 0 {
                    seq_start!(self, q2578 = r2562, sv2579);
                    q2578 = self.r_space(s, q2578);
                    step!(q2578 = optional!(self, s, q2578, r_time));
                    restore_if_failed!(self, q2578, sv2579);
                    n2564 = q2578;
                }
                restore_if_failed!(self, n2564, sv2565);
                q2554 = if n2564 >= 0 { n2564 } else { r2562 };
            }
            step!(q2554 = self.r_CAhA_clause(s, q2554));
            restore_if_failed!(self, q2554, sv2555);
            res = q2554;
        }
        if res < 0 {
            let sv2588 = self.ast_checkpoint();
            let a2587 = self.r_KI_clause(s, pos);
            restore_if_failed!(self, a2587, sv2588);
            res = a2587;
        }
        if res < 0 {
            let sv2590 = self.ast_checkpoint();
            let a2589 = self.r_CUhE_clause(s, pos);
            restore_if_failed!(self, a2589, sv2590);
            res = a2589;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_time(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_TIME, sid) {
                return -1;
            }
        }
        self.r_time_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_time_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 287);
        let ast_mark = self.ast_begin(181, pos);
        let mut res: i32 = -1;
        seq_start!(self, q2593 = pos, sv2594);
        q2593 = self.r_ZI_clause(s, q2593);
        step!(q2593 = self.repeat(s, q2593, Self::r_time_offset).0);
        if q2593 >= 0 {
            let mut r2603: i32 = q2593;
            seq_start!(self, q2607 = r2603, sv2608);
            q2607 = self.r_ZEhA_clause(s, q2607);
            if q2607 >= 0 {
                let mut r2611: i32 = q2607;
                seq_start!(self, q2615 = r2611, sv2616);
                q2615 = self.r_PU_clause(s, q2615);
                step!(q2615 = optional!(self, s, q2615, r_NAI_clause));
                restore_if_failed!(self, q2615, sv2616);
                let n2613 = q2615;
                q2607 = if n2613 >= 0 { n2613 } else { r2611 };
            }
            restore_if_failed!(self, q2607, sv2608);
            let n2605 = q2607;
            q2593 = if n2605 >= 0 { n2605 } else { r2603 };
        }
        step!(q2593 = self.repeat(s, q2593, Self::r_interval_property).0);
        restore_if_failed!(self, q2593, sv2594);
        res = q2593;
        if res < 0 {
            seq_start!(self, q2631 = pos, sv2632);
            q2631 = optional!(self, s, q2631, r_ZI_clause);
            if q2631 >= 0 {
                let sa2643 = self.ast_checkpoint();
                let (r2639, k2640) = self.repeat(s, q2631, Self::r_time_offset);
                if k2640 < 1 {
                    self.ast_restore(sa2643);
                }
                q2631 = if k2640 >= 1 { r2639 } else { -1 };
            }
            if q2631 >= 0 {
                let mut r2645: i32 = q2631;
                seq_start!(self, q2649 = r2645, sv2650);
                q2649 = self.r_ZEhA_clause(s, q2649);
                if q2649 >= 0 {
                    let mut r2653: i32 = q2649;
                    seq_start!(self, q2657 = r2653, sv2658);
                    q2657 = self.r_PU_clause(s, q2657);
                    step!(q2657 = optional!(self, s, q2657, r_NAI_clause));
                    restore_if_failed!(self, q2657, sv2658);
                    let n2655 = q2657;
                    q2649 = if n2655 >= 0 { n2655 } else { r2653 };
                }
                restore_if_failed!(self, q2649, sv2650);
                let n2647 = q2649;
                q2631 = if n2647 >= 0 { n2647 } else { r2645 };
            }
            step!(q2631 = self.repeat(s, q2631, Self::r_interval_property).0);
            restore_if_failed!(self, q2631, sv2632);
            res = q2631;
        }
        if res < 0 {
            seq_start!(self, q2673 = pos, sv2674);
            q2673 = optional!(self, s, q2673, r_ZI_clause);
            step!(q2673 = self.repeat(s, q2673, Self::r_time_offset).0);
            step!(q2673 = self.r_ZEhA_clause(s, q2673));
            if q2673 >= 0 {
                let mut r2688: i32 = q2673;
                seq_start!(self, q2692 = r2688, sv2693);
                q2692 = self.r_PU_clause(s, q2692);
                step!(q2692 = optional!(self, s, q2692, r_NAI_clause));
                restore_if_failed!(self, q2692, sv2693);
                let n2690 = q2692;
                q2673 = if n2690 >= 0 { n2690 } else { r2688 };
            }
            step!(q2673 = self.repeat(s, q2673, Self::r_interval_property).0);
            restore_if_failed!(self, q2673, sv2674);
            res = q2673;
        }
        if res < 0 {
            seq_start!(self, q2708 = pos, sv2709);
            q2708 = optional!(self, s, q2708, r_ZI_clause);
            step!(q2708 = self.repeat(s, q2708, Self::r_time_offset).0);
            if q2708 >= 0 {
                let mut r2722: i32 = q2708;
                seq_start!(self, q2726 = r2722, sv2727);
                q2726 = self.r_ZEhA_clause(s, q2726);
                if q2726 >= 0 {
                    let mut r2730: i32 = q2726;
                    seq_start!(self, q2734 = r2730, sv2735);
                    q2734 = self.r_PU_clause(s, q2734);
                    step!(q2734 = optional!(self, s, q2734, r_NAI_clause));
                    restore_if_failed!(self, q2734, sv2735);
                    let n2732 = q2734;
                    q2726 = if n2732 >= 0 { n2732 } else { r2730 };
                }
                restore_if_failed!(self, q2726, sv2727);
                let n2724 = q2726;
                q2708 = if n2724 >= 0 { n2724 } else { r2722 };
            }
            if q2708 >= 0 {
                let sa2747 = self.ast_checkpoint();
                let (r2743, k2744) = self.repeat(s, q2708, Self::r_interval_property);
                if k2744 < 1 {
                    self.ast_restore(sa2747);
                }
                q2708 = if k2744 >= 1 { r2743 } else { -1 };
            }
            restore_if_failed!(self, q2708, sv2709);
            res = q2708;
        }
        self.ast_finish(181, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_time_offset(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 87 {
            return -1;
        }
        self.r_time_offset_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_time_offset_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 288);
        seq_start!(self, q2748 = pos, sv2749);
        q2748 = self.r_PU_clause(s, q2748);
        step!(q2748 = optional!(self, s, q2748, r_NAI_clause));
        step!(q2748 = optional!(self, s, q2748, r_ZI_clause));
        restore_if_failed!(self, q2748, sv2749);
        let res = q2748;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_space(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SPACE, sid) {
                return -1;
            }
        }
        self.r_space_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_space_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 239);
        let ast_mark = self.ast_begin(164, pos);
        let mut res: i32 = -1;
        seq_start!(self, q2763 = pos, sv2764);
        q2763 = self.r_VA_clause(s, q2763);
        step!(q2763 = self.repeat(s, q2763, Self::r_space_offset).0);
        step!(q2763 = optional!(self, s, q2763, r_space_interval));
        if q2763 >= 0 {
            let mut r2778: i32 = q2763;
            seq_start!(self, q2782 = r2778, sv2783);
            q2782 = self.r_MOhI_clause(s, q2782);
            step!(q2782 = self.r_space_offset(s, q2782));
            restore_if_failed!(self, q2782, sv2783);
            let n2780 = q2782;
            q2763 = if n2780 >= 0 { n2780 } else { r2778 };
        }
        restore_if_failed!(self, q2763, sv2764);
        res = q2763;
        if res < 0 {
            seq_start!(self, q2788 = pos, sv2789);
            q2788 = optional!(self, s, q2788, r_VA_clause);
            if q2788 >= 0 {
                let sa2800 = self.ast_checkpoint();
                let (r2796, k2797) = self.repeat(s, q2788, Self::r_space_offset);
                if k2797 < 1 {
                    self.ast_restore(sa2800);
                }
                q2788 = if k2797 >= 1 { r2796 } else { -1 };
            }
            step!(q2788 = optional!(self, s, q2788, r_space_interval));
            if q2788 >= 0 {
                let mut r2807: i32 = q2788;
                seq_start!(self, q2811 = r2807, sv2812);
                q2811 = self.r_MOhI_clause(s, q2811);
                step!(q2811 = self.r_space_offset(s, q2811));
                restore_if_failed!(self, q2811, sv2812);
                let n2809 = q2811;
                q2788 = if n2809 >= 0 { n2809 } else { r2807 };
            }
            restore_if_failed!(self, q2788, sv2789);
            res = q2788;
        }
        if res < 0 {
            seq_start!(self, q2817 = pos, sv2818);
            q2817 = optional!(self, s, q2817, r_VA_clause);
            step!(q2817 = self.repeat(s, q2817, Self::r_space_offset).0);
            step!(q2817 = self.r_space_interval(s, q2817));
            if q2817 >= 0 {
                let mut r2832: i32 = q2817;
                seq_start!(self, q2836 = r2832, sv2837);
                q2836 = self.r_MOhI_clause(s, q2836);
                step!(q2836 = self.r_space_offset(s, q2836));
                restore_if_failed!(self, q2836, sv2837);
                let n2834 = q2836;
                q2817 = if n2834 >= 0 { n2834 } else { r2832 };
            }
            restore_if_failed!(self, q2817, sv2818);
            res = q2817;
        }
        if res < 0 {
            seq_start!(self, q2842 = pos, sv2843);
            q2842 = optional!(self, s, q2842, r_VA_clause);
            step!(q2842 = self.repeat(s, q2842, Self::r_space_offset).0);
            step!(q2842 = optional!(self, s, q2842, r_space_interval));
            step!(q2842 = self.r_MOhI_clause(s, q2842));
            step!(q2842 = self.r_space_offset(s, q2842));
            restore_if_failed!(self, q2842, sv2843);
            res = q2842;
        }
        self.ast_finish(164, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_space_offset(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 25 {
            return -1;
        }
        self.r_space_offset_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_space_offset_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 242);
        seq_start!(self, q2862 = pos, sv2863);
        q2862 = self.r_FAhA_clause(s, q2862);
        step!(q2862 = optional!(self, s, q2862, r_NAI_clause));
        step!(q2862 = optional!(self, s, q2862, r_VA_clause));
        restore_if_failed!(self, q2862, sv2863);
        let res = q2862;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_space_interval(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_SPACE_INTERVAL, sid) {
                return -1;
            }
        }
        self.r_space_interval_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_space_interval_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 241);
        let mut res: i32 = -1;
        seq_start!(self, q2877 = pos, sv2878);
        let mut t2879: i32 = -1;
        seq_start!(self, q2882 = q2877, sv2883);
        q2882 = self.r_VEhA_clause(s, q2882);
        step!(q2882 = optional!(self, s, q2882, r_VIhA_clause));
        restore_if_failed!(self, q2882, sv2883);
        t2879 = q2882;
        if t2879 < 0 {
            let sv2891 = self.ast_checkpoint();
            let a2890 = self.r_VIhA_clause(s, q2877);
            restore_if_failed!(self, a2890, sv2891);
            t2879 = a2890;
        }
        q2877 = t2879;
        if q2877 >= 0 {
            let mut r2893: i32 = q2877;
            seq_start!(self, q2897 = r2893, sv2898);
            q2897 = self.r_FAhA_clause(s, q2897);
            step!(q2897 = optional!(self, s, q2897, r_NAI_clause));
            restore_if_failed!(self, q2897, sv2898);
            let n2895 = q2897;
            q2877 = if n2895 >= 0 { n2895 } else { r2893 };
        }
        step!(q2877 = optional!(self, s, q2877, r_space_int_props));
        restore_if_failed!(self, q2877, sv2878);
        res = q2877;
        if res < 0 {
            let sv2911 = self.ast_checkpoint();
            let a2910 = self.r_space_int_props(s, pos);
            restore_if_failed!(self, a2910, sv2911);
            res = a2910;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_space_int_props(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard && self.classify_selmao(s, pos).0 != 27 {
            return -1;
        }
        self.r_space_int_props_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_space_int_props_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 240);
        let mut r2912: i32 = pos;
        let sa2916 = self.ast_checkpoint();
        let mut k2913: i32 = 0;
        loop {
            let sv2915 = self.ast_checkpoint();
            seq_start!(self, q2917 = r2912, sv2918);
            q2917 = self.r_FEhE_clause(s, q2917);
            step!(q2917 = self.r_interval_property(s, q2917));
            restore_if_failed!(self, q2917, sv2918);
            let n2914 = q2917;
            if n2914 < 0 || n2914 == r2912 {
                self.ast_restore(sv2915);
                break;
            }
            r2912 = n2914;
            k2913 += 1;
        }
        if k2913 < 1 {
            self.ast_restore(sa2916);
        }
        let res = if k2913 >= 1 { r2912 } else { -1 };
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_interval_property(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_INTERVAL_PROPERTY, sid) {
                return -1;
            }
        }
        self.r_interval_property_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_interval_property_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 183);
        let mut res: i32 = -1;
        seq_start!(self, q2923 = pos, sv2924);
        q2923 = self.r_number(s, q2923);
        step!(q2923 = self.r_ROI_clause(s, q2923));
        step!(q2923 = optional!(self, s, q2923, r_NAI_clause));
        restore_if_failed!(self, q2923, sv2924);
        res = q2923;
        if res < 0 {
            seq_start!(self, q2934 = pos, sv2935);
            q2934 = self.r_TAhE_clause(s, q2934);
            step!(q2934 = optional!(self, s, q2934, r_NAI_clause));
            restore_if_failed!(self, q2934, sv2935);
            res = q2934;
        }
        if res < 0 {
            seq_start!(self, q2944 = pos, sv2945);
            q2944 = self.r_ZAhO_clause(s, q2944);
            step!(q2944 = optional!(self, s, q2944, r_NAI_clause));
            restore_if_failed!(self, q2944, sv2945);
            res = q2944;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_free(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_FREE, sid) {
                return -1;
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_free_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_free_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 163);
        let ast_mark = self.ast_begin(131, pos);
        let mut res: i32 = -1;
        seq_start!(self, q2954 = pos, sv2955);
        q2954 = self.r_SEI_clause(s, q2954);
        step!(q2954 = self.repeat(s, q2954, Self::r_free).0);
        if q2954 >= 0 {
            let mut r2964: i32 = q2954;
            seq_start!(self, q2968 = r2964, sv2969);
            q2968 = self.r_terms(s, q2968);
            step!(q2968 = optional!(self, s, q2968, r_CU_elidable));
            step!(q2968 = self.repeat(s, q2968, Self::r_free).0);
            restore_if_failed!(self, q2968, sv2969);
            let n2966 = q2968;
            q2954 = if n2966 >= 0 { n2966 } else { r2964 };
        }
        step!(q2954 = self.r_selbri(s, q2954));
        step!(q2954 = optional!(self, s, q2954, r_SEhU_elidable));
        restore_if_failed!(self, q2954, sv2955);
        res = q2954;
        if res < 0 {
            seq_start!(self, q2990 = pos, sv2991);
            q2990 = self.r_SOI_clause(s, q2990);
            step!(q2990 = self.repeat(s, q2990, Self::r_free).0);
            step!(q2990 = self.r_sumti(s, q2990));
            step!(q2990 = optional!(self, s, q2990, r_sumti));
            step!(q2990 = optional!(self, s, q2990, r_SEhU_elidable));
            restore_if_failed!(self, q2990, sv2991);
            res = q2990;
        }
        if res < 0 {
            seq_start!(self, q3012 = pos, sv3013);
            q3012 = self.r_vocative(s, q3012);
            step!(q3012 = optional!(self, s, q3012, r_relative_clauses));
            step!(q3012 = self.r_selbri(s, q3012));
            step!(q3012 = optional!(self, s, q3012, r_relative_clauses));
            step!(q3012 = optional!(self, s, q3012, r_DOhU_elidable));
            restore_if_failed!(self, q3012, sv3013);
            res = q3012;
        }
        if res < 0 {
            seq_start!(self, q3033 = pos, sv3034);
            q3033 = self.r_vocative(s, q3033);
            step!(q3033 = optional!(self, s, q3033, r_relative_clauses));
            if q3033 >= 0 {
                let sa3046 = self.ast_checkpoint();
                let (r3042, k3043) = self.repeat(s, q3033, Self::r_CMENE_clause);
                if k3043 < 1 {
                    self.ast_restore(sa3046);
                }
                q3033 = if k3043 >= 1 { r3042 } else { -1 };
            }
            step!(q3033 = self.repeat(s, q3033, Self::r_free).0);
            step!(q3033 = optional!(self, s, q3033, r_relative_clauses));
            step!(q3033 = optional!(self, s, q3033, r_DOhU_elidable));
            restore_if_failed!(self, q3033, sv3034);
            res = q3033;
        }
        if res < 0 {
            seq_start!(self, q3065 = pos, sv3066);
            q3065 = self.r_vocative(s, q3065);
            step!(q3065 = optional!(self, s, q3065, r_sumti));
            step!(q3065 = optional!(self, s, q3065, r_DOhU_elidable));
            restore_if_failed!(self, q3065, sv3066);
            res = q3065;
        }
        if res < 0 {
            seq_start!(self, q3080 = pos, sv3081);
            let mut t3082: i32 = -1;
            let sv3084 = self.ast_checkpoint();
            let a3083 = self.r_number(s, q3080);
            restore_if_failed!(self, a3083, sv3084);
            t3082 = a3083;
            if t3082 < 0 {
                let sv3086 = self.ast_checkpoint();
                let a3085 = self.r_lerfu_string(s, q3080);
                restore_if_failed!(self, a3085, sv3086);
                t3082 = a3085;
            }
            q3080 = t3082;
            step!(q3080 = self.r_MAI_clause(s, q3080));
            restore_if_failed!(self, q3080, sv3081);
            res = q3080;
        }
        if res < 0 {
            seq_start!(self, q3090 = pos, sv3091);
            q3090 = self.r_TO_clause(s, q3090);
            step!(q3090 = self.r_text(s, q3090));
            step!(q3090 = optional!(self, s, q3090, r_TOI_elidable));
            restore_if_failed!(self, q3090, sv3091);
            res = q3090;
        }
        if res < 0 {
            seq_start!(self, q3101 = pos, sv3102);
            q3101 = self.r_XI_clause(s, q3101);
            step!(q3101 = self.repeat(s, q3101, Self::r_free).0);
            if q3101 >= 0 {
                let mut t3110: i32 = -1;
                let sv3112 = self.ast_checkpoint();
                let a3111 = self.r_number(s, q3101);
                restore_if_failed!(self, a3111, sv3112);
                t3110 = a3111;
                if t3110 < 0 {
                    let sv3114 = self.ast_checkpoint();
                    let a3113 = self.r_lerfu_string(s, q3101);
                    restore_if_failed!(self, a3113, sv3114);
                    t3110 = a3113;
                }
                q3101 = t3110;
            }
            step!(q3101 = optional!(self, s, q3101, r_BOI_elidable));
            restore_if_failed!(self, q3101, sv3102);
            res = q3101;
        }
        if res < 0 {
            seq_start!(self, q3122 = pos, sv3123);
            q3122 = self.r_XI_clause(s, q3122);
            step!(q3122 = self.repeat(s, q3122, Self::r_free).0);
            step!(q3122 = self.r_VEI_clause(s, q3122));
            step!(q3122 = self.repeat(s, q3122, Self::r_free).0);
            step!(q3122 = self.r_mex(s, q3122));
            step!(q3122 = optional!(self, s, q3122, r_VEhO_elidable));
            restore_if_failed!(self, q3122, sv3123);
            res = q3122;
        }
        self.ast_finish(131, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_vocative(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_VOCATIVE, sid) {
                return -1;
            }
        }
        self.r_vocative_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_vocative_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 292);
        let ast_mark = self.ast_begin(182, pos);
        let mut res: i32 = -1;
        seq_start!(self, q3146 = pos, sv3147);
        let mut r3149: i32 = q3146;
        let sa3153 = self.ast_checkpoint();
        let mut k3150: i32 = 0;
        loop {
            let sv3152 = self.ast_checkpoint();
            seq_start!(self, q3154 = r3149, sv3155);
            q3154 = self.r_COI_clause(s, q3154);
            step!(q3154 = optional!(self, s, q3154, r_NAI_clause));
            restore_if_failed!(self, q3154, sv3155);
            let n3151 = q3154;
            if n3151 < 0 || n3151 == r3149 {
                self.ast_restore(sv3152);
                break;
            }
            r3149 = n3151;
            k3150 += 1;
        }
        if k3150 < 1 {
            self.ast_restore(sa3153);
        }
        q3146 = if k3150 >= 1 { r3149 } else { -1 };
        step!(q3146 = optional!(self, s, q3146, r_DOI_clause));
        restore_if_failed!(self, q3146, sv3147);
        res = q3146;
        if res < 0 {
            seq_start!(self, q3169 = pos, sv3170);
            let mut r3172: i32 = q3169;
            let sa3176 = self.ast_checkpoint();
            let mut k3173: i32 = 0;
            loop {
                let sv3175 = self.ast_checkpoint();
                seq_start!(self, q3177 = r3172, sv3178);
                q3177 = self.r_COI_clause(s, q3177);
                step!(q3177 = optional!(self, s, q3177, r_NAI_clause));
                restore_if_failed!(self, q3177, sv3178);
                let n3174 = q3177;
                if n3174 < 0 || n3174 == r3172 {
                    self.ast_restore(sv3175);
                    break;
                }
                r3172 = n3174;
                k3173 += 1;
            }
            q3169 = r3172;
            step!(q3169 = self.r_DOI_clause(s, q3169));
            restore_if_failed!(self, q3169, sv3170);
            res = q3169;
        }
        self.ast_finish(182, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_indicators_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 176);
        let ast_mark = self.ast_begin(140, pos);
        seq_start!(self, q3186 = pos, sv3187);
        q3186 = optional!(self, s, q3186, r_FUhE_clause);
        if q3186 >= 0 {
            let sa3198 = self.ast_checkpoint();
            let (r3194, k3195) = self.repeat(s, q3186, Self::r_indicator);
            if k3195 < 1 {
                self.ast_restore(sa3198);
            }
            q3186 = if k3195 >= 1 { r3194 } else { -1 };
        }
        restore_if_failed!(self, q3186, sv3187);
        let res = q3186;
        self.ast_finish(140, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_indicator(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_guard {
            let sid = self.classify_selmao(s, pos).0;
            if !mask128_has(FIRST_INDICATOR, sid) {
                return -1;
            }
        }
        self.r_indicator_fslow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_indicator_fslow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 175);
        let ast_mark = self.ast_begin(139, pos);
        let mut res: i32 = -1;
        seq_start!(self, q3201 = pos, sv3202);
        let mut t3203: i32 = -1;
        let sv3205 = self.ast_checkpoint();
        let a3204 = self.r_UI_clause(s, q3201);
        restore_if_failed!(self, a3204, sv3205);
        t3203 = a3204;
        if t3203 < 0 {
            let sv3207 = self.ast_checkpoint();
            let a3206 = self.r_CAI_clause(s, q3201);
            restore_if_failed!(self, a3206, sv3207);
            t3203 = a3206;
        }
        q3201 = t3203;
        step!(q3201 = optional!(self, s, q3201, r_NAI_clause));
        restore_if_failed!(self, q3201, sv3202);
        res = q3201;
        if res < 0 {
            let sv3214 = self.ast_checkpoint();
            let a3213 = self.r_DAhO_clause(s, pos);
            restore_if_failed!(self, a3213, sv3214);
            res = a3213;
        }
        if res < 0 {
            let sv3216 = self.ast_checkpoint();
            let a3215 = self.r_FUhO_clause(s, pos);
            restore_if_failed!(self, a3215, sv3216);
            res = a3215;
        }
        self.ast_finish(139, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_pre_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 216);
        seq_start!(self, q3217 = pos, sv3218);
        q3217 = optional!(self, s, q3217, r_sa_clause);
        step!(q3217 = optional!(self, s, q3217, r_si_clause));
        step!(q3217 = self.repeat(s, q3217, Self::r_BAhE_clause).0);
        restore_if_failed!(self, q3217, sv3218);
        let res = q3217;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_post_clause_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 214);
        seq_start!(self, q3235 = pos, sv3236);
        q3235 = optional!(self, s, q3235, r_spaces);
        step!(q3235 = self.not_ahead(s, q3235, Self::r_ZEI_clause));
        step!(q3235 = self.not_ahead(s, q3235, Self::bu_word_ahead));
        step!(q3235 = self.repeat(s, q3235, Self::r_indicators).0);
        restore_if_failed!(self, q3235, sv3236);
        let res = q3235;
        self.memo_finish(memo_idx, memo_key, res)
    }
    /// `su_stop <- &(NIhO / LU / TUhE / TO / FAhO) !zei_clause !bu_clause`:
    /// a word that SU does not erase past (#82).
    pub(crate) fn r_su_stop(&mut self, s: &[u8], pos: i32) -> i32 {
        let sid = self.classify_selmao(s, pos).0;
        if ![SELMAO_NIhO, SELMAO_LU, SELMAO_TUhE, SELMAO_TO, SELMAO_FAhO].contains(&sid) {
            return -1;
        }
        let mut q = self.not_ahead(s, pos, Self::r_zei_clause);
        step!(q = self.not_ahead(s, q, Self::r_bu_clause));
        q
    }
    pub(crate) fn r_su_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_su {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 260);
        let ast_mark = self.ast_begin(167, pos);
        seq_start!(self, q3256 = pos, sv3257);
        let mut r3259: i32 = q3256;
        let sa3263 = self.ast_checkpoint();
        let mut k3260: i32 = 0;
        loop {
            let sv3262 = self.ast_checkpoint();
            let mut n3261: i32;
            if self.lookahead(s, r3259, Self::r_su_stop) >= 0 {
                // `&su_stop si_clause`: a stop word that SI erased does not stop SU.
                n3261 = self.r_si_clause(s, r3259);
                restore_if_failed!(self, n3261, sv3262);
                if n3261 < 0 {
                    break;
                }
            } else {
                n3261 = self.r_erasable_clause(s, r3259);
                restore_if_failed!(self, n3261, sv3262);
            }
            if n3261 < 0 {
                seq_start!(self, q3268 = r3259, sv3269);
                q3268 = self.not_ahead(s, q3268, Self::r_SU_clause);
                step!(q3268 = self.r_any_word(s, q3268));
                restore_if_failed!(self, q3268, sv3269);
                n3261 = q3268;
            }
            if n3261 < 0 || n3261 == r3259 {
                self.ast_restore(sv3262);
                break;
            }
            r3259 = n3261;
            k3260 += 1;
        }
        q3256 = r3259;
        step!(q3256 = self.r_SU_clause(s, q3256));
        restore_if_failed!(self, q3256, sv3257);
        let res = q3256;
        self.ast_finish(167, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sa_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 226);
        seq_start!(self, q3276 = pos, sv3277);
        q3276 = self.not_ahead(s, q3276, Self::r_SA);
        step!(q3276 = self.not_ahead(s, q3276, Self::r_SU));
        step!(q3276 = self.r_erasable_clause(s, q3276));
        restore_if_failed!(self, q3276, sv3277);
        let res = q3276;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sa_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_sa {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 225);
        let ast_mark = self.ast_begin(160, pos);
        let mut r3287: i32 = pos;
        let sa3291 = self.ast_checkpoint();
        let mut k3288: i32 = 0;
        loop {
            let sv3290 = self.ast_checkpoint();
            let mut n3289: i32 = -1;
            seq_start!(self, q3294 = r3287, sv3295);
            q3294 = self.and_ahead(s, q3294, Self::r_BRIVLA);
            if q3294 >= 0 {
                let sa3305 = self.ast_checkpoint();
                let (r3301, k3302) = self.repeat(s, q3294, Self::r_sa_word);
                if k3302 < 1 {
                    self.ast_restore(sa3305);
                }
                q3294 = if k3302 >= 1 { r3301 } else { -1 };
            }
            step!(q3294 = self.r_SA(s, q3294));
            step!(q3294 = optional!(self, s, q3294, r_spaces));
            step!(q3294 = self.and_ahead(s, q3294, Self::r_BRIVLA));
            restore_if_failed!(self, q3294, sv3295);
            n3289 = q3294;
            if n3289 < 0 {
                seq_start!(self, q3318 = r3287, sv3319);
                q3318 = self.and_ahead(s, q3318, Self::r_CMEVLA);
                if q3318 >= 0 {
                    let sa3329 = self.ast_checkpoint();
                    let (r3325, k3326) = self.repeat(s, q3318, Self::r_sa_word);
                    if k3326 < 1 {
                        self.ast_restore(sa3329);
                    }
                    q3318 = if k3326 >= 1 { r3325 } else { -1 };
                }
                step!(q3318 = self.r_SA(s, q3318));
                step!(q3318 = optional!(self, s, q3318, r_spaces));
                step!(q3318 = self.and_ahead(s, q3318, Self::r_CMEVLA));
                restore_if_failed!(self, q3318, sv3319);
                n3289 = q3318;
            }
            if n3289 < 0 {
                seq_start!(self, q3342 = r3287, sv3343);
                q3342 = self.and_ahead(s, q3342, Self::r_LE);
                if q3342 >= 0 {
                    let sa3353 = self.ast_checkpoint();
                    let (r3349, k3350) = self.repeat(s, q3342, Self::r_sa_word);
                    if k3350 < 1 {
                        self.ast_restore(sa3353);
                    }
                    q3342 = if k3350 >= 1 { r3349 } else { -1 };
                }
                step!(q3342 = self.r_SA(s, q3342));
                step!(q3342 = optional!(self, s, q3342, r_spaces));
                step!(q3342 = self.and_ahead(s, q3342, Self::r_LE));
                restore_if_failed!(self, q3342, sv3343);
                n3289 = q3342;
            }
            if n3289 < 0 {
                seq_start!(self, q3366 = r3287, sv3367);
                q3366 = self.and_ahead(s, q3366, Self::r_LA);
                if q3366 >= 0 {
                    let sa3377 = self.ast_checkpoint();
                    let (r3373, k3374) = self.repeat(s, q3366, Self::r_sa_word);
                    if k3374 < 1 {
                        self.ast_restore(sa3377);
                    }
                    q3366 = if k3374 >= 1 { r3373 } else { -1 };
                }
                step!(q3366 = self.r_SA(s, q3366));
                step!(q3366 = optional!(self, s, q3366, r_spaces));
                step!(q3366 = self.and_ahead(s, q3366, Self::r_LA));
                restore_if_failed!(self, q3366, sv3367);
                n3289 = q3366;
            }
            if n3289 < 0 {
                seq_start!(self, q3390 = r3287, sv3391);
                q3390 = self.and_ahead(s, q3390, Self::r_KOhA);
                if q3390 >= 0 {
                    let sa3401 = self.ast_checkpoint();
                    let (r3397, k3398) = self.repeat(s, q3390, Self::r_sa_word);
                    if k3398 < 1 {
                        self.ast_restore(sa3401);
                    }
                    q3390 = if k3398 >= 1 { r3397 } else { -1 };
                }
                step!(q3390 = self.r_SA(s, q3390));
                step!(q3390 = optional!(self, s, q3390, r_spaces));
                step!(q3390 = self.and_ahead(s, q3390, Self::r_KOhA));
                restore_if_failed!(self, q3390, sv3391);
                n3289 = q3390;
            }
            if n3289 < 0 {
                seq_start!(self, q3414 = r3287, sv3415);
                q3414 = self.and_ahead(s, q3414, Self::r_I);
                if q3414 >= 0 {
                    let sa3425 = self.ast_checkpoint();
                    let (r3421, k3422) = self.repeat(s, q3414, Self::r_sa_word);
                    if k3422 < 1 {
                        self.ast_restore(sa3425);
                    }
                    q3414 = if k3422 >= 1 { r3421 } else { -1 };
                }
                step!(q3414 = self.r_SA(s, q3414));
                step!(q3414 = optional!(self, s, q3414, r_spaces));
                step!(q3414 = self.and_ahead(s, q3414, Self::r_I));
                restore_if_failed!(self, q3414, sv3415);
                n3289 = q3414;
            }
            if n3289 < 0 {
                seq_start!(self, q3438 = r3287, sv3439);
                q3438 = self.and_ahead(s, q3438, Self::r_NIhO);
                if q3438 >= 0 {
                    let sa3449 = self.ast_checkpoint();
                    let (r3445, k3446) = self.repeat(s, q3438, Self::r_sa_word);
                    if k3446 < 1 {
                        self.ast_restore(sa3449);
                    }
                    q3438 = if k3446 >= 1 { r3445 } else { -1 };
                }
                step!(q3438 = self.r_SA(s, q3438));
                step!(q3438 = optional!(self, s, q3438, r_spaces));
                step!(q3438 = self.and_ahead(s, q3438, Self::r_NIhO));
                restore_if_failed!(self, q3438, sv3439);
                n3289 = q3438;
            }
            if n3289 < 0 {
                seq_start!(self, q3462 = r3287, sv3463);
                q3462 = self.and_ahead(s, q3462, Self::r_NU);
                if q3462 >= 0 {
                    let sa3473 = self.ast_checkpoint();
                    let (r3469, k3470) = self.repeat(s, q3462, Self::r_sa_word);
                    if k3470 < 1 {
                        self.ast_restore(sa3473);
                    }
                    q3462 = if k3470 >= 1 { r3469 } else { -1 };
                }
                step!(q3462 = self.r_SA(s, q3462));
                step!(q3462 = optional!(self, s, q3462, r_spaces));
                step!(q3462 = self.and_ahead(s, q3462, Self::r_NU));
                restore_if_failed!(self, q3462, sv3463);
                n3289 = q3462;
            }
            if n3289 < 0 {
                seq_start!(self, q3486 = r3287, sv3487);
                q3486 = self.and_ahead(s, q3486, Self::r_NOI);
                if q3486 >= 0 {
                    let sa3497 = self.ast_checkpoint();
                    let (r3493, k3494) = self.repeat(s, q3486, Self::r_sa_word);
                    if k3494 < 1 {
                        self.ast_restore(sa3497);
                    }
                    q3486 = if k3494 >= 1 { r3493 } else { -1 };
                }
                step!(q3486 = self.r_SA(s, q3486));
                step!(q3486 = optional!(self, s, q3486, r_spaces));
                step!(q3486 = self.and_ahead(s, q3486, Self::r_NOI));
                restore_if_failed!(self, q3486, sv3487);
                n3289 = q3486;
            }
            if n3289 < 0 {
                seq_start!(self, q3510 = r3287, sv3511);
                q3510 = self.and_ahead(s, q3510, Self::r_GOI);
                if q3510 >= 0 {
                    let sa3521 = self.ast_checkpoint();
                    let (r3517, k3518) = self.repeat(s, q3510, Self::r_sa_word);
                    if k3518 < 1 {
                        self.ast_restore(sa3521);
                    }
                    q3510 = if k3518 >= 1 { r3517 } else { -1 };
                }
                step!(q3510 = self.r_SA(s, q3510));
                step!(q3510 = optional!(self, s, q3510, r_spaces));
                step!(q3510 = self.and_ahead(s, q3510, Self::r_GOI));
                restore_if_failed!(self, q3510, sv3511);
                n3289 = q3510;
            }
            if n3289 < 0 {
                seq_start!(self, q3534 = r3287, sv3535);
                q3534 = self.and_ahead(s, q3534, Self::r_FA);
                if q3534 >= 0 {
                    let sa3545 = self.ast_checkpoint();
                    let (r3541, k3542) = self.repeat(s, q3534, Self::r_sa_word);
                    if k3542 < 1 {
                        self.ast_restore(sa3545);
                    }
                    q3534 = if k3542 >= 1 { r3541 } else { -1 };
                }
                step!(q3534 = self.r_SA(s, q3534));
                step!(q3534 = optional!(self, s, q3534, r_spaces));
                step!(q3534 = self.and_ahead(s, q3534, Self::r_FA));
                restore_if_failed!(self, q3534, sv3535);
                n3289 = q3534;
            }
            if n3289 < 0 {
                seq_start!(self, q3558 = r3287, sv3559);
                q3558 = self.and_ahead(s, q3558, Self::r_PU);
                if q3558 >= 0 {
                    let sa3569 = self.ast_checkpoint();
                    let (r3565, k3566) = self.repeat(s, q3558, Self::r_sa_word);
                    if k3566 < 1 {
                        self.ast_restore(sa3569);
                    }
                    q3558 = if k3566 >= 1 { r3565 } else { -1 };
                }
                step!(q3558 = self.r_SA(s, q3558));
                step!(q3558 = optional!(self, s, q3558, r_spaces));
                step!(q3558 = self.and_ahead(s, q3558, Self::r_PU));
                restore_if_failed!(self, q3558, sv3559);
                n3289 = q3558;
            }
            if n3289 < 0 {
                seq_start!(self, q3582 = r3287, sv3583);
                q3582 = self.and_ahead(s, q3582, Self::r_BAI);
                if q3582 >= 0 {
                    let sa3593 = self.ast_checkpoint();
                    let (r3589, k3590) = self.repeat(s, q3582, Self::r_sa_word);
                    if k3590 < 1 {
                        self.ast_restore(sa3593);
                    }
                    q3582 = if k3590 >= 1 { r3589 } else { -1 };
                }
                step!(q3582 = self.r_SA(s, q3582));
                step!(q3582 = optional!(self, s, q3582, r_spaces));
                step!(q3582 = self.and_ahead(s, q3582, Self::r_BAI));
                restore_if_failed!(self, q3582, sv3583);
                n3289 = q3582;
            }
            if n3289 < 0 {
                seq_start!(self, q3606 = r3287, sv3607);
                q3606 = self.and_ahead(s, q3606, Self::r_A);
                if q3606 >= 0 {
                    let sa3617 = self.ast_checkpoint();
                    let (r3613, k3614) = self.repeat(s, q3606, Self::r_sa_word);
                    if k3614 < 1 {
                        self.ast_restore(sa3617);
                    }
                    q3606 = if k3614 >= 1 { r3613 } else { -1 };
                }
                step!(q3606 = self.r_SA(s, q3606));
                step!(q3606 = optional!(self, s, q3606, r_spaces));
                step!(q3606 = self.and_ahead(s, q3606, Self::r_A));
                restore_if_failed!(self, q3606, sv3607);
                n3289 = q3606;
            }
            if n3289 < 0 {
                seq_start!(self, q3630 = r3287, sv3631);
                q3630 = self.and_ahead(s, q3630, Self::r_JA);
                if q3630 >= 0 {
                    let sa3641 = self.ast_checkpoint();
                    let (r3637, k3638) = self.repeat(s, q3630, Self::r_sa_word);
                    if k3638 < 1 {
                        self.ast_restore(sa3641);
                    }
                    q3630 = if k3638 >= 1 { r3637 } else { -1 };
                }
                step!(q3630 = self.r_SA(s, q3630));
                step!(q3630 = optional!(self, s, q3630, r_spaces));
                step!(q3630 = self.and_ahead(s, q3630, Self::r_JA));
                restore_if_failed!(self, q3630, sv3631);
                n3289 = q3630;
            }
            if n3289 < 0 {
                seq_start!(self, q3654 = r3287, sv3655);
                q3654 = self.and_ahead(s, q3654, Self::r_GIhA);
                if q3654 >= 0 {
                    let sa3665 = self.ast_checkpoint();
                    let (r3661, k3662) = self.repeat(s, q3654, Self::r_sa_word);
                    if k3662 < 1 {
                        self.ast_restore(sa3665);
                    }
                    q3654 = if k3662 >= 1 { r3661 } else { -1 };
                }
                step!(q3654 = self.r_SA(s, q3654));
                step!(q3654 = optional!(self, s, q3654, r_spaces));
                step!(q3654 = self.and_ahead(s, q3654, Self::r_GIhA));
                restore_if_failed!(self, q3654, sv3655);
                n3289 = q3654;
            }
            if n3289 < 0 {
                seq_start!(self, q3678 = r3287, sv3679);
                q3678 = self.and_ahead(s, q3678, Self::r_JOI);
                if q3678 >= 0 {
                    let sa3689 = self.ast_checkpoint();
                    let (r3685, k3686) = self.repeat(s, q3678, Self::r_sa_word);
                    if k3686 < 1 {
                        self.ast_restore(sa3689);
                    }
                    q3678 = if k3686 >= 1 { r3685 } else { -1 };
                }
                step!(q3678 = self.r_SA(s, q3678));
                step!(q3678 = optional!(self, s, q3678, r_spaces));
                step!(q3678 = self.and_ahead(s, q3678, Self::r_JOI));
                restore_if_failed!(self, q3678, sv3679);
                n3289 = q3678;
            }
            if n3289 < 0 {
                seq_start!(self, q3702 = r3287, sv3703);
                q3702 = self.and_ahead(s, q3702, Self::r_GA);
                if q3702 >= 0 {
                    let sa3713 = self.ast_checkpoint();
                    let (r3709, k3710) = self.repeat(s, q3702, Self::r_sa_word);
                    if k3710 < 1 {
                        self.ast_restore(sa3713);
                    }
                    q3702 = if k3710 >= 1 { r3709 } else { -1 };
                }
                step!(q3702 = self.r_SA(s, q3702));
                step!(q3702 = optional!(self, s, q3702, r_spaces));
                step!(q3702 = self.and_ahead(s, q3702, Self::r_GA));
                restore_if_failed!(self, q3702, sv3703);
                n3289 = q3702;
            }
            if n3289 < 0 {
                seq_start!(self, q3726 = r3287, sv3727);
                q3726 = self.and_ahead(s, q3726, Self::r_KE);
                if q3726 >= 0 {
                    let sa3737 = self.ast_checkpoint();
                    let (r3733, k3734) = self.repeat(s, q3726, Self::r_sa_word);
                    if k3734 < 1 {
                        self.ast_restore(sa3737);
                    }
                    q3726 = if k3734 >= 1 { r3733 } else { -1 };
                }
                step!(q3726 = self.r_SA(s, q3726));
                step!(q3726 = optional!(self, s, q3726, r_spaces));
                step!(q3726 = self.and_ahead(s, q3726, Self::r_KE));
                restore_if_failed!(self, q3726, sv3727);
                n3289 = q3726;
            }
            if n3289 < 0 {
                seq_start!(self, q3750 = r3287, sv3751);
                q3750 = self.and_ahead(s, q3750, Self::r_TO);
                if q3750 >= 0 {
                    let sa3761 = self.ast_checkpoint();
                    let (r3757, k3758) = self.repeat(s, q3750, Self::r_sa_word);
                    if k3758 < 1 {
                        self.ast_restore(sa3761);
                    }
                    q3750 = if k3758 >= 1 { r3757 } else { -1 };
                }
                step!(q3750 = self.r_SA(s, q3750));
                step!(q3750 = optional!(self, s, q3750, r_spaces));
                step!(q3750 = self.and_ahead(s, q3750, Self::r_TO));
                restore_if_failed!(self, q3750, sv3751);
                n3289 = q3750;
            }
            if n3289 < 0 {
                seq_start!(self, q3774 = r3287, sv3775);
                q3774 = self.and_ahead(s, q3774, Self::r_SEI);
                if q3774 >= 0 {
                    let sa3785 = self.ast_checkpoint();
                    let (r3781, k3782) = self.repeat(s, q3774, Self::r_sa_word);
                    if k3782 < 1 {
                        self.ast_restore(sa3785);
                    }
                    q3774 = if k3782 >= 1 { r3781 } else { -1 };
                }
                step!(q3774 = self.r_SA(s, q3774));
                step!(q3774 = optional!(self, s, q3774, r_spaces));
                step!(q3774 = self.and_ahead(s, q3774, Self::r_SEI));
                restore_if_failed!(self, q3774, sv3775);
                n3289 = q3774;
            }
            if n3289 < 0 {
                seq_start!(self, q3798 = r3287, sv3799);
                q3798 = self.and_ahead(s, q3798, Self::r_LU);
                if q3798 >= 0 {
                    let sa3809 = self.ast_checkpoint();
                    let (r3805, k3806) = self.repeat(s, q3798, Self::r_sa_word);
                    if k3806 < 1 {
                        self.ast_restore(sa3809);
                    }
                    q3798 = if k3806 >= 1 { r3805 } else { -1 };
                }
                step!(q3798 = self.r_SA(s, q3798));
                step!(q3798 = optional!(self, s, q3798, r_spaces));
                step!(q3798 = self.and_ahead(s, q3798, Self::r_LU));
                restore_if_failed!(self, q3798, sv3799);
                n3289 = q3798;
            }
            if n3289 < 0 {
                seq_start!(self, q3822 = r3287, sv3823);
                q3822 = self.and_ahead(s, q3822, Self::r_ZO);
                if q3822 >= 0 {
                    let sa3833 = self.ast_checkpoint();
                    let (r3829, k3830) = self.repeat(s, q3822, Self::r_sa_word);
                    if k3830 < 1 {
                        self.ast_restore(sa3833);
                    }
                    q3822 = if k3830 >= 1 { r3829 } else { -1 };
                }
                step!(q3822 = self.r_SA(s, q3822));
                step!(q3822 = optional!(self, s, q3822, r_spaces));
                step!(q3822 = self.and_ahead(s, q3822, Self::r_ZO));
                restore_if_failed!(self, q3822, sv3823);
                n3289 = q3822;
            }
            if n3289 < 0 {
                seq_start!(self, q3846 = r3287, sv3847);
                q3846 = self.and_ahead(s, q3846, Self::r_ZOI);
                if q3846 >= 0 {
                    let sa3857 = self.ast_checkpoint();
                    let (r3853, k3854) = self.repeat(s, q3846, Self::r_sa_word);
                    if k3854 < 1 {
                        self.ast_restore(sa3857);
                    }
                    q3846 = if k3854 >= 1 { r3853 } else { -1 };
                }
                step!(q3846 = self.r_SA(s, q3846));
                step!(q3846 = optional!(self, s, q3846, r_spaces));
                step!(q3846 = self.and_ahead(s, q3846, Self::r_ZOI));
                restore_if_failed!(self, q3846, sv3847);
                n3289 = q3846;
            }
            if n3289 < 0 {
                seq_start!(self, q3870 = r3287, sv3871);
                q3870 = self.and_ahead(s, q3870, Self::r_LOhU);
                if q3870 >= 0 {
                    let sa3881 = self.ast_checkpoint();
                    let (r3877, k3878) = self.repeat(s, q3870, Self::r_sa_word);
                    if k3878 < 1 {
                        self.ast_restore(sa3881);
                    }
                    q3870 = if k3878 >= 1 { r3877 } else { -1 };
                }
                step!(q3870 = self.r_SA(s, q3870));
                step!(q3870 = optional!(self, s, q3870, r_spaces));
                step!(q3870 = self.and_ahead(s, q3870, Self::r_LOhU));
                restore_if_failed!(self, q3870, sv3871);
                n3289 = q3870;
            }
            if n3289 < 0 {
                seq_start!(self, q3894 = r3287, sv3895);
                q3894 = self.and_ahead(s, q3894, Self::r_COI);
                if q3894 >= 0 {
                    let sa3905 = self.ast_checkpoint();
                    let (r3901, k3902) = self.repeat(s, q3894, Self::r_sa_word);
                    if k3902 < 1 {
                        self.ast_restore(sa3905);
                    }
                    q3894 = if k3902 >= 1 { r3901 } else { -1 };
                }
                step!(q3894 = self.r_SA(s, q3894));
                step!(q3894 = optional!(self, s, q3894, r_spaces));
                step!(q3894 = self.and_ahead(s, q3894, Self::r_COI));
                restore_if_failed!(self, q3894, sv3895);
                n3289 = q3894;
            }
            if n3289 < 0 {
                seq_start!(self, q3918 = r3287, sv3919);
                q3918 = self.and_ahead(s, q3918, Self::r_PA);
                if q3918 >= 0 {
                    let sa3929 = self.ast_checkpoint();
                    let (r3925, k3926) = self.repeat(s, q3918, Self::r_sa_word);
                    if k3926 < 1 {
                        self.ast_restore(sa3929);
                    }
                    q3918 = if k3926 >= 1 { r3925 } else { -1 };
                }
                step!(q3918 = self.r_SA(s, q3918));
                step!(q3918 = optional!(self, s, q3918, r_spaces));
                step!(q3918 = self.and_ahead(s, q3918, Self::r_PA));
                restore_if_failed!(self, q3918, sv3919);
                n3289 = q3918;
            }
            if n3289 < 0 {
                seq_start!(self, q3942 = r3287, sv3943);
                q3942 = self.and_ahead(s, q3942, Self::r_LI);
                if q3942 >= 0 {
                    let sa3953 = self.ast_checkpoint();
                    let (r3949, k3950) = self.repeat(s, q3942, Self::r_sa_word);
                    if k3950 < 1 {
                        self.ast_restore(sa3953);
                    }
                    q3942 = if k3950 >= 1 { r3949 } else { -1 };
                }
                step!(q3942 = self.r_SA(s, q3942));
                step!(q3942 = optional!(self, s, q3942, r_spaces));
                step!(q3942 = self.and_ahead(s, q3942, Self::r_LI));
                restore_if_failed!(self, q3942, sv3943);
                n3289 = q3942;
            }
            if n3289 < 0 {
                seq_start!(self, q3966 = r3287, sv3967);
                q3966 = self.and_ahead(s, q3966, Self::r_PEhO);
                if q3966 >= 0 {
                    let sa3977 = self.ast_checkpoint();
                    let (r3973, k3974) = self.repeat(s, q3966, Self::r_sa_word);
                    if k3974 < 1 {
                        self.ast_restore(sa3977);
                    }
                    q3966 = if k3974 >= 1 { r3973 } else { -1 };
                }
                step!(q3966 = self.r_SA(s, q3966));
                step!(q3966 = optional!(self, s, q3966, r_spaces));
                step!(q3966 = self.and_ahead(s, q3966, Self::r_PEhO));
                restore_if_failed!(self, q3966, sv3967);
                n3289 = q3966;
            }
            if n3289 < 0 {
                seq_start!(self, q3990 = r3287, sv3991);
                q3990 = self.and_ahead(s, q3990, Self::r_VEI);
                if q3990 >= 0 {
                    let sa4001 = self.ast_checkpoint();
                    let (r3997, k3998) = self.repeat(s, q3990, Self::r_sa_word);
                    if k3998 < 1 {
                        self.ast_restore(sa4001);
                    }
                    q3990 = if k3998 >= 1 { r3997 } else { -1 };
                }
                step!(q3990 = self.r_SA(s, q3990));
                step!(q3990 = optional!(self, s, q3990, r_spaces));
                step!(q3990 = self.and_ahead(s, q3990, Self::r_VEI));
                restore_if_failed!(self, q3990, sv3991);
                n3289 = q3990;
            }
            if n3289 < 0 {
                seq_start!(self, q4014 = r3287, sv4015);
                q4014 = self.and_ahead(s, q4014, Self::r_NUhI);
                if q4014 >= 0 {
                    let sa4025 = self.ast_checkpoint();
                    let (r4021, k4022) = self.repeat(s, q4014, Self::r_sa_word);
                    if k4022 < 1 {
                        self.ast_restore(sa4025);
                    }
                    q4014 = if k4022 >= 1 { r4021 } else { -1 };
                }
                step!(q4014 = self.r_SA(s, q4014));
                step!(q4014 = optional!(self, s, q4014, r_spaces));
                step!(q4014 = self.and_ahead(s, q4014, Self::r_NUhI));
                restore_if_failed!(self, q4014, sv4015);
                n3289 = q4014;
            }
            if n3289 < 0 {
                seq_start!(self, q4038 = r3287, sv4039);
                q4038 = self.and_ahead(s, q4038, Self::r_FIhO);
                if q4038 >= 0 {
                    let sa4049 = self.ast_checkpoint();
                    let (r4045, k4046) = self.repeat(s, q4038, Self::r_sa_word);
                    if k4046 < 1 {
                        self.ast_restore(sa4049);
                    }
                    q4038 = if k4046 >= 1 { r4045 } else { -1 };
                }
                step!(q4038 = self.r_SA(s, q4038));
                step!(q4038 = optional!(self, s, q4038, r_spaces));
                step!(q4038 = self.and_ahead(s, q4038, Self::r_FIhO));
                restore_if_failed!(self, q4038, sv4039);
                n3289 = q4038;
            }
            if n3289 < 0 {
                seq_start!(self, q4062 = r3287, sv4063);
                q4062 = self.and_ahead(s, q4062, Self::r_TUhE);
                if q4062 >= 0 {
                    let sa4073 = self.ast_checkpoint();
                    let (r4069, k4070) = self.repeat(s, q4062, Self::r_sa_word);
                    if k4070 < 1 {
                        self.ast_restore(sa4073);
                    }
                    q4062 = if k4070 >= 1 { r4069 } else { -1 };
                }
                step!(q4062 = self.r_SA(s, q4062));
                step!(q4062 = optional!(self, s, q4062, r_spaces));
                step!(q4062 = self.and_ahead(s, q4062, Self::r_TUhE));
                restore_if_failed!(self, q4062, sv4063);
                n3289 = q4062;
            }
            if n3289 < 0 || n3289 == r3287 {
                self.ast_restore(sv3290);
                break;
            }
            r3287 = n3289;
            k3288 += 1;
        }
        if k3288 < 1 {
            self.ast_restore(sa3291);
        }
        let res = if k3288 >= 1 { r3287 } else { -1 };
        self.ast_finish(160, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    fn si_unclosed_index(&self, pos: i32) -> Option<usize> {
        let known = self.si_unclosed.get(..self.si_unclosed_len)?;
        known.binary_search(&pos).ok()
    }
    /// `si_clause` の終了位置を、再帰せずに求める（#123）。
    ///
    /// `(erasable_clause si_clause? SI spaces?)+` は、`erasable_clause` を開き括弧、`SI` を
    /// 閉じ括弧とみなした、釣り合いの取れた最長の並びと同じである。閉じないまま残る語からは
    /// `si_clause` が始まらないので、覚えておき、次の語からの走査を省く。
    fn si_extent(&mut self, s: &[u8], pos: i32) -> i32 {
        // 前から分かっている語のうち後ろにあるものを残し、空いた枠で今回の分を覚える。
        let behind = self
            .si_unclosed
            .get(..self.si_unclosed_len)
            .map_or(0, |known| known.iter().filter(|&&q| q > pos).count());
        let mut found = SiOpen::new(SI_UNCLOSED.saturating_sub(behind));
        let mut open = 0usize;
        let mut nest = 0usize;
        let mut end = -1;
        let mut p = pos;
        let mut known = None;
        // 開いた数が SI の数を上回った分だけ、外側の語は閉じない。開いた語の半分以上がそう分かるまで
        // 続けるので、次に分からない語から走査し直しても、合計の作業量は 2 乗にならない。
        let enough = self.si_count.saturating_mul(2).saturating_add(SI_UNCLOSED);
        while p <= self.last_si && open < enough {
            if !self.charge_work() {
                return -1;
            }
            // 閉じないと分かっている語に来たら、それを囲む語も閉じない。
            known = self.si_unclosed_index(p);
            if known.is_some() {
                break;
            }
            let si = self.r_SI(s, p);
            if si < 0 {
                let next = self.r_erasable_clause(s, p);
                if next < 0 {
                    break;
                }
                found.push(open, p);
                open += 1;
                nest = nest.max(open);
                p = next;
            } else if open == 0 {
                break;
            } else {
                p = optional!(self, s, si, r_spaces);
                open -= 1;
                found.close(open);
                if open == 0 {
                    end = p;
                    // AST の記録は入れ子の数だけ再帰する。通常解析も同じ上限で止める。
                    if self.recursion_depth + nest > self.recursion_limit {
                        self.limit_error = Some(ParseLimit::RecursionLimit);
                    }
                }
            }
        }
        if self.limit_error.is_some() {
            return -1;
        }
        if open > 0 {
            if open >= enough {
                found.close(open - self.si_count);
            }
            // 見つけた語の後ろに、前から分かっている語（`p` 以降）を続ける。
            let old = known.and_then(|from| self.si_unclosed.get(from..self.si_unclosed_len));
            let mut len = found.len;
            for (slot, &q) in found.at.iter_mut().skip(len).zip(old.unwrap_or(&[])) {
                *slot = q;
                len += 1;
            }
            self.si_unclosed = found.at;
            self.si_unclosed_len = len;
        }
        end
    }
    pub(crate) fn r_si_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_si_clause_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_si_clause_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        if core::mem::take(&mut self.si_inner) {
            return self.si_record(s, pos, -1);
        }
        if pos > self.last_si {
            return -1;
        }
        // メモ表は枠の衝突で消えやすいので、直前の走査の結果は専用の配列でも確かめる。
        if self.si_unclosed_index(pos).is_some() {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 236);
        let end = self.lookahead(s, pos, Self::si_extent);
        if end < 0 || !self.ast_mode {
            return self.memo_finish(memo_idx, memo_key, end);
        }
        let res = self.si_record(s, pos, end);
        self.memo_finish(memo_idx, memo_key, res)
    }
    /// `si_extent` が成功した `si_clause` を記録する。
    ///
    /// 範囲の中の語はすべて閉じるので、内側の `si_clause`（`end` が負）は走査し直さず、
    /// 外側の語を閉じる SI に当たるまで項目を読む。段ごとに走査し直すと、入れ子の数だけ
    /// 作業量が増える。
    fn si_record(&mut self, s: &[u8], pos: i32, end: i32) -> i32 {
        let ast_mark = self.ast_begin(163, pos);
        let mut r = pos;
        while r < end || (end < 0 && self.lookahead(s, r, Self::r_SI) < 0) {
            seq_start!(self, q = r, mark);
            q = self.r_erasable_clause(s, q);
            if q >= 0 && self.lookahead(s, q, Self::r_SI) < 0 {
                self.si_inner = true;
                q = self.r_si_clause(s, q);
            }
            step!(q = self.r_SI(s, q));
            step!(q = optional!(self, s, q, r_spaces));
            restore_if_failed!(self, q, mark);
            if q < 0 {
                r = -1;
                break;
            }
            r = q;
        }
        self.ast_finish(163, r, ast_mark);
        r
    }
    pub(crate) fn r_erasable_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 156);
        seq_start!(self, q4103 = pos, sv4104);
        q4103 = self.not_ahead(s, q4103, Self::r_SI);
        step!(q4103 = self.not_ahead(s, q4103, Self::r_SU));
        if q4103 >= 0 {
            let mut t4113: i32 = -1;
            {
                let sv4173 = self.ast_checkpoint();
                let mut a4172 = self.r_zei_clause(s, q4103);
                if a4172 >= 0 {
                    // `zei_clause !BU`: a ZEI compound before BU belongs to `bu_clause`.
                    a4172 = self.not_ahead(s, a4172, Self::r_BU);
                }
                restore_if_failed!(self, a4172, sv4173);
                t4113 = a4172;
            }
            if t4113 < 0 {
                let sv4175 = self.ast_checkpoint();
                let a4174 = self.r_bu_clause(s, q4103);
                restore_if_failed!(self, a4174, sv4175);
                t4113 = a4174;
            }
            if t4113 < 0 {
                let sv4177 = self.ast_checkpoint();
                let a4176 = self.r_quote_word(s, q4103);
                restore_if_failed!(self, a4176, sv4177);
                t4113 = a4176;
            }
            if t4113 < 0 {
                seq_start!(self, q4178 = q4103, sv4179);
                q4178 = self.not_ahead(s, q4178, Self::r_ZO);
                step!(q4178 = self.not_ahead(s, q4178, Self::r_ZOI));
                step!(q4178 = self.not_ahead(s, q4178, Self::r_LOhU));
                step!(q4178 = self.r_any_word(s, q4178));
                restore_if_failed!(self, q4178, sv4179);
                t4113 = q4178;
            }
            q4103 = t4113;
        }
        restore_if_failed!(self, q4103, sv4104);
        let res = q4103;
        self.memo_finish(memo_idx, memo_key, res)
    }
    /// quote_word <- ZO initial_spaces? any_word / ZOI spaces? zoi_open zoi_word* zoi_close
    ///             / LOhU spaces? (!LEhU any_word)* LEhU spaces?
    pub(crate) fn r_quote_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut t4113: i32 = -1;
        seq_start!(self, q4116 = pos, sv4117);
        q4116 = self.r_ZO(s, q4116);
        step!(q4116 = optional!(self, s, q4116, r_initial_spaces));
        step!(q4116 = self.r_any_word(s, q4116));
        restore_if_failed!(self, q4116, sv4117);
        t4113 = q4116;
        if t4113 < 0 {
            seq_start!(self, q4127 = pos, sv4128);
            q4127 = self.r_ZOI(s, q4127);
            step!(q4127 = optional!(self, s, q4127, r_spaces));
            let mut zoi_delim: &[u8] = &[];
            if q4127 >= 0 {
                let (t4135, delim) = self.r_zoi_open(s, q4127);
                zoi_delim = delim;
                q4127 = t4135;
            }
            if q4127 >= 0 {
                let mut r4137: i32 = q4127;
                let sa4141 = self.ast_checkpoint();
                let mut k4138: i32 = 0;
                loop {
                    let sv4140 = self.ast_checkpoint();
                    let n4139 = self.r_zoi_word(s, r4137, zoi_delim);
                    if n4139 < 0 || n4139 == r4137 {
                        self.ast_restore(sv4140);
                        break;
                    }
                    r4137 = n4139;
                    k4138 += 1;
                }
                q4127 = r4137;
            }
            step!(q4127 = self.r_zoi_close(s, q4127, zoi_delim));
            restore_if_failed!(self, q4127, sv4128);
            t4113 = q4127;
        }
        if t4113 < 0 {
            seq_start!(self, q4145 = pos, sv4146);
            q4145 = self.r_LOhU(s, q4145);
            step!(q4145 = optional!(self, s, q4145, r_spaces));
            if q4145 >= 0 {
                let mut r4154: i32 = q4145;
                let sa4158 = self.ast_checkpoint();
                let mut k4155: i32 = 0;
                loop {
                    let sv4157 = self.ast_checkpoint();
                    seq_start!(self, q4159 = r4154, sv4160);
                    q4159 = self.not_ahead(s, q4159, Self::r_LEhU);
                    step!(q4159 = self.r_any_word(s, q4159));
                    restore_if_failed!(self, q4159, sv4160);
                    let n4156 = q4159;
                    if n4156 < 0 || n4156 == r4154 {
                        self.ast_restore(sv4157);
                        break;
                    }
                    r4154 = n4156;
                    k4155 += 1;
                }
                q4145 = r4154;
            }
            step!(q4145 = self.r_LEhU(s, q4145));
            step!(q4145 = optional!(self, s, q4145, r_spaces));
            restore_if_failed!(self, q4145, sv4146);
            t4113 = q4145;
        }
        t4113
    }
    /// zei_base <- quote_word / !ZEI !BU !ZO !ZOI !LOhU any_word
    pub(crate) fn r_zei_base(&mut self, s: &[u8], pos: i32) -> i32 {
        let sv = self.ast_checkpoint();
        let q = self.r_quote_word(s, pos);
        if q >= 0 {
            return q;
        }
        self.ast_restore(sv);
        seq_start!(self, q2 = pos, sv2);
        q2 = self.not_ahead(s, q2, Self::r_ZEI);
        step!(q2 = self.not_ahead(s, q2, Self::r_BU));
        step!(q2 = self.not_ahead(s, q2, Self::r_ZO));
        step!(q2 = self.not_ahead(s, q2, Self::r_ZOI));
        step!(q2 = self.not_ahead(s, q2, Self::r_LOhU));
        step!(q2 = self.r_any_word(s, q2));
        restore_if_failed!(self, q2, sv2);
        q2
    }
    /// post_clause の `pre_clause BU`。
    pub(crate) fn bu_word_ahead(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bu {
            return -1;
        }
        let q = self.r_pre_clause(s, pos);
        if q < 0 {
            return -1;
        }
        self.r_BU(s, q)
    }
    /// zei_clause の繰り返し要素 `bu_tail? zei_tail`。
    fn zei_step(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q = pos, sv);
        q = optional!(self, s, q, r_bu_tail);
        step!(q = self.r_zei_tail(s, q));
        restore_if_failed!(self, q, sv);
        q
    }
    /// bu_clause の繰り返し要素 `zei_tail? bu_tail`。
    fn bu_step(&mut self, s: &[u8], pos: i32) -> i32 {
        seq_start!(self, q = pos, sv);
        q = optional!(self, s, q, r_zei_tail);
        step!(q = self.r_bu_tail(s, q));
        restore_if_failed!(self, q, sv);
        q
    }
    pub(crate) fn r_faho_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 157);
        let mut r4193: i32 = pos;
        seq_start!(self, q4197 = r4193, sv4198);
        q4197 = self.r_FAhO_clause(s, q4197);
        if q4197 >= 0 {
            let mut r4201: i32 = q4197;
            let sa4205 = self.ast_checkpoint();
            let mut k4202: i32 = 0;
            loop {
                let sv4204 = self.ast_checkpoint();
                seq_start!(self, q4206 = r4201, sv4207);
                q4206 = self.not_ahead(s, q4206, Self::r_EOF);
                if q4206 >= 0 {
                    let t4212: i32 = if (q4206 as usize) < s.len() {
                        q4206 + 1
                    } else {
                        -1
                    };
                    q4206 = t4212;
                }
                restore_if_failed!(self, q4206, sv4207);
                let n4203 = q4206;
                if n4203 < 0 || n4203 == r4201 {
                    self.ast_restore(sv4204);
                    break;
                }
                r4201 = n4203;
                k4202 += 1;
            }
            q4197 = r4201;
        }
        restore_if_failed!(self, q4197, sv4198);
        let n4195 = q4197;
        let res = if n4195 >= 0 { n4195 } else { r4193 };
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_lojban_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 194);
        let mut res: i32 = -1;
        let sv4214 = self.ast_checkpoint();
        let a4213 = self.r_CMEVLA(s, pos);
        restore_if_failed!(self, a4213, sv4214);
        res = a4213;
        if res < 0 {
            let sv4216 = self.ast_checkpoint();
            let a4215 = self.r_CMAVO(s, pos);
            restore_if_failed!(self, a4215, sv4216);
            res = a4215;
        }
        if res < 0 {
            let sv4218 = self.ast_checkpoint();
            let a4217 = self.r_BRIVLA(s, pos);
            restore_if_failed!(self, a4217, sv4218);
            res = a4217;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    // Atomic lexical AST nodes: recognize with recording disabled (memoization
    // remains available), then emit exactly one enter/exit pair in the caller's
    // mode. Internal lexical matches and lookahead must not become children.
    pub(crate) fn r_any_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_any_word_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 {
            self.ast_push_leaf(126, pos, res);
        }
        res
    }
    pub(crate) fn r_any_word_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 135);
        seq_start!(self, q4219 = pos, sv4220);
        let mut t4221 = self.r_lojban_word(s, q4219);
        if t4221 < 0 {
            self.ast_restore(sv4220);
            // any_word <- (lojban_word / y+ &pause) spaces?
            let mut end = q4219;
            loop {
                let next = self.r_y(s, end);
                if next <= end {
                    break;
                }
                end = next;
            }
            if end > q4219 && self.r_pause(s, end) >= 0 {
                t4221 = end;
            }
        }
        q4219 = t4221;
        step!(q4219 = optional!(self, s, q4219, r_spaces));
        restore_if_failed!(self, q4219, sv4220);
        let res = q4219;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CMENE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 21);
        let res = self.r_CMEVLA_clause(s, pos);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CMEVLA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 23);
        seq_start!(self, q4227 = pos, sv4228);
        q4227 = self.r_pre_clause(s, q4227);
        step!(q4227 = self.r_CMEVLA(s, q4227));
        step!(q4227 = self.r_post_clause(s, q4227));
        restore_if_failed!(self, q4227, sv4228);
        let res = q4227;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CMEVLA(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_CMEVLA_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 {
            self.ast_push_leaf(16, pos, res);
        }
        res
    }
    pub(crate) fn r_CMEVLA_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 22);
        let res = self.r_cmevla(s, pos);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_BRIVLA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 11);
        seq_start!(self, q4304 = pos, sv4305);
        q4304 = self.r_pre_clause(s, q4304);
        if q4304 >= 0 {
            let mut t4307: i32 = -1;
            let sv4309 = self.ast_checkpoint();
            let a4308 = self.r_zei_clause(s, q4304);
            restore_if_failed!(self, a4308, sv4309);
            t4307 = a4308;
            if t4307 < 0 {
                let sv4311 = self.ast_checkpoint();
                let a4310 = self.r_BRIVLA(s, q4304);
                restore_if_failed!(self, a4310, sv4311);
                t4307 = a4310;
            }
            q4304 = t4307;
        }
        step!(q4304 = self.r_post_clause(s, q4304));
        restore_if_failed!(self, q4304, sv4305);
        let res = q4304;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_zei_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 300);
        let mut r4313: i32 = pos;
        let sa4317 = self.ast_checkpoint();
        let mut k4314: i32 = 0;
        loop {
            let sv4316 = self.ast_checkpoint();
            seq_start!(self, q4318 = r4313, sv4319);
            q4318 = self.r_ZEI(s, q4318);
            step!(q4318 = optional!(self, s, q4318, r_spaces));
            if q4318 >= 0 {
                // 右側の語も引用なら引用全体を 1 語とする（CLL 21 章 第 2 段階）。
                let sv4329 = self.ast_checkpoint();
                let q4330 = self.r_quote_word(s, q4318);
                if q4330 >= 0 {
                    q4318 = q4330;
                } else {
                    self.ast_restore(sv4329);
                    seq_start!(self, q4327 = q4318, sv4328);
                    q4327 = self.not_ahead(s, q4327, Self::r_ZEI);
                    step!(q4327 = self.not_ahead(s, q4327, Self::r_ZO));
                    step!(q4327 = self.not_ahead(s, q4327, Self::r_ZOI));
                    step!(q4327 = self.not_ahead(s, q4327, Self::r_LOhU));
                    step!(q4327 = self.r_any_word(s, q4327));
                    restore_if_failed!(self, q4327, sv4328);
                    q4318 = q4327;
                }
            }
            restore_if_failed!(self, q4318, sv4319);
            let n4315 = q4318;
            if n4315 < 0 || n4315 == r4313 {
                self.ast_restore(sv4316);
                break;
            }
            r4313 = n4315;
            k4314 += 1;
        }
        if k4314 < 1 {
            self.ast_restore(sa4317);
        }
        let res = if k4314 >= 1 { r4313 } else { -1 };
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_bu_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 143);
        let mut r4338: i32 = pos;
        let sa4342 = self.ast_checkpoint();
        let mut k4339: i32 = 0;
        loop {
            let sv4341 = self.ast_checkpoint();
            seq_start!(self, q4343 = r4338, sv4344);
            q4343 = self.r_BU(s, q4343);
            step!(q4343 = optional!(self, s, q4343, r_spaces));
            restore_if_failed!(self, q4343, sv4344);
            let n4340 = q4343;
            if n4340 < 0 || n4340 == r4338 {
                self.ast_restore(sv4341);
                break;
            }
            r4338 = n4340;
            k4339 += 1;
        }
        if k4339 < 1 {
            self.ast_restore(sa4342);
        }
        let res = if k4339 >= 1 { r4338 } else { -1 };
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_zei_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 299);
        let ast_mark = self.ast_begin(183, pos);
        seq_start!(self, q4351 = pos, sv4352);
        q4351 = self.r_zei_base(s, q4351);
        if q4351 >= 0 {
            let (end, count) = self.repeat(s, q4351, Self::zei_step);
            q4351 = if count >= 1 { end } else { -1 };
        }
        restore_if_failed!(self, q4351, sv4352);
        let res = q4351;
        self.ast_finish(183, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_BRIVLA(&mut self, s: &[u8], pos: i32) -> i32 {
        if !has_2_vowels_in_word(s, pos) {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 10);
        let mut res: i32 = -1;
        let sv4372 = self.ast_checkpoint();
        let a4371 = self.r_gismu(s, pos);
        restore_if_failed!(self, a4371, sv4372);
        res = a4371;
        if res < 0 {
            let sv4374 = self.ast_checkpoint();
            let a4373 = self.r_lujvo(s, pos);
            restore_if_failed!(self, a4373, sv4374);
            res = a4373;
        }
        if res < 0 {
            let sv4376 = self.ast_checkpoint();
            let a4375 = self.r_fuhivla(s, pos);
            restore_if_failed!(self, a4375, sv4376);
            res = a4375;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_gismu(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_gismu_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_gismu_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_gismu_impl_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 {
            self.ast_push_leaf(137, pos, res);
        }
        res
    }
    #[inline(never)]
    pub(crate) fn r_gismu_impl_recognize_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 170);
        seq_start!(self, q4377 = pos, sv4378);
        let mut t4379: i32 = -1;
        seq_start!(self, q4382 = q4377, sv4383);
        q4382 = self.r_initial_pair(s, q4382);
        step!(q4382 = self.r_stressed_vowel(s, q4382));
        restore_if_failed!(self, q4382, sv4383);
        t4379 = q4382;
        if t4379 < 0 {
            seq_start!(self, q4388 = q4377, sv4389);
            q4388 = self.r_consonant(s, q4388);
            step!(q4388 = self.r_stressed_vowel(s, q4388));
            step!(q4388 = self.r_consonant(s, q4388));
            restore_if_failed!(self, q4388, sv4389);
            t4379 = q4388;
        }
        q4377 = t4379;
        step!(q4377 = self.and_ahead(s, q4377, Self::r_final_syllable));
        step!(q4377 = self.r_consonant(s, q4377));
        step!(q4377 = self.r_vowel(s, q4377));
        step!(q4377 = self.and_ahead(s, q4377, Self::r_post_word));
        restore_if_failed!(self, q4377, sv4378);
        let res = q4377;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_lujvo(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_lujvo_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_lujvo_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_lujvo_impl_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 {
            self.ast_push_leaf(147, pos, res);
        }
        res
    }
    pub(crate) fn r_lujvo_impl_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        if !has_2_vowels_in_word(s, pos) {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 196);
        seq_start!(self, q4403 = pos, sv4404);
        q4403 = self.not_ahead(s, q4403, Self::r_gismu);
        step!(q4403 = self.not_ahead(s, q4403, Self::r_fuhivla));
        step!(q4403 = self.not_ahead(s, q4403, Self::r_cmavo));
        step!(q4403 = self.repeat(s, q4403, Self::r_initial_rafsi).0);
        if q4403 >= 0 {
            let mut t4423: i32 = -1;
            let sv4425 = self.ast_checkpoint();
            let a4424 = self.r_brivla_core(s, q4403);
            restore_if_failed!(self, a4424, sv4425);
            t4423 = a4424;
            q4403 = t4423;
        }
        step!(q4403 = self.and_ahead(s, q4403, Self::r_post_word));
        restore_if_failed!(self, q4403, sv4404);
        let res = q4403;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_fuhivla(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_fuhivla_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_fuhivla_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_fuhivla_impl_recognize(s, pos);
        self.ast_mode = record;
        if record && res >= 0 {
            self.ast_push_leaf(132, pos, res);
        }
        res
    }
    pub(crate) fn r_fuhivla_impl_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        if !has_2_vowels_in_word(s, pos) {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 164);
        seq_start!(self, q4440 = pos, sv4441);
        q4440 = self.and_ahead(s, q4440, Self::r_has_cluster_in_5);
        step!(q4440 = self.r_fuhivla_head(s, q4440));
        step!(q4440 = self.r_stressed_syllable(s, q4440));
        step!(q4440 = self.repeat(s, q4440, Self::r_consonantal_syllable).0);
        step!(q4440 = self.r_final_syllable(s, q4440));
        step!(q4440 = self.and_ahead(s, q4440, Self::r_post_word));
        restore_if_failed!(self, q4440, sv4441);
        let res = q4440;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_fuhivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 165);
        seq_start!(self, q4520 = pos, sv4521);
        q4520 = self.not_ahead(s, q4520, Self::r_rafsi_string);
        step!(q4520 = self.r_brivla_head(s, q4520));
        restore_if_failed!(self, q4520, sv4521);
        let res = q4520;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_brivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 141);
        seq_start!(self, q4527 = pos, sv4528);
        q4527 = self.not_ahead(s, q4527, Self::r_cmavo);
        step!(q4527 = self.not_ahead(s, q4527, Self::r_slinkuhi));
        step!(q4527 = self.not_ahead(s, q4527, Self::r_h));
        // `!(s x)`: no word-initial sx- (#114). Commas may precede each letter.
        if q4527 >= 0 {
            let p = skip_commas(s, q4527 as usize);
            if (at(s, p) | 32) == b's' && (at(s, skip_commas(s, p + 1)) | 32) == b'x' {
                q4527 = -1;
            }
        }
        step!(q4527 = self.and_ahead(s, q4527, Self::r_onset));
        step!(q4527 = self.repeat(s, q4527, Self::r_unstressed_syllable).0);
        restore_if_failed!(self, q4527, sv4528);
        let res = q4527;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_brivla_core(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 140);
        let mut res: i32 = -1;
        let sv4552 = self.ast_checkpoint();
        let a4551 = self.r_fuhivla(s, pos);
        restore_if_failed!(self, a4551, sv4552);
        res = a4551;
        if res < 0 {
            let sv4554 = self.ast_checkpoint();
            let a4553 = self.r_gismu(s, pos);
            restore_if_failed!(self, a4553, sv4554);
            res = a4553;
        }
        if res < 0 {
            let sv4556 = self.ast_checkpoint();
            let a4555 = self.r_CVV_final_rafsi(s, pos);
            restore_if_failed!(self, a4555, sv4556);
            res = a4555;
        }
        if res < 0 {
            seq_start!(self, q4559 = pos, sv4560);
            q4559 = self.r_stressed_brivla_rafsi(s, q4559);
            step!(q4559 = self.r_short_final_rafsi(s, q4559));
            restore_if_failed!(self, q4559, sv4560);
            res = q4559;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_slinkuhi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 238);
        seq_start!(self, q4563 = pos, sv4564);
        q4563 = self.not_ahead(s, q4563, Self::r_rafsi_string);
        step!(q4563 = self.r_consonant(s, q4563));
        step!(q4563 = self.r_rafsi_string(s, q4563));
        restore_if_failed!(self, q4563, sv4564);
        let res = q4563;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_rafsi_string(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_rafsi_string_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_rafsi_string_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 220);
        seq_start!(self, q4571 = pos, sv4572);
        let mut r4574: i32 = q4571;
        let sa4578 = self.ast_checkpoint();
        let mut k4575: i32 = 0;
        loop {
            let sv4577 = self.ast_checkpoint();
            let mut n4576: i32 = -1;
            let sv4580 = self.ast_checkpoint();
            let a4579 = self.r_y_rafsi(s, r4574);
            restore_if_failed!(self, a4579, sv4580);
            n4576 = a4579;
            if n4576 < 0 {
                let sv4582 = self.ast_checkpoint();
                let a4581 = self.r_y_less_rafsi(s, r4574);
                restore_if_failed!(self, a4581, sv4582);
                n4576 = a4581;
            }
            if n4576 < 0 || n4576 == r4574 {
                self.ast_restore(sv4577);
                break;
            }
            r4574 = n4576;
            k4575 += 1;
        }
        q4571 = r4574;
        if q4571 >= 0 {
            let mut t4583: i32 = -1;
            let sv4585 = self.ast_checkpoint();
            let a4584 = self.r_gismu(s, q4571);
            restore_if_failed!(self, a4584, sv4585);
            t4583 = a4584;
            if t4583 < 0 {
                let sv4587 = self.ast_checkpoint();
                let a4586 = self.r_CVV_final_rafsi(s, q4571);
                restore_if_failed!(self, a4586, sv4587);
                t4583 = a4586;
            }
            if t4583 < 0 {
                seq_start!(self, q4590 = q4571, sv4591);
                q4590 = self.r_stressed_brivla_rafsi(s, q4590);
                if q4590 >= 0 {
                    let mut t4593: i32 = -1;
                    let sv4595 = self.ast_checkpoint();
                    let a4594 = self.r_gismu(s, q4590);
                    restore_if_failed!(self, a4594, sv4595);
                    t4593 = a4594;
                    if t4593 < 0 {
                        let sv4597 = self.ast_checkpoint();
                        let a4596 = self.r_CVV_final_rafsi(s, q4590);
                        restore_if_failed!(self, a4596, sv4597);
                        t4593 = a4596;
                    }
                    if t4593 < 0 {
                        let sv4599 = self.ast_checkpoint();
                        let a4598 = self.r_short_final_rafsi(s, q4590);
                        restore_if_failed!(self, a4598, sv4599);
                        t4593 = a4598;
                    }
                    q4590 = t4593;
                }
                restore_if_failed!(self, q4590, sv4591);
                t4583 = q4590;
            }
            q4571 = t4583;
        }
        step!(q4571 = self.and_ahead(s, q4571, Self::r_post_word));
        restore_if_failed!(self, q4571, sv4572);
        let res = q4571;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_brivla_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 253);
        let mut res: i32 = -1;
        let sv4607 = self.ast_checkpoint();
        let a4606 = self.r_stressed_y_rafsi(s, pos);
        restore_if_failed!(self, a4606, sv4607);
        res = a4606;
        if res < 0 {
            let sv4609 = self.ast_checkpoint();
            let a4608 = self.r_stressed_y_less_rafsi(s, pos);
            restore_if_failed!(self, a4608, sv4609);
            res = a4608;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_y_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 259);
        seq_start!(self, q4610 = pos, sv4611);
        let mut t4612: i32 = -1;
        let sv4614 = self.ast_checkpoint();
        let a4613 = self.r_stressed_long_rafsi(s, q4610);
        restore_if_failed!(self, a4613, sv4614);
        t4612 = a4613;
        if t4612 < 0 {
            let sv4616 = self.ast_checkpoint();
            let a4615 = self.r_stressed_CVC_rafsi(s, q4610);
            restore_if_failed!(self, a4615, sv4616);
            t4612 = a4615;
        }
        q4610 = t4612;
        step!(q4610 = self.r_y(s, q4610));
        restore_if_failed!(self, q4610, sv4611);
        let res = q4610;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_y_less_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 258);
        let mut res: i32 = -1;
        seq_start!(self, q4620 = pos, sv4621);
        q4620 = self.r_stressed_CVC_rafsi(s, q4620);
        step!(q4620 = self.not_ahead(s, q4620, Self::r_y));
        restore_if_failed!(self, q4620, sv4621);
        res = q4620;
        if res < 0 {
            let sv4628 = self.ast_checkpoint();
            let a4627 = self.r_stressed_CCV_rafsi(s, pos);
            restore_if_failed!(self, a4627, sv4628);
            res = a4627;
        }
        if res < 0 {
            let sv4630 = self.ast_checkpoint();
            let a4629 = self.r_stressed_CVV_rafsi(s, pos);
            restore_if_failed!(self, a4629, sv4630);
            res = a4629;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_long_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 255);
        let mut res: i32 = -1;
        seq_start!(self, q4633 = pos, sv4634);
        q4633 = self.r_initial_pair(s, q4633);
        step!(q4633 = self.r_stressed_vowel(s, q4633));
        step!(q4633 = self.r_consonant(s, q4633));
        restore_if_failed!(self, q4633, sv4634);
        res = q4633;
        if res < 0 {
            seq_start!(self, q4640 = pos, sv4641);
            q4640 = self.r_consonant(s, q4640);
            step!(q4640 = self.r_stressed_vowel(s, q4640));
            step!(q4640 = self.r_consonant(s, q4640));
            step!(q4640 = self.r_consonant(s, q4640));
            restore_if_failed!(self, q4640, sv4641);
            res = q4640;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_CVC_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 251);
        seq_start!(self, q4646 = pos, sv4647);
        q4646 = self.r_consonant(s, q4646);
        step!(q4646 = self.r_stressed_vowel(s, q4646));
        step!(q4646 = self.r_consonant(s, q4646));
        restore_if_failed!(self, q4646, sv4647);
        let res = q4646;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_CCV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 250);
        seq_start!(self, q4651 = pos, sv4652);
        q4651 = self.r_initial_pair(s, q4651);
        step!(q4651 = self.r_stressed_vowel(s, q4651));
        restore_if_failed!(self, q4651, sv4652);
        let res = q4651;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_CVV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 252);
        seq_start!(self, q4655 = pos, sv4656);
        q4655 = self.r_consonant(s, q4655);
        if q4655 >= 0 {
            let mut t4658: i32 = -1;
            seq_start!(self, q4661 = q4655, sv4662);
            q4661 = self.r_unstressed_vowel(s, q4661);
            step!(q4661 = self.r_h(s, q4661));
            step!(q4661 = self.r_stressed_vowel(s, q4661));
            restore_if_failed!(self, q4661, sv4662);
            t4658 = q4661;
            if t4658 < 0 {
                let sv4667 = self.ast_checkpoint();
                let a4666 = self.r_stressed_diphthong(s, q4655);
                restore_if_failed!(self, a4666, sv4667);
                t4658 = a4666;
            }
            q4655 = t4658;
        }
        step!(q4655 = optional!(self, s, q4655, r_r_hyphen));
        restore_if_failed!(self, q4655, sv4656);
        let res = q4655;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_y_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 297);
        seq_start!(self, q4673 = pos, sv4674);
        let mut t4675: i32 = -1;
        let sv4677 = self.ast_checkpoint();
        let a4676 = self.r_long_rafsi(s, q4673);
        restore_if_failed!(self, a4676, sv4677);
        t4675 = a4676;
        if t4675 < 0 {
            let sv4679 = self.ast_checkpoint();
            let a4678 = self.r_CVC_rafsi(s, q4673);
            restore_if_failed!(self, a4678, sv4679);
            t4675 = a4678;
        }
        q4673 = t4675;
        step!(q4673 = self.r_y(s, q4673));
        step!(q4673 = optional!(self, s, q4673, r_h));
        restore_if_failed!(self, q4673, sv4674);
        let res = q4673;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_y_less_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 295);
        seq_start!(self, q4686 = pos, sv4687);
        q4686 = self.not_ahead(s, q4686, Self::r_y_rafsi);
        step!(q4686 = self.not_ahead(s, q4686, Self::r_stressed_y_rafsi));
        step!(q4686 = self.not_ahead(s, q4686, Self::r_stressed_y_less_rafsi));
        if q4686 >= 0 {
            let mut t4700: i32 = -1;
            let sv4702 = self.ast_checkpoint();
            let a4701 = self.r_CVC_rafsi(s, q4686);
            restore_if_failed!(self, a4701, sv4702);
            t4700 = a4701;
            if t4700 < 0 {
                let sv4704 = self.ast_checkpoint();
                let a4703 = self.r_CCV_rafsi(s, q4686);
                restore_if_failed!(self, a4703, sv4704);
                t4700 = a4703;
            }
            if t4700 < 0 {
                let sv4706 = self.ast_checkpoint();
                let a4705 = self.r_CVV_rafsi(s, q4686);
                restore_if_failed!(self, a4705, sv4706);
                t4700 = a4705;
            }
            q4686 = t4700;
        }
        restore_if_failed!(self, q4686, sv4687);
        let res = q4686;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_long_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 195);
        let mut res: i32 = -1;
        seq_start!(self, q4709 = pos, sv4710);
        q4709 = self.r_initial_pair(s, q4709);
        step!(q4709 = self.r_unstressed_vowel(s, q4709));
        step!(q4709 = self.r_consonant(s, q4709));
        restore_if_failed!(self, q4709, sv4710);
        res = q4709;
        if res < 0 {
            seq_start!(self, q4716 = pos, sv4717);
            q4716 = self.r_consonant(s, q4716);
            step!(q4716 = self.r_unstressed_vowel(s, q4716));
            step!(q4716 = self.r_consonant(s, q4716));
            step!(q4716 = self.r_consonant(s, q4716));
            restore_if_failed!(self, q4716, sv4717);
            res = q4716;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CVC_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 28);
        seq_start!(self, q4722 = pos, sv4723);
        q4722 = self.r_consonant(s, q4722);
        step!(q4722 = self.r_unstressed_vowel(s, q4722));
        step!(q4722 = self.r_consonant(s, q4722));
        restore_if_failed!(self, q4722, sv4723);
        let res = q4722;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CCV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 17);
        seq_start!(self, q4727 = pos, sv4728);
        q4727 = self.r_initial_pair(s, q4727);
        step!(q4727 = self.r_unstressed_vowel(s, q4727));
        restore_if_failed!(self, q4727, sv4728);
        let res = q4727;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CVV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 31);
        seq_start!(self, q4731 = pos, sv4732);
        q4731 = self.r_consonant(s, q4731);
        if q4731 >= 0 {
            let mut t4734: i32 = -1;
            seq_start!(self, q4737 = q4731, sv4738);
            q4737 = self.r_unstressed_vowel(s, q4737);
            step!(q4737 = self.r_h(s, q4737));
            step!(q4737 = self.r_unstressed_vowel(s, q4737));
            restore_if_failed!(self, q4737, sv4738);
            t4734 = q4737;
            if t4734 < 0 {
                let sv4743 = self.ast_checkpoint();
                let a4742 = self.r_unstressed_diphthong(s, q4731);
                restore_if_failed!(self, a4742, sv4743);
                t4734 = a4742;
            }
            q4731 = t4734;
        }
        step!(q4731 = optional!(self, s, q4731, r_r_hyphen));
        restore_if_failed!(self, q4731, sv4732);
        let res = q4731;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CVV_final_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 30);
        seq_start!(self, q4749 = pos, sv4750);
        q4749 = self.r_consonant(s, q4749);
        if q4749 >= 0 {
            let mut t4752: i32 = -1;
            seq_start!(self, q4755 = q4749, sv4756);
            q4755 = self.r_stressed_vowel(s, q4755);
            step!(q4755 = self.r_h(s, q4755));
            step!(q4755 = self.r_unstressed_vowel(s, q4755));
            restore_if_failed!(self, q4755, sv4756);
            t4752 = q4755;
            q4749 = t4752;
        }
        step!(q4749 = self.and_ahead(s, q4749, Self::r_post_word));
        restore_if_failed!(self, q4749, sv4750);
        let res = q4749;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_r_hyphen(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 219);
        let mut res: i32 = -1;
        seq_start!(self, q4768 = pos, sv4769);
        let t4770: i32 = letter_after_commas(s, q4768, b'r');
        q4768 = t4770;
        if q4768 >= 0 {
            let sv4773 = self.ast_checkpoint();
            let sm4774 = self.ast_mode;
            self.ast_mode = false;
            let l4772: i32 = letter_after_commas(s, q4768, b'r');
            self.ast_mode = sm4774;
            self.ast_restore(sv4773);
            q4768 = if l4772 < 0 { q4768 } else { -1 };
        }
        step!(q4768 = self.and_ahead(s, q4768, Self::r_consonant));
        restore_if_failed!(self, q4768, sv4769);
        res = q4768;
        if res < 0 {
            seq_start!(self, q4781 = pos, sv4782);
            let t4783: i32 = letter_after_commas(s, q4781, b'n');
            q4781 = t4783;
            if q4781 >= 0 {
                let sv4786 = self.ast_checkpoint();
                let sm4787 = self.ast_mode;
                self.ast_mode = false;
                let l4785: i32 = letter_after_commas(s, q4781, b'r');
                self.ast_mode = sm4787;
                self.ast_restore(sv4786);
                q4781 = if l4785 >= 0 { q4781 } else { -1 };
            }
            restore_if_failed!(self, q4781, sv4782);
            res = q4781;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_CMAVO(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_CMAVO_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_CVCy_lujvo(&mut self, s: &[u8], pos: i32) -> i32 {
        let c1 = self.r_consonant(s, pos);
        if c1 < 0 {
            return -1;
        }
        let v1 = self.r_vowel(s, c1);
        if v1 < 0 {
            return -1;
        }
        let c2 = self.r_consonant(s, v1);
        if c2 < 0 {
            return -1;
        }
        if self.r_y(s, c2) < 0 {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 29);
        let mut res: i32 = -1;
        seq_start!(self, q4858 = pos, sv4859);
        q4858 = self.r_CVC_rafsi(s, q4858);
        step!(q4858 = self.r_y(s, q4858));
        step!(q4858 = optional!(self, s, q4858, r_h));
        step!(q4858 = self.repeat(s, q4858, Self::r_initial_rafsi).0);
        step!(q4858 = self.r_brivla_core(s, q4858));
        restore_if_failed!(self, q4858, sv4859);
        res = q4858;
        if res < 0 {
            seq_start!(self, q4876 = pos, sv4877);
            q4876 = self.r_stressed_CVC_rafsi(s, q4876);
            step!(q4876 = self.r_y(s, q4876));
            step!(q4876 = self.r_short_final_rafsi(s, q4876));
            restore_if_failed!(self, q4876, sv4877);
            res = q4876;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_initial_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 179);
        let mut res: i32 = -1;
        let sv4882 = self.ast_checkpoint();
        let a4881 = self.r_y_rafsi(s, pos);
        restore_if_failed!(self, a4881, sv4882);
        res = a4881;
        if res < 0 {
            seq_start!(self, q4885 = pos, sv4886);
            q4885 = self.not_ahead(s, q4885, Self::r_any_fuhivla_head);
            step!(q4885 = self.r_y_less_rafsi(s, q4885));
            step!(q4885 = self.not_ahead(s, q4885, Self::r_fuhivla));
            restore_if_failed!(self, q4885, sv4886);
            res = q4885;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_any_fuhivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 133);
        let res = self.r_fuhivla_head(s, pos);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_short_final_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_short_final_rafsi_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_short_final_rafsi_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 235);
        seq_start!(self, q4892 = pos, sv4893);
        q4892 = self.and_ahead(s, q4892, Self::r_final_syllable);
        if q4892 >= 0 {
            let mut t4898: i32 = -1;
            seq_start!(self, q4901 = q4892, sv4902);
            q4901 = self.r_consonant(s, q4901);
            step!(q4901 = self.r_falling_diphthong(s, q4901));
            restore_if_failed!(self, q4901, sv4902);
            t4898 = q4901;
            if t4898 < 0 {
                seq_start!(self, q4907 = q4892, sv4908);
                q4907 = self.r_initial_pair(s, q4907);
                step!(q4907 = self.r_vowel(s, q4907));
                restore_if_failed!(self, q4907, sv4908);
                t4898 = q4907;
            }
            q4892 = t4898;
        }
        step!(q4892 = self.and_ahead(s, q4892, Self::r_post_word));
        restore_if_failed!(self, q4892, sv4893);
        let res = q4892;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_final_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 159);
        seq_start!(self, q4915 = pos, sv4916);
        q4915 = self.r_onset(s, q4915);
        step!(q4915 = self.not_ahead(s, q4915, Self::r_y));
        step!(q4915 = self.not_ahead(s, q4915, Self::r_stressed));
        step!(q4915 = self.r_nucleus(s, q4915));
        step!(q4915 = self.not_ahead(s, q4915, Self::r_cmevla));
        step!(q4915 = self.and_ahead(s, q4915, Self::r_post_word));
        restore_if_failed!(self, q4915, sv4916);
        let res = q4915;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 256);
        let mut res: i32 = -1;
        seq_start!(self, q4937 = pos, sv4938);
        q4937 = self.and_ahead(s, q4937, Self::r_stressed);
        step!(q4937 = self.r_syllable(s, q4937));
        restore_if_failed!(self, q4937, sv4938);
        res = q4937;
        if res < 0 {
            seq_start!(self, q4946 = pos, sv4947);
            q4946 = self.r_syllable(s, q4946);
            step!(q4946 = self.and_ahead(s, q4946, Self::r_stress));
            restore_if_failed!(self, q4946, sv4947);
            res = q4946;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 254);
        let mut res: i32 = -1;
        seq_start!(self, q4955 = pos, sv4956);
        q4955 = self.and_ahead(s, q4955, Self::r_stressed);
        step!(q4955 = self.r_falling_diphthong(s, q4955));
        restore_if_failed!(self, q4955, sv4956);
        res = q4955;
        if res < 0 {
            seq_start!(self, q4964 = pos, sv4965);
            q4964 = self.r_falling_diphthong(s, q4964);
            step!(q4964 = self.and_ahead(s, q4964, Self::r_stress));
            restore_if_failed!(self, q4964, sv4965);
            res = q4964;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 257);
        let mut res: i32 = -1;
        seq_start!(self, q4973 = pos, sv4974);
        q4973 = self.and_ahead(s, q4973, Self::r_stressed);
        step!(q4973 = self.r_vowel(s, q4973));
        restore_if_failed!(self, q4973, sv4974);
        res = q4973;
        if res < 0 {
            seq_start!(self, q4982 = pos, sv4983);
            q4982 = self.r_vowel(s, q4982);
            step!(q4982 = self.and_ahead(s, q4982, Self::r_stress));
            restore_if_failed!(self, q4982, sv4983);
            res = q4982;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_unstressed_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 290);
        let mut res: i32 = -1;
        seq_start!(self, q4991 = pos, sv4992);
        q4991 = self.r_onset(s, q4991);
        step!(q4991 = self.not_ahead(s, q4991, Self::r_y));
        step!(q4991 = self.not_ahead(s, q4991, Self::r_stressed));
        step!(q4991 = self.r_nucleus(s, q4991));
        step!(q4991 = self.not_ahead(s, q4991, Self::r_stress));
        step!(q4991 = optional!(self, s, q4991, r_coda));
        restore_if_failed!(self, q4991, sv4992);
        res = q4991;
        if res < 0 {
            let sv5013 = self.ast_checkpoint();
            let a5012 = self.r_consonantal_syllable(s, pos);
            restore_if_failed!(self, a5012, sv5013);
            res = a5012;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_unstressed_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 289);
        seq_start!(self, q5014 = pos, sv5015);
        q5014 = self.not_ahead(s, q5014, Self::r_stressed);
        step!(q5014 = self.r_falling_diphthong(s, q5014));
        step!(q5014 = self.not_ahead(s, q5014, Self::r_stress));
        restore_if_failed!(self, q5014, sv5015);
        let res = q5014;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_unstressed_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 291);
        seq_start!(self, q5025 = pos, sv5026);
        q5025 = self.not_ahead(s, q5025, Self::r_stressed);
        step!(q5025 = self.r_vowel(s, q5025));
        step!(q5025 = self.not_ahead(s, q5025, Self::r_stress));
        restore_if_failed!(self, q5025, sv5026);
        let res = q5025;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stress(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 249);
        seq_start!(self, q5036 = pos, sv5037);
        let mut r5039: i32 = q5036;
        let sa5043 = self.ast_checkpoint();
        let mut k5040: i32 = 0;
        loop {
            let sv5042 = self.ast_checkpoint();
            seq_start!(self, q5044 = r5039, sv5045);
            q5044 = self.not_ahead(s, q5044, Self::r_syllable);
            if q5044 >= 0 {
                let mut t5050: i32 = -1;
                let sv5052 = self.ast_checkpoint();
                let a5051 = self.r_consonant(s, q5044);
                restore_if_failed!(self, a5051, sv5052);
                t5050 = a5051;
                if t5050 < 0 {
                    let sv5054 = self.ast_checkpoint();
                    let a5053 = self.r_glide(s, q5044);
                    restore_if_failed!(self, a5053, sv5054);
                    t5050 = a5053;
                }
                q5044 = t5050;
            }
            restore_if_failed!(self, q5044, sv5045);
            let n5041 = q5044;
            if n5041 < 0 || n5041 == r5039 {
                self.ast_restore(sv5042);
                break;
            }
            r5039 = n5041;
            k5040 += 1;
        }
        q5036 = r5039;
        step!(q5036 = optional!(self, s, q5036, r_y));
        step!(q5036 = self.r_syllable(s, q5036));
        step!(q5036 = self.r_pause(s, q5036));
        restore_if_failed!(self, q5036, sv5037);
        let res = q5036;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_any_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_any_syllable_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_any_syllable_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 134);
        let mut res: i32 = -1;
        seq_start!(self, q5064 = pos, sv5065);
        q5064 = optional!(self, s, q5064, r_onset);
        step!(q5064 = self.r_nucleus(s, q5064));
        step!(q5064 = optional!(self, s, q5064, r_coda));
        restore_if_failed!(self, q5064, sv5065);
        res = q5064;
        if res < 0 {
            let sv5078 = self.ast_checkpoint();
            let a5077 = self.r_consonantal_syllable(s, pos);
            restore_if_failed!(self, a5077, sv5078);
            res = a5077;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 271);
        seq_start!(self, q5079 = pos, sv5080);
        q5079 = self.r_onset(s, q5079);
        step!(q5079 = self.not_ahead(s, q5079, Self::r_y));
        step!(q5079 = self.r_nucleus(s, q5079));
        step!(q5079 = optional!(self, s, q5079, r_coda));
        restore_if_failed!(self, q5079, sv5080);
        let res = q5079;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_consonantal_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 153);
        seq_start!(self, q5092 = pos, sv5093);
        q5092 = self.r_consonant(s, q5092);
        step!(q5092 = self.and_ahead(s, q5092, Self::r_syllabic));
        step!(q5092 = self.r_coda(s, q5092));
        restore_if_failed!(self, q5092, sv5093);
        let res = q5092;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_coda(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 151);
        let mut res: i32 = -1;
        seq_start!(self, q5102 = pos, sv5103);
        q5102 = self.not_ahead(s, q5102, Self::r_any_syllable);
        step!(q5102 = self.r_consonant(s, q5102));
        step!(q5102 = self.not_ahead(s, q5102, Self::r_h));
        step!(q5102 = self.and_ahead(s, q5102, Self::r_any_syllable));
        restore_if_failed!(self, q5102, sv5103);
        res = q5102;
        if res < 0 {
            seq_start!(self, q5115 = pos, sv5116);
            q5115 = optional!(self, s, q5115, r_syllabic);
            step!(q5115 = optional!(self, s, q5115, r_consonant));
            step!(q5115 = self.and_ahead(s, q5115, Self::r_pause));
            restore_if_failed!(self, q5115, sv5116);
            res = q5115;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_spaces_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 243);
        let mut r5963: i32 = pos;
        let sa5967 = self.ast_checkpoint();
        let mut k5964: i32 = 0;
        loop {
            let sv5966 = self.ast_checkpoint();
            let mut n5965: i32 = -1;
            let sv5969 = self.ast_checkpoint();
            let a5968 = self.r_initial_spaces(s, r5963);
            restore_if_failed!(self, a5968, sv5969);
            n5965 = a5968;
            if n5965 < 0 {
                let sv5971 = self.ast_checkpoint();
                let a5970 = self.r_Y_clause(s, r5963);
                restore_if_failed!(self, a5970, sv5971);
                n5965 = a5970;
            }
            if n5965 < 0 || n5965 == r5963 {
                self.ast_restore(sv5966);
                break;
            }
            r5963 = n5965;
            k5964 += 1;
        }
        if k5964 < 1 {
            self.ast_restore(sa5967);
        }
        let res = if k5964 >= 1 { r5963 } else { -1 };
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_A_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_A, 0, 0)
    }
    #[inline(always)]
    pub(crate) fn r_BAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BAI, 1, 1)
    }
    #[inline(never)]
    pub(crate) fn r_BAhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 2);
        seq_start!(self, q5985 = pos, sv5986);
        q5985 = self.r_BAhE(s, q5985);
        if q5985 >= 0 {
            q5985 = optional!(self, s, q5985, r_spaces);
            q5985 = optional!(self, s, q5985, r_si_clause);
        }
        // 次の語も BAhE なら、2 つの否定先読みは必ず成功するので省く（#123）。先読みの
        // `pre_clause` は続く `BAhE_clause` の並びを読み、並びは「失敗した BAhE」か「ZEI も BU も
        // 続かない位置」で終わる。BAhE で始まる `sa_clause` はなく、`si_clause` は上で読み終えている。
        // 省かないと、語ごとに残りの並びを読み直し、メモ表からあふれると作業量が急に増える。
        if q5985 < 0 || self.lookahead(s, q5985, Self::r_BAhE) < 0 {
            step!(q5985 = self.not_ahead(s, q5985, Self::r_ZEI_clause));
            step!(q5985 = self.not_ahead(s, q5985, Self::bu_word_ahead));
        }
        restore_if_failed!(self, q5985, sv5986);
        let res = q5985;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_BE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BE, 3, 4)
    }
    #[inline(always)]
    pub(crate) fn r_BEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BEI, 4, 3)
    }
    #[inline(always)]
    pub(crate) fn r_BEhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BEhO, 5, 5)
    }
    #[inline(always)]
    pub(crate) fn r_BIhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BIhE, 6, 6)
    }
    #[inline(always)]
    pub(crate) fn r_BIhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BIhI, 7, 7)
    }
    #[inline(always)]
    pub(crate) fn r_BO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BO, 8, 9)
    }
    #[inline(always)]
    pub(crate) fn r_BOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_BOI, 9, 8)
    }
    #[inline(always)]
    pub(crate) fn r_BU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bu {
            return -1;
        }
        self.eval_selmao_clause(s, pos, SELMAO_BU, 10, 12)
    }
    #[inline(never)]
    pub(crate) fn r_BY_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 14);
        seq_start!(self, q6029 = pos, sv6030);
        q6029 = self.r_pre_clause(s, q6029);
        if q6029 >= 0 {
            let mut t6032: i32 = -1;
            let sv6034 = self.ast_checkpoint();
            let a6033 = self.r_bu_clause(s, q6029);
            restore_if_failed!(self, a6033, sv6034);
            t6032 = a6033;
            if t6032 < 0 {
                let sv6036 = self.ast_checkpoint();
                let a6035 = self.r_BY(s, q6029);
                restore_if_failed!(self, a6035, sv6036);
                t6032 = a6035;
            }
            if t6032 < 0 {
                let sv6038 = self.ast_checkpoint();
                let a6037 = self.r_ybu(s, q6029);
                restore_if_failed!(self, a6037, sv6038);
                t6032 = a6037;
            }
            q6029 = t6032;
        }
        step!(q6029 = self.r_post_clause(s, q6029));
        restore_if_failed!(self, q6029, sv6030);
        let res = q6029;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_bu_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 142);
        let ast_mark = self.ast_begin(128, pos);
        seq_start!(self, q6040 = pos, sv6041);
        q6040 = self.r_zei_base(s, q6040);
        if q6040 >= 0 {
            let (end, count) = self.repeat(s, q6040, Self::bu_step);
            q6040 = if count >= 1 { end } else { -1 };
        }
        restore_if_failed!(self, q6040, sv6041);
        let res = q6040;
        self.ast_finish(128, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_CAhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_CAhA, 13, 16)
    }
    #[inline(always)]
    pub(crate) fn r_CAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_CAI, 12, 15)
    }
    #[inline(always)]
    pub(crate) fn r_CEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_CEI, 14, 18)
    }
    #[inline(always)]
    pub(crate) fn r_CEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_CEhE, 15, 19)
    }
    #[inline(always)]
    pub(crate) fn r_CO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_CO, 17, 25)
    }
    #[inline(always)]
    pub(crate) fn r_COI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_COI, 18, 24)
    }
    #[inline(always)]
    pub(crate) fn r_CU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_CU, 19, 26)
    }
    #[inline(always)]
    pub(crate) fn r_CUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_CUhE, 20, 27)
    }
    #[inline(always)]
    pub(crate) fn r_DAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_DAhO, 21, 32)
    }
    #[inline(always)]
    pub(crate) fn r_DOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_DOI, 22, 33)
    }
    #[inline(always)]
    pub(crate) fn r_DOhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_DOhU, 23, 34)
    }
    #[inline(always)]
    pub(crate) fn r_FA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FA, 24, 35)
    }
    #[inline(always)]
    pub(crate) fn r_FAhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FAhA, 25, 36)
    }
    #[inline(always)]
    pub(crate) fn r_FAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FAhO, 26, 37)
    }
    #[inline(always)]
    pub(crate) fn r_FEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FEhE, 27, 38)
    }
    #[inline(always)]
    pub(crate) fn r_FEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FEhU, 28, 39)
    }
    #[inline(always)]
    pub(crate) fn r_FIhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FIhO, 29, 40)
    }
    #[inline(always)]
    pub(crate) fn r_FOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FOI, 30, 41)
    }
    #[inline(always)]
    pub(crate) fn r_FUhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FUhA, 31, 42)
    }
    #[inline(always)]
    pub(crate) fn r_FUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_FUhE {
                return -1;
            }
        }
        self.r_FUhE_clause_slow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_FUhE_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 43);
        seq_start!(self, q6155 = pos, sv6156);
        q6155 = self.r_pre_clause(s, q6155);
        step!(q6155 = self.r_FUhE(s, q6155));
        step!(q6155 = optional!(self, s, q6155, r_spaces));
        restore_if_failed!(self, q6155, sv6156);
        let res = q6155;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_FUhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_FUhO, 33, 44)
    }
    #[inline(always)]
    pub(crate) fn r_GA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GA, 34, 45)
    }
    #[inline(always)]
    pub(crate) fn r_GAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GAhO, 35, 46)
    }
    #[inline(always)]
    pub(crate) fn r_GEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GEhU, 36, 47)
    }
    #[inline(always)]
    pub(crate) fn r_GI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GI, 37, 48)
    }
    #[inline(always)]
    pub(crate) fn r_GIhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GIhA, 38, 49)
    }
    #[inline(always)]
    pub(crate) fn r_GOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GOI, 39, 50)
    }
    #[inline(always)]
    pub(crate) fn r_GOhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GOhA, 40, 52)
    }
    #[inline(always)]
    pub(crate) fn r_GUhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_GUhA, 41, 53)
    }
    #[inline(always)]
    pub(crate) fn r_I_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_I, 42, 54)
    }
    #[inline(always)]
    pub(crate) fn r_JA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_JA, 43, 56)
    }
    #[inline(always)]
    pub(crate) fn r_JAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_JAI, 44, 55)
    }
    #[inline(always)]
    pub(crate) fn r_JOhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_JOhI, 46, 58)
    }
    #[inline(always)]
    pub(crate) fn r_JOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_JOI, 45, 57)
    }
    #[inline(always)]
    pub(crate) fn r_KE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KE, 47, 60)
    }
    #[inline(always)]
    pub(crate) fn r_KEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KEhE, 49, 61)
    }
    #[inline(always)]
    pub(crate) fn r_KEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KEI, 48, 59)
    }
    #[inline(always)]
    pub(crate) fn r_KI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KI, 50, 62)
    }
    #[inline(always)]
    pub(crate) fn r_KOhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KOhA, 51, 63)
    }
    #[inline(always)]
    pub(crate) fn r_KU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KU, 52, 64)
    }
    #[inline(always)]
    pub(crate) fn r_KUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KUhE, 53, 65)
    }
    #[inline(always)]
    pub(crate) fn r_KUhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_KUhO, 54, 66)
    }
    #[inline(always)]
    pub(crate) fn r_LA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LA, 55, 68)
    }
    #[inline(always)]
    pub(crate) fn r_LAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LAhE, 57, 69)
    }
    #[inline(always)]
    pub(crate) fn r_LAU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LAU, 56, 67)
    }
    #[inline(always)]
    pub(crate) fn r_LE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LE, 58, 70)
    }
    #[inline(always)]
    pub(crate) fn r_LEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LEhU, 59, 71)
    }
    #[inline(always)]
    pub(crate) fn r_LI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LI, 60, 72)
    }
    #[inline(always)]
    pub(crate) fn r_LIhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LIhU, 61, 73)
    }
    #[inline(always)]
    pub(crate) fn r_LOhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LOhO, 62, 74)
    }
    #[inline(always)]
    pub(crate) fn r_LOhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_LOhU {
                return -1;
            }
        }
        self.r_LOhU_clause_slow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_LOhU_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 75);
        let ast_mark = self.ast_begin(64, pos);
        seq_start!(self, q6314 = pos, sv6315);
        q6314 = self.r_pre_clause(s, q6314);
        step!(q6314 = self.r_LOhU(s, q6314));
        step!(q6314 = optional!(self, s, q6314, r_spaces));
        if q6314 >= 0 {
            let mut r6324: i32 = q6314;
            let sa6328 = self.ast_checkpoint();
            let mut k6325: i32 = 0;
            loop {
                let sv6327 = self.ast_checkpoint();
                seq_start!(self, q6329 = r6324, sv6330);
                q6329 = self.not_ahead(s, q6329, Self::r_LEhU);
                step!(q6329 = self.r_any_word(s, q6329));
                restore_if_failed!(self, q6329, sv6330);
                let n6326 = q6329;
                if n6326 < 0 || n6326 == r6324 {
                    self.ast_restore(sv6327);
                    break;
                }
                r6324 = n6326;
                k6325 += 1;
            }
            q6314 = r6324;
        }
        step!(q6314 = self.r_LEhU_clause(s, q6314));
        step!(q6314 = self.r_post_clause(s, q6314));
        restore_if_failed!(self, q6314, sv6315);
        let res = q6314;
        self.ast_finish(64, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_LU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LU, 65, 76)
    }
    #[inline(always)]
    pub(crate) fn r_LUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_LUhU, 66, 77)
    }
    #[inline(always)]
    pub(crate) fn r_MAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_MAI, 67, 78)
    }
    #[inline(always)]
    pub(crate) fn r_MAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_MAhO, 68, 79)
    }
    #[inline(always)]
    pub(crate) fn r_ME_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ME, 69, 80)
    }
    #[inline(always)]
    pub(crate) fn r_MEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_MEhU, 70, 81)
    }
    #[inline(always)]
    pub(crate) fn r_MOhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_MOhE, 72, 83)
    }
    #[inline(always)]
    pub(crate) fn r_MOhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_MOhI, 73, 84)
    }
    #[inline(always)]
    pub(crate) fn r_MOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_MOI, 71, 82)
    }
    #[inline(always)]
    pub(crate) fn r_NA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NA, 74, 86)
    }
    #[inline(always)]
    pub(crate) fn r_NAI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NAI, 75, 85)
    }
    #[inline(always)]
    pub(crate) fn r_NAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NAhE, 76, 87)
    }
    #[inline(always)]
    pub(crate) fn r_NAhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NAhU, 77, 88)
    }
    #[inline(always)]
    pub(crate) fn r_NIhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NIhE, 78, 89)
    }
    #[inline(always)]
    pub(crate) fn r_NIhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NIhO, 79, 90)
    }
    #[inline(always)]
    pub(crate) fn r_NOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NOI, 80, 91)
    }
    #[inline(always)]
    pub(crate) fn r_NU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NU, 81, 92)
    }
    #[inline(always)]
    pub(crate) fn r_NUhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NUhA, 82, 93)
    }
    #[inline(always)]
    pub(crate) fn r_NUhI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NUhI, 83, 94)
    }
    #[inline(always)]
    pub(crate) fn r_NUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_NUhU, 84, 95)
    }
    #[inline(always)]
    pub(crate) fn r_PA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_PA, 85, 96)
    }
    #[inline(always)]
    pub(crate) fn r_PEhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_PEhE, 86, 97)
    }
    #[inline(always)]
    pub(crate) fn r_PEhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_PEhO, 87, 98)
    }
    #[inline(always)]
    pub(crate) fn r_PU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_PU, 88, 99)
    }
    #[inline(always)]
    pub(crate) fn r_RAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_RAhO, 89, 100)
    }
    #[inline(always)]
    pub(crate) fn r_ROI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ROI, 90, 101)
    }
    #[inline(always)]
    pub(crate) fn r_SE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_SE, 92, 103)
    }
    #[inline(always)]
    pub(crate) fn r_SEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_SEI, 93, 102)
    }
    #[inline(always)]
    pub(crate) fn r_SEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_SEhU, 94, 104)
    }
    #[inline(always)]
    pub(crate) fn r_SOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_SOI, 96, 105)
    }
    #[inline(always)]
    pub(crate) fn r_SU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_SU, 97, 106)
    }
    #[inline(always)]
    pub(crate) fn r_TAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_TAhE, 98, 107)
    }
    #[inline(always)]
    pub(crate) fn r_TEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_TEI, 99, 108)
    }
    #[inline(always)]
    pub(crate) fn r_TEhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_TEhU, 100, 109)
    }
    #[inline(always)]
    pub(crate) fn r_TO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_TO, 101, 111)
    }
    #[inline(always)]
    pub(crate) fn r_TOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_TOI, 102, 110)
    }
    #[inline(always)]
    pub(crate) fn r_TUhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_TUhE, 103, 112)
    }
    #[inline(always)]
    pub(crate) fn r_TUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_TUhU, 104, 113)
    }
    #[inline(always)]
    pub(crate) fn r_UI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_UI, 105, 114)
    }
    #[inline(always)]
    pub(crate) fn r_VA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VA, 106, 116)
    }
    #[inline(always)]
    pub(crate) fn r_VAU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VAU, 107, 115)
    }
    #[inline(always)]
    pub(crate) fn r_VEhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VEhA, 109, 118)
    }
    #[inline(always)]
    pub(crate) fn r_VEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VEI, 108, 117)
    }
    #[inline(always)]
    pub(crate) fn r_VEhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VEhO, 110, 119)
    }
    #[inline(always)]
    pub(crate) fn r_VIhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VIhA, 111, 120)
    }
    #[inline(always)]
    pub(crate) fn r_VUhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VUhO, 112, 121)
    }
    #[inline(always)]
    pub(crate) fn r_VUhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_VUhU, 113, 122)
    }
    #[inline(always)]
    pub(crate) fn r_XI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_XI, 114, 123)
    }
    #[inline(never)]
    pub(crate) fn r_Y_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 124);
        let ast_mark = self.ast_begin(115, pos);
        seq_start!(self, q6578 = pos, sv6579);
        let sa6585 = self.ast_checkpoint();
        let (r6581, k6582) = self.repeat(s, q6578, Self::r_y);
        if k6582 < 1 {
            self.ast_restore(sa6585);
        }
        q6578 = if k6582 >= 1 { r6581 } else { -1 };
        step!(q6578 = self.not_ahead(s, q6578, Self::r_h));
        step!(q6578 = self.not_ahead(s, q6578, Self::r_BU));
        step!(q6578 = self.and_ahead(s, q6578, Self::r_pause));
        step!(q6578 = optional!(self, s, q6578, r_initial_spaces));
        restore_if_failed!(self, q6578, sv6579);
        let res = q6578;
        self.ast_finish(115, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_ZAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ZAhO, 116, 125)
    }
    #[inline(always)]
    /// ZEI_clause <- pre_clause ZEI（後ろの post_clause は付けない。`da zei bu` の ZEI は BU を次の語にとる）。
    pub(crate) fn r_ZEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_zei {
            return -1;
        }
        let q = self.r_pre_clause(s, pos);
        if q < 0 {
            return -1;
        }
        self.eval_selmao(s, q, SELMAO_ZEI, 117)
    }
    #[inline(always)]
    pub(crate) fn r_ZEhA_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ZEhA, 118, 127)
    }
    #[inline(always)]
    pub(crate) fn r_ZI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ZI, 119, 128)
    }
    #[inline(always)]
    pub(crate) fn r_ZIhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ZIhE, 120, 129)
    }
    #[inline(always)]
    pub(crate) fn r_ZO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZO {
                return -1;
            }
        }
        self.r_ZO_clause_slow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_ZO_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 131);
        let ast_mark = self.ast_begin(124, pos);
        seq_start!(self, q6628 = pos, sv6629);
        q6628 = self.r_pre_clause(s, q6628);
        step!(q6628 = self.r_ZO(s, q6628));
        step!(q6628 = optional!(self, s, q6628, r_initial_spaces));
        step!(q6628 = self.r_any_word(s, q6628));
        step!(q6628 = self.r_post_clause(s, q6628));
        restore_if_failed!(self, q6628, sv6629);
        let res = q6628;
        self.ast_finish(124, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_ZOI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_ZOI {
                return -1;
            }
        }
        self.r_ZOI_clause_slow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_ZOI_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 130);
        let ast_mark = self.ast_begin(123, pos);
        seq_start!(self, q6639 = pos, sv6640);
        q6639 = self.r_pre_clause(s, q6639);
        step!(q6639 = self.r_ZOI(s, q6639));
        step!(q6639 = optional!(self, s, q6639, r_spaces));
        let mut zoi_delim: &[u8] = &[];
        if q6639 >= 0 {
            let (t6648, delim) = self.r_zoi_open(s, q6639);
            zoi_delim = delim;
            q6639 = t6648;
        }
        if q6639 >= 0 {
            let mut r6650: i32 = q6639;
            let sa6654 = self.ast_checkpoint();
            let mut k6651: i32 = 0;
            loop {
                let sv6653 = self.ast_checkpoint();
                let n6652 = self.r_zoi_word(s, r6650, zoi_delim);
                if n6652 < 0 || n6652 == r6650 {
                    self.ast_restore(sv6653);
                    break;
                }
                r6650 = n6652;
                k6651 += 1;
            }
            q6639 = r6650;
        }
        step!(q6639 = self.r_zoi_close(s, q6639, zoi_delim));
        step!(q6639 = self.r_post_clause(s, q6639));
        restore_if_failed!(self, q6639, sv6640);
        let res = q6639;
        self.ast_finish(123, res, ast_mark);
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_ZOhU_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ZOhU, 125, 132)
    }
    #[inline(always)]
    pub(crate) fn r_BEhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6662: i32 = pos;
        let sv6665 = self.ast_checkpoint();
        let n6664 = self.r_BEhO_clause(s, r6662);
        restore_if_failed!(self, n6664, sv6665);
        if n6664 >= 0 {
            n6664
        } else {
            r6662
        }
    }
    #[inline(always)]
    pub(crate) fn r_BOI_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6666: i32 = pos;
        let sv6669 = self.ast_checkpoint();
        let n6668 = self.r_BOI_clause(s, r6666);
        restore_if_failed!(self, n6668, sv6669);
        if n6668 >= 0 {
            n6668
        } else {
            r6666
        }
    }
    #[inline(always)]
    pub(crate) fn r_CU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6670: i32 = pos;
        let sv6673 = self.ast_checkpoint();
        let n6672 = self.r_CU_clause(s, r6670);
        restore_if_failed!(self, n6672, sv6673);
        if n6672 >= 0 {
            n6672
        } else {
            r6670
        }
    }
    #[inline(always)]
    pub(crate) fn r_DOhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6674: i32 = pos;
        let sv6677 = self.ast_checkpoint();
        let n6676 = self.r_DOhU_clause(s, r6674);
        restore_if_failed!(self, n6676, sv6677);
        if n6676 >= 0 {
            n6676
        } else {
            r6674
        }
    }
    #[inline(always)]
    pub(crate) fn r_FEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6678: i32 = pos;
        let sv6681 = self.ast_checkpoint();
        let n6680 = self.r_FEhU_clause(s, r6678);
        restore_if_failed!(self, n6680, sv6681);
        if n6680 >= 0 {
            n6680
        } else {
            r6678
        }
    }
    #[inline(always)]
    pub(crate) fn r_GEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6682: i32 = pos;
        let sv6685 = self.ast_checkpoint();
        let n6684 = self.r_GEhU_clause(s, r6682);
        restore_if_failed!(self, n6684, sv6685);
        if n6684 >= 0 {
            n6684
        } else {
            r6682
        }
    }
    #[inline(always)]
    pub(crate) fn r_KEI_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6686: i32 = pos;
        let sv6689 = self.ast_checkpoint();
        let n6688 = self.r_KEI_clause(s, r6686);
        restore_if_failed!(self, n6688, sv6689);
        if n6688 >= 0 {
            n6688
        } else {
            r6686
        }
    }
    #[inline(always)]
    pub(crate) fn r_KEhE_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6690: i32 = pos;
        let sv6693 = self.ast_checkpoint();
        let n6692 = self.r_KEhE_clause(s, r6690);
        restore_if_failed!(self, n6692, sv6693);
        if n6692 >= 0 {
            n6692
        } else {
            r6690
        }
    }
    #[inline(always)]
    pub(crate) fn r_KU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6694: i32 = pos;
        let sv6697 = self.ast_checkpoint();
        let n6696 = self.r_KU_clause(s, r6694);
        restore_if_failed!(self, n6696, sv6697);
        if n6696 >= 0 {
            n6696
        } else {
            r6694
        }
    }
    #[inline(always)]
    pub(crate) fn r_KUhE_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6698: i32 = pos;
        let sv6701 = self.ast_checkpoint();
        let n6700 = self.r_KUhE_clause(s, r6698);
        restore_if_failed!(self, n6700, sv6701);
        if n6700 >= 0 {
            n6700
        } else {
            r6698
        }
    }
    #[inline(always)]
    pub(crate) fn r_KUhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6702: i32 = pos;
        let sv6705 = self.ast_checkpoint();
        let n6704 = self.r_KUhO_clause(s, r6702);
        restore_if_failed!(self, n6704, sv6705);
        if n6704 >= 0 {
            n6704
        } else {
            r6702
        }
    }
    #[inline(always)]
    pub(crate) fn r_LIhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6706: i32 = pos;
        let sv6709 = self.ast_checkpoint();
        let n6708 = self.r_LIhU_clause(s, r6706);
        restore_if_failed!(self, n6708, sv6709);
        if n6708 >= 0 {
            n6708
        } else {
            r6706
        }
    }
    #[inline(always)]
    pub(crate) fn r_LOhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6710: i32 = pos;
        let sv6713 = self.ast_checkpoint();
        let n6712 = self.r_LOhO_clause(s, r6710);
        restore_if_failed!(self, n6712, sv6713);
        if n6712 >= 0 {
            n6712
        } else {
            r6710
        }
    }
    #[inline(always)]
    pub(crate) fn r_LUhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6714: i32 = pos;
        let sv6717 = self.ast_checkpoint();
        let n6716 = self.r_LUhU_clause(s, r6714);
        restore_if_failed!(self, n6716, sv6717);
        if n6716 >= 0 {
            n6716
        } else {
            r6714
        }
    }
    #[inline(always)]
    pub(crate) fn r_MEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6718: i32 = pos;
        let sv6721 = self.ast_checkpoint();
        let n6720 = self.r_MEhU_clause(s, r6718);
        restore_if_failed!(self, n6720, sv6721);
        if n6720 >= 0 {
            n6720
        } else {
            r6718
        }
    }
    #[inline(always)]
    pub(crate) fn r_NUhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6722: i32 = pos;
        let sv6725 = self.ast_checkpoint();
        let n6724 = self.r_NUhU_clause(s, r6722);
        restore_if_failed!(self, n6724, sv6725);
        if n6724 >= 0 {
            n6724
        } else {
            r6722
        }
    }
    #[inline(always)]
    pub(crate) fn r_SEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6726: i32 = pos;
        let sv6729 = self.ast_checkpoint();
        let n6728 = self.r_SEhU_clause(s, r6726);
        restore_if_failed!(self, n6728, sv6729);
        if n6728 >= 0 {
            n6728
        } else {
            r6726
        }
    }
    #[inline(always)]
    pub(crate) fn r_TEhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6730: i32 = pos;
        let sv6733 = self.ast_checkpoint();
        let n6732 = self.r_TEhU_clause(s, r6730);
        restore_if_failed!(self, n6732, sv6733);
        if n6732 >= 0 {
            n6732
        } else {
            r6730
        }
    }
    #[inline(always)]
    pub(crate) fn r_TOI_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6734: i32 = pos;
        let sv6737 = self.ast_checkpoint();
        let n6736 = self.r_TOI_clause(s, r6734);
        restore_if_failed!(self, n6736, sv6737);
        if n6736 >= 0 {
            n6736
        } else {
            r6734
        }
    }
    #[inline(always)]
    pub(crate) fn r_TUhU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6738: i32 = pos;
        let sv6741 = self.ast_checkpoint();
        let n6740 = self.r_TUhU_clause(s, r6738);
        restore_if_failed!(self, n6740, sv6741);
        if n6740 >= 0 {
            n6740
        } else {
            r6738
        }
    }
    #[inline(always)]
    pub(crate) fn r_VAU_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6742: i32 = pos;
        let sv6745 = self.ast_checkpoint();
        let n6744 = self.r_VAU_clause(s, r6742);
        restore_if_failed!(self, n6744, sv6745);
        if n6744 >= 0 {
            n6744
        } else {
            r6742
        }
    }
    #[inline(always)]
    pub(crate) fn r_VEhO_elidable(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut r6746: i32 = pos;
        let sv6749 = self.ast_checkpoint();
        let n6748 = self.r_VEhO_clause(s, r6746);
        restore_if_failed!(self, n6748, sv6749);
        if n6748 >= 0 {
            n6748
        } else {
            r6746
        }
    }
    pub(crate) fn r_zoi_open<'a>(&mut self, s: &'a [u8], pos: i32) -> (i32, &'a [u8]) {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_zoi_open_recognize(s, pos);
        self.ast_mode = record;
        if record && res.0 >= 0 {
            self.ast_push_leaf(185, pos, res.0);
        }
        res
    }
    pub(crate) fn r_zoi_open_recognize<'a>(&mut self, s: &'a [u8], pos: i32) -> (i32, &'a [u8]) {
        seq_start!(self, q6750 = pos, sv6751);
        let t6752 = self.r_lojban_word(s, q6750);
        q6750 = t6752;
        step!(q6750 = self.r_pause(s, q6750));
        step!(q6750 = optional!(self, s, q6750, r_spaces));
        restore_if_failed!(self, q6750, sv6751);
        let res = q6750;
        let delim = if res >= 0 {
            s.get(pos as usize..t6752 as usize).unwrap_or_default()
        } else {
            &[]
        };
        (res, delim)
    }
    pub(crate) fn r_zoi_word(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_zoi_word_recognize(s, pos, delim);
        self.ast_mode = record;
        if record && res >= 0 {
            self.ast_push_leaf(186, pos, res);
        }
        res
    }
    pub(crate) fn r_zoi_word_recognize(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        seq_start!(self, q6759 = pos, sv6760);
        let sv6763 = self.ast_checkpoint();
        let sm6764 = self.ast_mode;
        self.ast_mode = false;
        let l6762 = self.r_zoi_close(s, q6759, delim);
        self.ast_mode = sm6764;
        self.ast_restore(sv6763);
        q6759 = if l6762 < 0 { q6759 } else { -1 };
        if q6759 >= 0 {
            let mut r6766: i32 = q6759;
            let sa6770 = self.ast_checkpoint();
            let mut k6767: i32 = 0;
            loop {
                let sv6769 = self.ast_checkpoint();
                seq_start!(self, q6771 = r6766, sv6772);
                q6771 = self.not_ahead(s, q6771, Self::r_space_char);
                if q6771 >= 0 {
                    let t6777: i32 = if (q6771 as usize) < s.len() {
                        q6771 + 1
                    } else {
                        -1
                    };
                    q6771 = t6777;
                }
                restore_if_failed!(self, q6771, sv6772);
                let n6768 = q6771;
                if n6768 < 0 || n6768 == r6766 {
                    self.ast_restore(sv6769);
                    break;
                }
                r6766 = n6768;
                k6767 += 1;
            }
            if k6767 < 1 {
                self.ast_restore(sa6770);
            }
            q6759 = if k6767 >= 1 { r6766 } else { -1 };
        }
        step!(q6759 = self.r_pause(s, q6759));
        step!(q6759 = optional!(self, s, q6759, r_spaces));
        restore_if_failed!(self, q6759, sv6760);
        let res = q6759;
        self.note_max_pos(res);
        res
    }
    pub(crate) fn r_zoi_close(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        let record = self.ast_mode;
        self.ast_mode = false;
        let res = self.r_zoi_close_recognize(s, pos, delim);
        self.ast_mode = record;
        if record && res >= 0 {
            self.ast_push_leaf(184, pos, res);
        }
        res
    }
    pub(crate) fn r_zoi_close_recognize(&mut self, s: &[u8], pos: i32, delim: &[u8]) -> i32 {
        seq_start!(self, q6784 = pos, sv6785);
        let t6786 = self.r_lojban_word(s, q6784);
        q6784 = t6786;
        step!(q6784 = self.r_pause(s, q6784));
        step!(q6784 = optional!(self, s, q6784, r_spaces));
        let tail = s.get(pos as usize..t6786 as usize).unwrap_or_default();
        if delim.is_empty() || !Self::zoi_delimiters_equal(delim, tail) {
            q6784 = -1; // 区切り語の不一致も失敗として AST を巻き戻す（AST モードで直接呼ばれても）
        }
        restore_if_failed!(self, q6784, sv6785);
        q6784
    }
    #[inline(always)]
    pub(crate) fn r_A(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_A, 0)
    }
    #[inline(always)]
    pub(crate) fn r_BAI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_BAI, 1)
    }
    #[inline(always)]
    pub(crate) fn r_BAhE(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_BAhE, 2)
    }
    #[inline(always)]
    pub(crate) fn r_BU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_BU, 10)
    }
    #[inline(always)]
    pub(crate) fn r_BY(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_BY, 11)
    }
    #[inline(always)]
    pub(crate) fn r_COI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_COI, 18)
    }
    #[inline(always)]
    pub(crate) fn r_FA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_FA, 24)
    }
    #[inline(always)]
    pub(crate) fn r_FIhO(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_FIhO, 29)
    }
    #[inline(always)]
    pub(crate) fn r_FUhE(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_FUhE, 32)
    }
    #[inline(always)]
    pub(crate) fn r_GA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_GA, 34)
    }
    #[inline(always)]
    pub(crate) fn r_GIhA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_GIhA, 38)
    }
    #[inline(always)]
    pub(crate) fn r_GOI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_GOI, 39)
    }
    #[inline(always)]
    pub(crate) fn r_I(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_I, 42)
    }
    #[inline(always)]
    pub(crate) fn r_JA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_JA, 43)
    }
    #[inline(always)]
    pub(crate) fn r_JOI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_JOI, 45)
    }
    #[inline(always)]
    pub(crate) fn r_KE(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_KE, 47)
    }
    #[inline(always)]
    pub(crate) fn r_KOhA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_KOhA, 51)
    }
    #[inline(always)]
    pub(crate) fn r_LA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_LA, 55)
    }
    #[inline(always)]
    pub(crate) fn r_LE(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_LE, 58)
    }
    #[inline(always)]
    pub(crate) fn r_LEhU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_LEhU, 59)
    }
    #[inline(always)]
    pub(crate) fn r_LI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_LI, 60)
    }
    #[inline(always)]
    pub(crate) fn r_LOhU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_LOhU, 63)
    }
    #[inline(always)]
    pub(crate) fn r_LU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_LU, 65)
    }
    #[inline(always)]
    pub(crate) fn r_NIhO(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_NIhO, 79)
    }
    #[inline(always)]
    pub(crate) fn r_NOI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_NOI, 80)
    }
    #[inline(always)]
    pub(crate) fn r_NU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_NU, 81)
    }
    #[inline(always)]
    pub(crate) fn r_NUhI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_NUhI, 83)
    }
    #[inline(always)]
    pub(crate) fn r_PA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_PA, 85)
    }
    #[inline(always)]
    pub(crate) fn r_PEhO(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_PEhO, 87)
    }
    #[inline(always)]
    pub(crate) fn r_PU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_PU, 88)
    }
    #[inline(always)]
    pub(crate) fn r_SA(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_SA, 91)
    }
    #[inline(always)]
    pub(crate) fn r_SEI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_SEI, 93)
    }
    #[inline(always)]
    pub(crate) fn r_SI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_SI, 95)
    }
    #[inline(always)]
    pub(crate) fn r_SU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_SU, 97)
    }
    #[inline(always)]
    pub(crate) fn r_TO(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_TO, 101)
    }
    #[inline(always)]
    pub(crate) fn r_TUhE(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_TUhE, 103)
    }
    #[inline(always)]
    pub(crate) fn r_VEI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_VEI, 108)
    }
    #[inline(always)]
    pub(crate) fn r_ZEI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_ZEI, 117)
    }
    #[inline(always)]
    pub(crate) fn r_ZO(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_ZO, 121)
    }
    #[inline(always)]
    pub(crate) fn r_ZOI(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_ZOI, 122)
    }
    #[inline(always)]
    pub(crate) fn r_ZOhU(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao(s, pos, SELMAO_ZOhU, 125)
    }
    pub(crate) fn r_cmavo(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 146);
        let res = self.r_CMAVO(s, pos);
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_ybu(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 298);
        seq_start!(self, q7712 = pos, sv7713);
        q7712 = self.r_Y_clause(s, q7712);
        step!(q7712 = self.r_BU_clause(s, q7712));
        restore_if_failed!(self, q7712, sv7713);
        let res = q7712;
        self.memo_finish(memo_idx, memo_key, res)
    }
}
