//! AOT コンパイル済みロジバン PEG 構文・形態素規則群（`grammar/lojban.peg` 由来）。
//!
//! 生成コード由来の識別子規約・一時変数の許容のみをこのモジュールに局所化しています。

#![allow(non_snake_case, unused_variables, unused_mut, unused_assignments)]

use crate::tables::{first::*, has_2_vowels_in_word, mask128_has, selmao::*};
use crate::LojbanParser;

/// メモ表を引き、当たれば呼び出し元の規則関数から即座に返す。外れたら `(添字, キー)`。
macro_rules! memo_lookup {
    ($self:ident, $pos:expr, $rule:expr) => {{
        let idx = Self::memo_idx($pos, $rule);
        let key = $self.memo_key($pos, $rule);
        if let Some(v) = $self.memo_get(idx, key) {
            return v;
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
        (idx, key)
    }};
}

impl LojbanParser {
    pub(crate) fn r_lojban_text(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 193);
        let mut q1: i32 = pos;
        let sv2 = self.ast_checkpoint();
        q1 = self.r_text(s, q1);
        if q1 >= 0 {
            q1 = self.r_EOF(s, q1);
        }
        if q1 < 0 {
            self.ast_restore(sv2);
        }
        let res = q1;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_text(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 284);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(180, pos);
        }
        let mut q5: i32 = pos;
        let sv6 = self.ast_checkpoint();
        q5 = self.r_intro_null(s, q5);
        if q5 >= 0 {
            (q5, _) = self.repeat(s, q5, Self::r_NAI_clause);
        }
        if q5 >= 0 {
            q5 = self.r_text_part_2(s, q5);
        }
        if q5 >= 0 {
            let mut r16: i32 = q5;
            let sv19 = self.ast_checkpoint();
            let mut q20: i32 = r16;
            let sv21 = self.ast_checkpoint();
            q20 = self.not_ahead(s, q20, Self::r_text_1);
            if q20 >= 0 {
                q20 = self.r_joik_jek(s, q20);
            }
            if q20 < 0 {
                self.ast_restore(sv21);
            }
            let n18 = q20;
            if n18 < 0 {
                self.ast_restore(sv19);
            }
            q5 = if n18 >= 0 { n18 } else { r16 };
        }
        if q5 >= 0 {
            q5 = optional!(self, s, q5, r_text_1);
        }
        if q5 >= 0 {
            q5 = optional!(self, s, q5, r_si_clause);
        }
        if q5 >= 0 {
            q5 = self.r_faho_clause(s, q5);
        }
        if q5 < 0 {
            self.ast_restore(sv6);
        }
        let res = q5;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(180, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_intro_null(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 184);
        let mut q38: i32 = pos;
        let sv39 = self.ast_checkpoint();
        q38 = optional!(self, s, q38, r_initial_spaces);
        if q38 >= 0 {
            (q38, _) = self.repeat(s, q38, Self::r_su_clause);
        }
        if q38 < 0 {
            self.ast_restore(sv39);
        }
        let res = q38;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_text_part_2(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 286);
        let mut q51: i32 = pos;
        let sv52 = self.ast_checkpoint();
        let mut t53: i32 = -1;
        let sv55 = self.ast_checkpoint();
        let sa60 = self.ast_checkpoint();
        let (r56, k57) = self.repeat(s, q51, Self::r_CMENE_clause);
        if k57 < 1 {
            self.ast_restore(sa60);
        }
        let a54 = if k57 >= 1 { r56 } else { -1 };
        if a54 < 0 {
            self.ast_restore(sv55);
        }
        t53 = a54;
        if t53 < 0 {
            let sv62 = self.ast_checkpoint();
            let mut r63: i32 = q51;
            let sv66 = self.ast_checkpoint();
            let n65 = self.r_indicators(s, r63);
            if n65 < 0 {
                self.ast_restore(sv66);
            }
            let a61 = if n65 >= 0 { n65 } else { r63 };
            if a61 < 0 {
                self.ast_restore(sv62);
            }
            t53 = a61;
        }
        q51 = t53;
        if q51 >= 0 {
            (q51, _) = self.repeat(s, q51, Self::r_free);
        }
        if q51 < 0 {
            self.ast_restore(sv52);
        }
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
        let sv74 = self.ast_checkpoint();
        let mut q75: i32 = pos;
        let sv76 = self.ast_checkpoint();
        q75 = self.r_I_clause(s, q75);
        if q75 >= 0 {
            let mut r79: i32 = q75;
            let sv82 = self.ast_checkpoint();
            let mut n81: i32 = -1;
            let sv84 = self.ast_checkpoint();
            let a83 = self.r_jek(s, r79);
            if a83 < 0 {
                self.ast_restore(sv84);
            }
            n81 = a83;
            if n81 < 0 {
                let sv86 = self.ast_checkpoint();
                let a85 = self.r_joik(s, r79);
                if a85 < 0 {
                    self.ast_restore(sv86);
                }
                n81 = a85;
            }
            if n81 < 0 {
                self.ast_restore(sv82);
            }
            q75 = if n81 >= 0 { n81 } else { r79 };
        }
        if q75 >= 0 {
            let mut r88: i32 = q75;
            let sv91 = self.ast_checkpoint();
            let mut q92: i32 = r88;
            let sv93 = self.ast_checkpoint();
            q92 = optional!(self, s, q92, r_stag);
            if q92 >= 0 {
                q92 = self.r_BO_clause(s, q92);
            }
            if q92 < 0 {
                self.ast_restore(sv93);
            }
            let n90 = q92;
            if n90 < 0 {
                self.ast_restore(sv91);
            }
            q75 = if n90 >= 0 { n90 } else { r88 };
        }
        if q75 >= 0 {
            (q75, _) = self.repeat(s, q75, Self::r_free);
        }
        if q75 >= 0 {
            q75 = optional!(self, s, q75, r_text_1);
        }
        if q75 < 0 {
            self.ast_restore(sv76);
        }
        let a73 = q75;
        if a73 < 0 {
            self.ast_restore(sv74);
        }
        res = a73;
        if res < 0 {
            let sv112 = self.ast_checkpoint();
            let mut q113: i32 = pos;
            let sv114 = self.ast_checkpoint();
            let sa120 = self.ast_checkpoint();
            let (r116, k117) = self.repeat(s, q113, Self::r_NIhO_clause);
            if k117 < 1 {
                self.ast_restore(sa120);
            }
            q113 = if k117 >= 1 { r116 } else { -1 };
            if q113 >= 0 {
                (q113, _) = self.repeat(s, q113, Self::r_free);
            }
            if q113 >= 0 {
                (q113, _) = self.repeat(s, q113, Self::r_su_clause);
            }
            if q113 >= 0 {
                q113 = self.r_paragraphs(s, q113);
            }
            if q113 < 0 {
                self.ast_restore(sv114);
            }
            let a111 = q113;
            if a111 < 0 {
                self.ast_restore(sv112);
            }
            res = a111;
        }
        if res < 0 {
            let sv135 = self.ast_checkpoint();
            let a134 = self.r_paragraphs(s, pos);
            if a134 < 0 {
                self.ast_restore(sv135);
            }
            res = a134;
        }
        self.memo_finish(memo_idx, memo_key, res)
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
    // paragraphs <- paragraph (NIhO_clause+ free* su_clause* paragraphs)?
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
                let mut next = self.r_NIhO_clause(s, end);
                if next <= end {
                    self.ast_restore(mark);
                    break;
                }
                loop {
                    let checkpoint = self.ast_checkpoint();
                    let n = self.r_NIhO_clause(s, next);
                    if n <= next {
                        self.ast_restore(checkpoint);
                        break;
                    }
                    next = n;
                }
                loop {
                    let checkpoint = self.ast_checkpoint();
                    let n = self.r_free(s, next);
                    if n <= next {
                        self.ast_restore(checkpoint);
                        break;
                    }
                    next = n;
                }
                loop {
                    let checkpoint = self.ast_checkpoint();
                    let n = self.r_su_clause(s, next);
                    if n <= next {
                        self.ast_restore(checkpoint);
                        break;
                    }
                    next = n;
                }
                if self.ast_mode {
                    self.ast_push_enter(154, next);
                }
                let n = self.r_paragraph(s, next);
                if n < next {
                    self.ast_restore(mark);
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(153, pos);
        }
        let mut q165: i32 = pos;
        let sv166 = self.ast_checkpoint();
        let mut t167: i32 = -1;
        let sv169 = self.ast_checkpoint();
        let a168 = self.r_statement(s, q165);
        if a168 < 0 {
            self.ast_restore(sv169);
        }
        t167 = a168;
        if t167 < 0 {
            let sv171 = self.ast_checkpoint();
            let a170 = self.r_fragment(s, q165);
            if a170 < 0 {
                self.ast_restore(sv171);
            }
            t167 = a170;
        }
        q165 = t167;
        if q165 >= 0 {
            let mut r173: i32 = q165;
            let sa177 = self.ast_checkpoint();
            let mut k174: i32 = 0;
            loop {
                let sv176 = self.ast_checkpoint();
                let mut q178: i32 = r173;
                let sv179 = self.ast_checkpoint();
                q178 = self.r_I_clause(s, q178);
                if q178 >= 0 {
                    q178 = self.not_ahead(s, q178, Self::r_jek);
                }
                if q178 >= 0 {
                    q178 = self.not_ahead(s, q178, Self::r_joik);
                }
                if q178 >= 0 {
                    q178 = self.not_ahead(s, q178, Self::r_joik_jek);
                }
                if q178 >= 0 {
                    (q178, _) = self.repeat(s, q178, Self::r_free);
                }
                if q178 >= 0 {
                    let mut r200: i32 = q178;
                    let sv203 = self.ast_checkpoint();
                    let mut n202: i32 = -1;
                    let sv205 = self.ast_checkpoint();
                    let a204 = self.r_statement(s, r200);
                    if a204 < 0 {
                        self.ast_restore(sv205);
                    }
                    n202 = a204;
                    if n202 < 0 {
                        let sv207 = self.ast_checkpoint();
                        let a206 = self.r_fragment(s, r200);
                        if a206 < 0 {
                            self.ast_restore(sv207);
                        }
                        n202 = a206;
                    }
                    if n202 < 0 {
                        self.ast_restore(sv203);
                    }
                    q178 = if n202 >= 0 { n202 } else { r200 };
                }
                if q178 < 0 {
                    self.ast_restore(sv179);
                }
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
        if q165 < 0 {
            self.ast_restore(sv166);
        }
        let res = q165;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(153, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(166, pos);
        }
        let mut res: i32 = -1;
        let sv209 = self.ast_checkpoint();
        let a208 = self.r_statement_1(s, pos);
        if a208 < 0 {
            self.ast_restore(sv209);
        }
        res = a208;
        if res < 0 {
            let sv211 = self.ast_checkpoint();
            let mut q212: i32 = pos;
            let sv213 = self.ast_checkpoint();
            q212 = self.r_prenex(s, q212);
            if q212 >= 0 {
                q212 = self.r_statement(s, q212);
            }
            if q212 < 0 {
                self.ast_restore(sv213);
            }
            let a210 = q212;
            if a210 < 0 {
                self.ast_restore(sv211);
            }
            res = a210;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(166, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_statement_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q216: i32 = pos;
        let sv217 = self.ast_checkpoint();
        q216 = self.r_statement_2(s, q216);
        if q216 >= 0 {
            let mut r220: i32 = q216;
            let sa224 = self.ast_checkpoint();
            let mut k221: i32 = 0;
            loop {
                let sv223 = self.ast_checkpoint();
                let mut q225: i32 = r220;
                let sv226 = self.ast_checkpoint();
                q225 = self.r_I_clause(s, q225);
                if q225 >= 0 {
                    q225 = self.r_joik_jek(s, q225);
                }
                if q225 >= 0 {
                    q225 = optional!(self, s, q225, r_statement_2);
                }
                if q225 < 0 {
                    self.ast_restore(sv226);
                }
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
        if q216 < 0 {
            self.ast_restore(sv217);
        }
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
        let mut q234: i32 = pos;
        let sv235 = self.ast_checkpoint();
        q234 = self.r_statement_3(s, q234);
        if q234 >= 0 {
            let mut r238: i32 = q234;
            let sv241 = self.ast_checkpoint();
            let mut q242: i32 = r238;
            let sv243 = self.ast_checkpoint();
            q242 = self.r_I_clause(s, q242);
            if q242 >= 0 {
                let mut r246: i32 = q242;
                let sv249 = self.ast_checkpoint();
                let mut n248: i32 = -1;
                let sv251 = self.ast_checkpoint();
                let a250 = self.r_jek(s, r246);
                if a250 < 0 {
                    self.ast_restore(sv251);
                }
                n248 = a250;
                if n248 < 0 {
                    let sv253 = self.ast_checkpoint();
                    let a252 = self.r_joik(s, r246);
                    if a252 < 0 {
                        self.ast_restore(sv253);
                    }
                    n248 = a252;
                }
                if n248 < 0 {
                    self.ast_restore(sv249);
                }
                q242 = if n248 >= 0 { n248 } else { r246 };
            }
            if q242 >= 0 {
                q242 = optional!(self, s, q242, r_stag);
            }
            if q242 >= 0 {
                q242 = self.r_BO_clause(s, q242);
            }
            if q242 >= 0 {
                (q242, _) = self.repeat(s, q242, Self::r_free);
            }
            if q242 >= 0 {
                q242 = self.r_statement_2(s, q242);
            }
            if q242 < 0 {
                self.ast_restore(sv243);
            }
            let n240 = q242;
            if n240 < 0 {
                self.ast_restore(sv241);
            }
            q234 = if n240 >= 0 { n240 } else { r238 };
        }
        if q234 < 0 {
            self.ast_restore(sv235);
        }
        let res = q234;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_statement_3(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv268 = self.ast_checkpoint();
        let a267 = self.r_sentence(s, pos);
        if a267 < 0 {
            self.ast_restore(sv268);
        }
        res = a267;
        if res < 0 {
            let sv270 = self.ast_checkpoint();
            let mut q271: i32 = pos;
            let sv272 = self.ast_checkpoint();
            q271 = optional!(self, s, q271, r_tag);
            if q271 >= 0 {
                q271 = self.r_TUhE_clause(s, q271);
            }
            if q271 >= 0 {
                (q271, _) = self.repeat(s, q271, Self::r_free);
            }
            if q271 >= 0 {
                q271 = self.r_text_1(s, q271);
            }
            if q271 >= 0 {
                q271 = optional!(self, s, q271, r_TUhU_elidable);
            }
            if q271 >= 0 {
                (q271, _) = self.repeat(s, q271, Self::r_free);
            }
            if q271 < 0 {
                self.ast_restore(sv272);
            }
            let a269 = q271;
            if a269 < 0 {
                self.ast_restore(sv270);
            }
            res = a269;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(130, pos);
        }
        let mut res: i32 = -1;
        let sv298 = self.ast_checkpoint();
        let mut q299: i32 = pos;
        let sv300 = self.ast_checkpoint();
        q299 = self.r_ek(s, q299);
        if q299 >= 0 {
            (q299, _) = self.repeat(s, q299, Self::r_free);
        }
        if q299 < 0 {
            self.ast_restore(sv300);
        }
        let a297 = q299;
        if a297 < 0 {
            self.ast_restore(sv298);
        }
        res = a297;
        if res < 0 {
            let sv309 = self.ast_checkpoint();
            let mut q310: i32 = pos;
            let sv311 = self.ast_checkpoint();
            q310 = self.r_gihek(s, q310);
            if q310 >= 0 {
                (q310, _) = self.repeat(s, q310, Self::r_free);
            }
            if q310 < 0 {
                self.ast_restore(sv311);
            }
            let a308 = q310;
            if a308 < 0 {
                self.ast_restore(sv309);
            }
            res = a308;
        }
        if res < 0 {
            let sv320 = self.ast_checkpoint();
            let a319 = self.r_quantifier(s, pos);
            if a319 < 0 {
                self.ast_restore(sv320);
            }
            res = a319;
        }
        if res < 0 {
            let sv322 = self.ast_checkpoint();
            let mut q323: i32 = pos;
            let sv324 = self.ast_checkpoint();
            q323 = self.r_NA_clause(s, q323);
            if q323 >= 0 {
                q323 = self.not_ahead(s, q323, Self::r_JA_clause);
            }
            if q323 >= 0 {
                (q323, _) = self.repeat(s, q323, Self::r_free);
            }
            if q323 < 0 {
                self.ast_restore(sv324);
            }
            let a321 = q323;
            if a321 < 0 {
                self.ast_restore(sv322);
            }
            res = a321;
        }
        if res < 0 {
            let sv337 = self.ast_checkpoint();
            let mut q338: i32 = pos;
            let sv339 = self.ast_checkpoint();
            q338 = self.r_terms(s, q338);
            if q338 >= 0 {
                q338 = optional!(self, s, q338, r_VAU_elidable);
            }
            if q338 >= 0 {
                (q338, _) = self.repeat(s, q338, Self::r_free);
            }
            if q338 < 0 {
                self.ast_restore(sv339);
            }
            let a336 = q338;
            if a336 < 0 {
                self.ast_restore(sv337);
            }
            res = a336;
        }
        if res < 0 {
            let sv353 = self.ast_checkpoint();
            let a352 = self.r_prenex(s, pos);
            if a352 < 0 {
                self.ast_restore(sv353);
            }
            res = a352;
        }
        if res < 0 {
            let sv355 = self.ast_checkpoint();
            let a354 = self.r_relative_clauses(s, pos);
            if a354 < 0 {
                self.ast_restore(sv355);
            }
            res = a354;
        }
        if res < 0 {
            let sv357 = self.ast_checkpoint();
            let a356 = self.r_links(s, pos);
            if a356 < 0 {
                self.ast_restore(sv357);
            }
            res = a356;
        }
        if res < 0 {
            let sv359 = self.ast_checkpoint();
            let a358 = self.r_linkargs(s, pos);
            if a358 < 0 {
                self.ast_restore(sv359);
            }
            res = a358;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(130, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(155, pos);
        }
        let mut q360: i32 = pos;
        let sv361 = self.ast_checkpoint();
        q360 = self.r_terms(s, q360);
        if q360 >= 0 {
            q360 = self.r_ZOhU_clause(s, q360);
        }
        if q360 >= 0 {
            (q360, _) = self.repeat(s, q360, Self::r_free);
        }
        if q360 < 0 {
            self.ast_restore(sv361);
        }
        let res = q360;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(155, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sentence(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 234);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(162, pos);
        }
        let mut q370: i32 = pos;
        let sv371 = self.ast_checkpoint();
        let mut r373: i32 = q370;
        let sv376 = self.ast_checkpoint();
        let mut q377: i32 = r373;
        let sv378 = self.ast_checkpoint();
        q377 = self.r_terms(s, q377);
        if q377 >= 0 {
            q377 = optional!(self, s, q377, r_CU_elidable);
        }
        if q377 >= 0 {
            (q377, _) = self.repeat(s, q377, Self::r_free);
        }
        if q377 < 0 {
            self.ast_restore(sv378);
        }
        let n375 = q377;
        if n375 < 0 {
            self.ast_restore(sv376);
        }
        q370 = if n375 >= 0 { n375 } else { r373 };
        if q370 >= 0 {
            q370 = self.r_bridi_tail(s, q370);
        }
        if q370 < 0 {
            self.ast_restore(sv371);
        }
        let res = q370;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(162, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(168, pos);
        }
        let mut res: i32 = -1;
        let sv393 = self.ast_checkpoint();
        let a392 = self.r_sentence(s, pos);
        if a392 < 0 {
            self.ast_restore(sv393);
        }
        res = a392;
        if res < 0 {
            let sv395 = self.ast_checkpoint();
            let mut q396: i32 = pos;
            let sv397 = self.ast_checkpoint();
            q396 = self.r_prenex(s, q396);
            if q396 >= 0 {
                q396 = self.r_subsentence(s, q396);
            }
            if q396 < 0 {
                self.ast_restore(sv397);
            }
            let a394 = q396;
            if a394 < 0 {
                self.ast_restore(sv395);
            }
            res = a394;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(168, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(127, pos);
        }
        let mut q400: i32 = pos;
        let sv401 = self.ast_checkpoint();
        q400 = self.r_bridi_tail_1(s, q400);
        if q400 >= 0 {
            let mut r404: i32 = q400;
            let sv407 = self.ast_checkpoint();
            let mut q408: i32 = r404;
            let sv409 = self.ast_checkpoint();
            q408 = self.r_gihek(s, q408);
            if q408 >= 0 {
                q408 = optional!(self, s, q408, r_stag);
            }
            if q408 >= 0 {
                q408 = self.r_KE_clause(s, q408);
            }
            if q408 >= 0 {
                (q408, _) = self.repeat(s, q408, Self::r_free);
            }
            if q408 >= 0 {
                q408 = self.r_bridi_tail(s, q408);
            }
            if q408 >= 0 {
                q408 = optional!(self, s, q408, r_KEhE_elidable);
            }
            if q408 >= 0 {
                (q408, _) = self.repeat(s, q408, Self::r_free);
            }
            if q408 >= 0 {
                q408 = self.r_tail_terms(s, q408);
            }
            if q408 < 0 {
                self.ast_restore(sv409);
            }
            let n406 = q408;
            if n406 < 0 {
                self.ast_restore(sv407);
            }
            q400 = if n406 >= 0 { n406 } else { r404 };
        }
        if q400 < 0 {
            self.ast_restore(sv401);
        }
        let res = q400;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(127, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_bridi_tail_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q436: i32 = pos;
        let sv437 = self.ast_checkpoint();
        q436 = self.r_bridi_tail_2(s, q436);
        if q436 >= 0 {
            let mut r440: i32 = q436;
            let sa444 = self.ast_checkpoint();
            let mut k441: i32 = 0;
            loop {
                let sv443 = self.ast_checkpoint();
                let mut q445: i32 = r440;
                let sv446 = self.ast_checkpoint();
                q445 = self.r_gihek(s, q445);
                if q445 >= 0 {
                    let sv450 = self.ast_checkpoint();
                    let sm451 = self.ast_mode;
                    self.ast_mode = false;
                    let mut q452: i32 = q445;
                    let sv453 = self.ast_checkpoint();
                    q452 = optional!(self, s, q452, r_stag);
                    if q452 >= 0 {
                        q452 = self.r_BO_clause(s, q452);
                    }
                    if q452 < 0 {
                        self.ast_restore(sv453);
                    }
                    let l449 = q452;
                    self.ast_mode = sm451;
                    self.ast_restore(sv450);
                    q445 = if l449 < 0 { q445 } else { -1 };
                }
                if q445 >= 0 {
                    let sv462 = self.ast_checkpoint();
                    let sm463 = self.ast_mode;
                    self.ast_mode = false;
                    let mut q464: i32 = q445;
                    let sv465 = self.ast_checkpoint();
                    q464 = optional!(self, s, q464, r_stag);
                    if q464 >= 0 {
                        q464 = self.r_KE_clause(s, q464);
                    }
                    if q464 < 0 {
                        self.ast_restore(sv465);
                    }
                    let l461 = q464;
                    self.ast_mode = sm463;
                    self.ast_restore(sv462);
                    q445 = if l461 < 0 { q445 } else { -1 };
                }
                if q445 >= 0 {
                    (q445, _) = self.repeat(s, q445, Self::r_free);
                }
                if q445 >= 0 {
                    q445 = self.r_bridi_tail_2(s, q445);
                }
                if q445 >= 0 {
                    q445 = self.r_tail_terms(s, q445);
                }
                if q445 < 0 {
                    self.ast_restore(sv446);
                }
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
        if q436 < 0 {
            self.ast_restore(sv437);
        }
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
        let mut q480: i32 = pos;
        let sv481 = self.ast_checkpoint();
        q480 = self.r_bridi_tail_3(s, q480);
        if q480 >= 0 {
            let mut r484: i32 = q480;
            let sv487 = self.ast_checkpoint();
            let mut q488: i32 = r484;
            let sv489 = self.ast_checkpoint();
            q488 = self.r_gihek(s, q488);
            if q488 >= 0 {
                q488 = optional!(self, s, q488, r_stag);
            }
            if q488 >= 0 {
                q488 = self.r_BO_clause(s, q488);
            }
            if q488 >= 0 {
                (q488, _) = self.repeat(s, q488, Self::r_free);
            }
            if q488 >= 0 {
                q488 = self.r_bridi_tail_2(s, q488);
            }
            if q488 >= 0 {
                q488 = self.r_tail_terms(s, q488);
            }
            if q488 < 0 {
                self.ast_restore(sv489);
            }
            let n486 = q488;
            if n486 < 0 {
                self.ast_restore(sv487);
            }
            q480 = if n486 >= 0 { n486 } else { r484 };
        }
        if q480 < 0 {
            self.ast_restore(sv481);
        }
        let res = q480;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_bridi_tail_3(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv506 = self.ast_checkpoint();
        let mut q507: i32 = pos;
        let sv508 = self.ast_checkpoint();
        q507 = self.r_selbri(s, q507);
        if q507 >= 0 {
            q507 = self.r_tail_terms(s, q507);
        }
        if q507 < 0 {
            self.ast_restore(sv508);
        }
        let a505 = q507;
        if a505 < 0 {
            self.ast_restore(sv506);
        }
        res = a505;
        if res < 0 {
            let sv512 = self.ast_checkpoint();
            let a511 = self.r_gek_sentence(s, pos);
            if a511 < 0 {
                self.ast_restore(sv512);
            }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(134, pos);
        }
        let mut res: i32 = -1;
        let sv514 = self.ast_checkpoint();
        let mut q515: i32 = pos;
        let sv516 = self.ast_checkpoint();
        q515 = self.r_gek(s, q515);
        if q515 >= 0 {
            q515 = self.r_subsentence(s, q515);
        }
        if q515 >= 0 {
            q515 = self.r_gik(s, q515);
        }
        if q515 >= 0 {
            q515 = self.r_subsentence(s, q515);
        }
        if q515 >= 0 {
            q515 = self.r_tail_terms(s, q515);
        }
        if q515 < 0 {
            self.ast_restore(sv516);
        }
        let a513 = q515;
        if a513 < 0 {
            self.ast_restore(sv514);
        }
        res = a513;
        if res < 0 {
            let sv523 = self.ast_checkpoint();
            let mut q524: i32 = pos;
            let sv525 = self.ast_checkpoint();
            q524 = optional!(self, s, q524, r_tag);
            if q524 >= 0 {
                q524 = self.r_KE_clause(s, q524);
            }
            if q524 >= 0 {
                (q524, _) = self.repeat(s, q524, Self::r_free);
            }
            if q524 >= 0 {
                q524 = self.r_gek_sentence(s, q524);
            }
            if q524 >= 0 {
                q524 = optional!(self, s, q524, r_KEhE_elidable);
            }
            if q524 >= 0 {
                (q524, _) = self.repeat(s, q524, Self::r_free);
            }
            if q524 < 0 {
                self.ast_restore(sv525);
            }
            let a522 = q524;
            if a522 < 0 {
                self.ast_restore(sv523);
            }
            res = a522;
        }
        if res < 0 {
            let sv551 = self.ast_checkpoint();
            let mut q552: i32 = pos;
            let sv553 = self.ast_checkpoint();
            q552 = self.r_NA_clause(s, q552);
            if q552 >= 0 {
                (q552, _) = self.repeat(s, q552, Self::r_free);
            }
            if q552 >= 0 {
                q552 = self.r_gek_sentence(s, q552);
            }
            if q552 < 0 {
                self.ast_restore(sv553);
            }
            let a550 = q552;
            if a550 < 0 {
                self.ast_restore(sv551);
            }
            res = a550;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(134, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_tail_terms(&mut self, s: &[u8], pos: i32) -> i32 {
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(173, pos);
        }
        let mut q562: i32 = pos;
        let sv563 = self.ast_checkpoint();
        q562 = optional!(self, s, q562, r_terms);
        if q562 >= 0 {
            q562 = optional!(self, s, q562, r_VAU_elidable);
        }
        if q562 >= 0 {
            (q562, _) = self.repeat(s, q562, Self::r_free);
        }
        if q562 < 0 {
            self.ast_restore(sv563);
        }
        let res = q562;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(173, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(178, pos);
        }
        let sa584 = self.ast_checkpoint();
        let (r580, k581) = self.repeat(s, pos, Self::r_terms_1);
        if k581 < 1 {
            self.ast_restore(sa584);
        }
        let res = if k581 >= 1 { r580 } else { -1 };
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(178, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_terms_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q585: i32 = pos;
        let sv586 = self.ast_checkpoint();
        q585 = self.r_terms_2(s, q585);
        if q585 >= 0 {
            let mut r589: i32 = q585;
            let sa593 = self.ast_checkpoint();
            let mut k590: i32 = 0;
            loop {
                let sv592 = self.ast_checkpoint();
                let mut q594: i32 = r589;
                let sv595 = self.ast_checkpoint();
                q594 = self.r_PEhE_clause(s, q594);
                if q594 >= 0 {
                    (q594, _) = self.repeat(s, q594, Self::r_free);
                }
                if q594 >= 0 {
                    q594 = self.r_joik_jek(s, q594);
                }
                if q594 >= 0 {
                    q594 = self.r_terms_2(s, q594);
                }
                if q594 < 0 {
                    self.ast_restore(sv595);
                }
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
        if q585 < 0 {
            self.ast_restore(sv586);
        }
        let res = q585;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_terms_2(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q605: i32 = pos;
        let sv606 = self.ast_checkpoint();
        q605 = self.r_term(s, q605);
        if q605 >= 0 {
            let mut r609: i32 = q605;
            let sa613 = self.ast_checkpoint();
            let mut k610: i32 = 0;
            loop {
                let sv612 = self.ast_checkpoint();
                let mut q614: i32 = r609;
                let sv615 = self.ast_checkpoint();
                q614 = self.r_CEhE_clause(s, q614);
                if q614 >= 0 {
                    (q614, _) = self.repeat(s, q614, Self::r_free);
                }
                if q614 >= 0 {
                    q614 = self.r_term(s, q614);
                }
                if q614 < 0 {
                    self.ast_restore(sv615);
                }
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
        if q605 < 0 {
            self.ast_restore(sv606);
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(177, pos);
        }
        let res = self.r_term_1(s, pos);
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(177, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_term_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv625 = self.ast_checkpoint();
        let a624 = self.r_sumti(s, pos);
        if a624 < 0 {
            self.ast_restore(sv625);
        }
        res = a624;
        if res < 0 {
            let sv627 = self.ast_checkpoint();
            let mut q628: i32 = pos;
            let sv629 = self.ast_checkpoint();
            q628 = self.not_ahead(s, q628, Self::r_gek);
            if q628 >= 0 {
                let mut t634: i32 = -1;
                let sv636 = self.ast_checkpoint();
                let a635 = self.r_tag(s, q628);
                if a635 < 0 {
                    self.ast_restore(sv636);
                }
                t634 = a635;
                if t634 < 0 {
                    let sv638 = self.ast_checkpoint();
                    let mut q639: i32 = q628;
                    let sv640 = self.ast_checkpoint();
                    q639 = self.r_FA_clause(s, q639);
                    if q639 >= 0 {
                        (q639, _) = self.repeat(s, q639, Self::r_free);
                    }
                    if q639 < 0 {
                        self.ast_restore(sv640);
                    }
                    let a637 = q639;
                    if a637 < 0 {
                        self.ast_restore(sv638);
                    }
                    t634 = a637;
                }
                q628 = t634;
            }
            if q628 >= 0 {
                let mut t648: i32 = -1;
                let sv650 = self.ast_checkpoint();
                let a649 = self.r_sumti(s, q628);
                if a649 < 0 {
                    self.ast_restore(sv650);
                }
                t648 = a649;
                if t648 < 0 {
                    let sv652 = self.ast_checkpoint();
                    let mut q653: i32 = q628;
                    let sv654 = self.ast_checkpoint();
                    q653 = optional!(self, s, q653, r_KU_elidable);
                    if q653 >= 0 {
                        (q653, _) = self.repeat(s, q653, Self::r_free);
                    }
                    if q653 < 0 {
                        self.ast_restore(sv654);
                    }
                    let a651 = q653;
                    if a651 < 0 {
                        self.ast_restore(sv652);
                    }
                    t648 = a651;
                }
                q628 = t648;
            }
            if q628 < 0 {
                self.ast_restore(sv629);
            }
            let a626 = q628;
            if a626 < 0 {
                self.ast_restore(sv627);
            }
            res = a626;
        }
        if res < 0 {
            let sv667 = self.ast_checkpoint();
            let a666 = self.r_termset(s, pos);
            if a666 < 0 {
                self.ast_restore(sv667);
            }
            res = a666;
        }
        if res < 0 {
            let sv669 = self.ast_checkpoint();
            let mut q670: i32 = pos;
            let sv671 = self.ast_checkpoint();
            q670 = self.r_NA_clause(s, q670);
            if q670 >= 0 {
                q670 = self.r_KU_clause(s, q670);
            }
            if q670 >= 0 {
                (q670, _) = self.repeat(s, q670, Self::r_free);
            }
            if q670 < 0 {
                self.ast_restore(sv671);
            }
            let a668 = q670;
            if a668 < 0 {
                self.ast_restore(sv669);
            }
            res = a668;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(179, pos);
        }
        let mut res: i32 = -1;
        let sv681 = self.ast_checkpoint();
        let mut q682: i32 = pos;
        let sv683 = self.ast_checkpoint();
        q682 = self.r_NUhI_clause(s, q682);
        if q682 >= 0 {
            (q682, _) = self.repeat(s, q682, Self::r_free);
        }
        if q682 >= 0 {
            q682 = self.r_gek(s, q682);
        }
        if q682 >= 0 {
            q682 = self.r_terms(s, q682);
        }
        if q682 >= 0 {
            q682 = optional!(self, s, q682, r_NUhU_elidable);
        }
        if q682 >= 0 {
            (q682, _) = self.repeat(s, q682, Self::r_free);
        }
        if q682 >= 0 {
            q682 = self.r_gik(s, q682);
        }
        if q682 >= 0 {
            q682 = self.r_terms(s, q682);
        }
        if q682 >= 0 {
            q682 = optional!(self, s, q682, r_NUhU_elidable);
        }
        if q682 >= 0 {
            (q682, _) = self.repeat(s, q682, Self::r_free);
        }
        if q682 < 0 {
            self.ast_restore(sv683);
        }
        let a680 = q682;
        if a680 < 0 {
            self.ast_restore(sv681);
        }
        res = a680;
        if res < 0 {
            let sv718 = self.ast_checkpoint();
            let mut q719: i32 = pos;
            let sv720 = self.ast_checkpoint();
            q719 = self.r_NUhI_clause(s, q719);
            if q719 >= 0 {
                (q719, _) = self.repeat(s, q719, Self::r_free);
            }
            if q719 >= 0 {
                q719 = self.r_terms(s, q719);
            }
            if q719 >= 0 {
                q719 = optional!(self, s, q719, r_NUhU_elidable);
            }
            if q719 >= 0 {
                (q719, _) = self.repeat(s, q719, Self::r_free);
            }
            if q719 < 0 {
                self.ast_restore(sv720);
            }
            let a717 = q719;
            if a717 < 0 {
                self.ast_restore(sv718);
            }
            res = a717;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(179, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(169, pos);
        }
        let mut q740: i32 = pos;
        let sv741 = self.ast_checkpoint();
        q740 = self.r_sumti_1(s, q740);
        if q740 >= 0 {
            let mut r744: i32 = q740;
            let sv747 = self.ast_checkpoint();
            let mut q748: i32 = r744;
            let sv749 = self.ast_checkpoint();
            q748 = self.r_VUhO_clause(s, q748);
            if q748 >= 0 {
                (q748, _) = self.repeat(s, q748, Self::r_free);
            }
            if q748 >= 0 {
                q748 = self.r_relative_clauses(s, q748);
            }
            if q748 < 0 {
                self.ast_restore(sv749);
            }
            let n746 = q748;
            if n746 < 0 {
                self.ast_restore(sv747);
            }
            q740 = if n746 >= 0 { n746 } else { r744 };
        }
        if q740 < 0 {
            self.ast_restore(sv741);
        }
        let res = q740;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(169, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_sumti_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q758: i32 = pos;
        let sv759 = self.ast_checkpoint();
        q758 = self.r_sumti_2(s, q758);
        if q758 >= 0 {
            let mut r762: i32 = q758;
            let sv765 = self.ast_checkpoint();
            let mut q766: i32 = r762;
            let sv767 = self.ast_checkpoint();
            q766 = self.r_joik_ek(s, q766);
            if q766 >= 0 {
                q766 = optional!(self, s, q766, r_stag);
            }
            if q766 >= 0 {
                q766 = self.r_KE_clause(s, q766);
            }
            if q766 >= 0 {
                (q766, _) = self.repeat(s, q766, Self::r_free);
            }
            if q766 >= 0 {
                q766 = self.r_sumti(s, q766);
            }
            if q766 >= 0 {
                q766 = optional!(self, s, q766, r_KEhE_elidable);
            }
            if q766 >= 0 {
                (q766, _) = self.repeat(s, q766, Self::r_free);
            }
            if q766 < 0 {
                self.ast_restore(sv767);
            }
            let n764 = q766;
            if n764 < 0 {
                self.ast_restore(sv765);
            }
            q758 = if n764 >= 0 { n764 } else { r762 };
        }
        if q758 < 0 {
            self.ast_restore(sv759);
        }
        let res = q758;
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_sumti_2(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q793: i32 = pos;
        let sv794 = self.ast_checkpoint();
        q793 = self.r_sumti_3(s, q793);
        if q793 >= 0 {
            let mut r797: i32 = q793;
            let sa801 = self.ast_checkpoint();
            let mut k798: i32 = 0;
            loop {
                let sv800 = self.ast_checkpoint();
                let mut q802: i32 = r797;
                let sv803 = self.ast_checkpoint();
                q802 = self.r_joik_ek(s, q802);
                if q802 >= 0 {
                    q802 = self.r_sumti_3(s, q802);
                }
                if q802 < 0 {
                    self.ast_restore(sv803);
                }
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
        if q793 < 0 {
            self.ast_restore(sv794);
        }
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
        let mut q806: i32 = pos;
        let sv807 = self.ast_checkpoint();
        q806 = self.r_sumti_4(s, q806);
        if q806 >= 0 {
            let mut r810: i32 = q806;
            let sv813 = self.ast_checkpoint();
            let mut q814: i32 = r810;
            let sv815 = self.ast_checkpoint();
            q814 = self.r_joik_ek(s, q814);
            if q814 >= 0 {
                q814 = optional!(self, s, q814, r_stag);
            }
            if q814 >= 0 {
                q814 = self.r_BO_clause(s, q814);
            }
            if q814 >= 0 {
                (q814, _) = self.repeat(s, q814, Self::r_free);
            }
            if q814 >= 0 {
                q814 = self.r_sumti_3(s, q814);
            }
            if q814 < 0 {
                self.ast_restore(sv815);
            }
            let n812 = q814;
            if n812 < 0 {
                self.ast_restore(sv813);
            }
            q806 = if n812 >= 0 { n812 } else { r810 };
        }
        if q806 < 0 {
            self.ast_restore(sv807);
        }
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
        if a830 < 0 {
            self.ast_restore(sv831);
        }
        res = a830;
        if res < 0 {
            let sv833 = self.ast_checkpoint();
            let mut q834: i32 = pos;
            let sv835 = self.ast_checkpoint();
            q834 = self.r_gek(s, q834);
            if q834 >= 0 {
                q834 = self.r_sumti(s, q834);
            }
            if q834 >= 0 {
                q834 = self.r_gik(s, q834);
            }
            if q834 >= 0 {
                q834 = self.r_sumti_4(s, q834);
            }
            if q834 < 0 {
                self.ast_restore(sv835);
            }
            let a832 = q834;
            if a832 < 0 {
                self.ast_restore(sv833);
            }
            res = a832;
        }
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_sumti_5(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv841 = self.ast_checkpoint();
        let mut q842: i32 = pos;
        let sv843 = self.ast_checkpoint();
        q842 = optional!(self, s, q842, r_quantifier);
        if q842 >= 0 {
            q842 = self.r_sumti_6(s, q842);
        }
        if q842 >= 0 {
            q842 = optional!(self, s, q842, r_relative_clauses);
        }
        if q842 < 0 {
            self.ast_restore(sv843);
        }
        let a840 = q842;
        if a840 < 0 {
            self.ast_restore(sv841);
        }
        res = a840;
        if res < 0 {
            let sv856 = self.ast_checkpoint();
            let mut q857: i32 = pos;
            let sv858 = self.ast_checkpoint();
            q857 = self.r_quantifier(s, q857);
            if q857 >= 0 {
                q857 = self.r_selbri(s, q857);
            }
            if q857 >= 0 {
                q857 = optional!(self, s, q857, r_KU_elidable);
            }
            if q857 >= 0 {
                (q857, _) = self.repeat(s, q857, Self::r_free);
            }
            if q857 >= 0 {
                q857 = optional!(self, s, q857, r_relative_clauses);
            }
            if q857 < 0 {
                self.ast_restore(sv858);
            }
            let a855 = q857;
            if a855 < 0 {
                self.ast_restore(sv856);
            }
            res = a855;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(170, pos);
        }
        let mut res: i32 = -1;
        let sv878 = self.ast_checkpoint();
        let mut q879: i32 = pos;
        let sv880 = self.ast_checkpoint();
        q879 = self.r_ZO_clause(s, q879);
        if q879 >= 0 {
            (q879, _) = self.repeat(s, q879, Self::r_free);
        }
        if q879 < 0 {
            self.ast_restore(sv880);
        }
        let a877 = q879;
        if a877 < 0 {
            self.ast_restore(sv878);
        }
        res = a877;
        if res < 0 {
            let sv889 = self.ast_checkpoint();
            let mut q890: i32 = pos;
            let sv891 = self.ast_checkpoint();
            q890 = self.r_ZOI_clause(s, q890);
            if q890 >= 0 {
                (q890, _) = self.repeat(s, q890, Self::r_free);
            }
            if q890 < 0 {
                self.ast_restore(sv891);
            }
            let a888 = q890;
            if a888 < 0 {
                self.ast_restore(sv889);
            }
            res = a888;
        }
        if res < 0 {
            let sv900 = self.ast_checkpoint();
            let mut q901: i32 = pos;
            let sv902 = self.ast_checkpoint();
            q901 = self.r_LOhU_clause(s, q901);
            if q901 >= 0 {
                (q901, _) = self.repeat(s, q901, Self::r_free);
            }
            if q901 < 0 {
                self.ast_restore(sv902);
            }
            let a899 = q901;
            if a899 < 0 {
                self.ast_restore(sv900);
            }
            res = a899;
        }
        if res < 0 {
            let sv911 = self.ast_checkpoint();
            let mut q912: i32 = pos;
            let sv913 = self.ast_checkpoint();
            q912 = self.r_lerfu_string(s, q912);
            if q912 >= 0 {
                q912 = self.not_ahead(s, q912, Self::r_MOI_clause);
            }
            if q912 >= 0 {
                q912 = optional!(self, s, q912, r_BOI_elidable);
            }
            if q912 >= 0 {
                (q912, _) = self.repeat(s, q912, Self::r_free);
            }
            if q912 < 0 {
                self.ast_restore(sv913);
            }
            let a910 = q912;
            if a910 < 0 {
                self.ast_restore(sv911);
            }
            res = a910;
        }
        if res < 0 {
            let sv931 = self.ast_checkpoint();
            let mut q932: i32 = pos;
            let sv933 = self.ast_checkpoint();
            q932 = self.r_LU_clause(s, q932);
            if q932 >= 0 {
                q932 = self.r_text(s, q932);
            }
            if q932 >= 0 {
                q932 = optional!(self, s, q932, r_LIhU_elidable);
            }
            if q932 >= 0 {
                (q932, _) = self.repeat(s, q932, Self::r_free);
            }
            if q932 < 0 {
                self.ast_restore(sv933);
            }
            let a930 = q932;
            if a930 < 0 {
                self.ast_restore(sv931);
            }
            res = a930;
        }
        if res < 0 {
            let sv948 = self.ast_checkpoint();
            let mut q949: i32 = pos;
            let sv950 = self.ast_checkpoint();
            let mut t951: i32 = -1;
            let sv953 = self.ast_checkpoint();
            let mut q954: i32 = q949;
            let sv955 = self.ast_checkpoint();
            q954 = self.r_LAhE_clause(s, q954);
            if q954 >= 0 {
                (q954, _) = self.repeat(s, q954, Self::r_free);
            }
            if q954 < 0 {
                self.ast_restore(sv955);
            }
            let a952 = q954;
            if a952 < 0 {
                self.ast_restore(sv953);
            }
            t951 = a952;
            if t951 < 0 {
                let sv964 = self.ast_checkpoint();
                let mut q965: i32 = q949;
                let sv966 = self.ast_checkpoint();
                q965 = self.r_NAhE_clause(s, q965);
                if q965 >= 0 {
                    q965 = self.r_BO_clause(s, q965);
                }
                if q965 >= 0 {
                    (q965, _) = self.repeat(s, q965, Self::r_free);
                }
                if q965 < 0 {
                    self.ast_restore(sv966);
                }
                let a963 = q965;
                if a963 < 0 {
                    self.ast_restore(sv964);
                }
                t951 = a963;
            }
            q949 = t951;
            if q949 >= 0 {
                q949 = optional!(self, s, q949, r_relative_clauses);
            }
            if q949 >= 0 {
                q949 = self.r_sumti(s, q949);
            }
            if q949 >= 0 {
                q949 = optional!(self, s, q949, r_LUhU_elidable);
            }
            if q949 >= 0 {
                (q949, _) = self.repeat(s, q949, Self::r_free);
            }
            if q949 < 0 {
                self.ast_restore(sv950);
            }
            let a947 = q949;
            if a947 < 0 {
                self.ast_restore(sv948);
            }
            res = a947;
        }
        if res < 0 {
            let sv993 = self.ast_checkpoint();
            let mut q994: i32 = pos;
            let sv995 = self.ast_checkpoint();
            q994 = self.r_KOhA_clause(s, q994);
            if q994 >= 0 {
                (q994, _) = self.repeat(s, q994, Self::r_free);
            }
            if q994 < 0 {
                self.ast_restore(sv995);
            }
            let a992 = q994;
            if a992 < 0 {
                self.ast_restore(sv993);
            }
            res = a992;
        }
        if res < 0 {
            let sv1004 = self.ast_checkpoint();
            let mut q1005: i32 = pos;
            let sv1006 = self.ast_checkpoint();
            q1005 = self.r_LA_clause(s, q1005);
            if q1005 >= 0 {
                (q1005, _) = self.repeat(s, q1005, Self::r_free);
            }
            if q1005 >= 0 {
                q1005 = optional!(self, s, q1005, r_relative_clauses);
            }
            if q1005 >= 0 {
                let sa1024 = self.ast_checkpoint();
                let (r1020, k1021) = self.repeat(s, q1005, Self::r_CMENE_clause);
                if k1021 < 1 {
                    self.ast_restore(sa1024);
                }
                q1005 = if k1021 >= 1 { r1020 } else { -1 };
            }
            if q1005 >= 0 {
                (q1005, _) = self.repeat(s, q1005, Self::r_free);
            }
            if q1005 < 0 {
                self.ast_restore(sv1006);
            }
            let a1003 = q1005;
            if a1003 < 0 {
                self.ast_restore(sv1004);
            }
            res = a1003;
        }
        if res < 0 {
            let sv1032 = self.ast_checkpoint();
            let mut q1033: i32 = pos;
            let sv1034 = self.ast_checkpoint();
            let mut t1035: i32 = -1;
            let sv1037 = self.ast_checkpoint();
            let a1036 = self.r_LA_clause(s, q1033);
            if a1036 < 0 {
                self.ast_restore(sv1037);
            }
            t1035 = a1036;
            if t1035 < 0 {
                let sv1039 = self.ast_checkpoint();
                let a1038 = self.r_LE_clause(s, q1033);
                if a1038 < 0 {
                    self.ast_restore(sv1039);
                }
                t1035 = a1038;
            }
            q1033 = t1035;
            if q1033 >= 0 {
                (q1033, _) = self.repeat(s, q1033, Self::r_free);
            }
            if q1033 >= 0 {
                q1033 = self.r_sumti_tail(s, q1033);
            }
            if q1033 >= 0 {
                q1033 = optional!(self, s, q1033, r_KU_elidable);
            }
            if q1033 >= 0 {
                (q1033, _) = self.repeat(s, q1033, Self::r_free);
            }
            if q1033 < 0 {
                self.ast_restore(sv1034);
            }
            let a1031 = q1033;
            if a1031 < 0 {
                self.ast_restore(sv1032);
            }
            res = a1031;
        }
        if res < 0 {
            let sv1059 = self.ast_checkpoint();
            let mut q1060: i32 = pos;
            let sv1061 = self.ast_checkpoint();
            q1060 = self.r_LI_clause(s, q1060);
            if q1060 >= 0 {
                (q1060, _) = self.repeat(s, q1060, Self::r_free);
            }
            if q1060 >= 0 {
                q1060 = self.r_mex(s, q1060);
            }
            if q1060 >= 0 {
                q1060 = optional!(self, s, q1060, r_LOhO_elidable);
            }
            if q1060 >= 0 {
                (q1060, _) = self.repeat(s, q1060, Self::r_free);
            }
            if q1060 < 0 {
                self.ast_restore(sv1061);
            }
            let a1058 = q1060;
            if a1058 < 0 {
                self.ast_restore(sv1059);
            }
            res = a1058;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(170, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sumti_tail(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 269);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(171, pos);
        }
        let mut res: i32 = -1;
        let sv1082 = self.ast_checkpoint();
        let mut q1083: i32 = pos;
        let sv1084 = self.ast_checkpoint();
        let mut r1086: i32 = q1083;
        let sv1089 = self.ast_checkpoint();
        let mut q1090: i32 = r1086;
        let sv1091 = self.ast_checkpoint();
        q1090 = self.r_sumti_6(s, q1090);
        if q1090 >= 0 {
            q1090 = optional!(self, s, q1090, r_relative_clauses);
        }
        if q1090 < 0 {
            self.ast_restore(sv1091);
        }
        let n1088 = q1090;
        if n1088 < 0 {
            self.ast_restore(sv1089);
        }
        q1083 = if n1088 >= 0 { n1088 } else { r1086 };
        if q1083 >= 0 {
            q1083 = self.r_sumti_tail_1(s, q1083);
        }
        if q1083 < 0 {
            self.ast_restore(sv1084);
        }
        let a1081 = q1083;
        if a1081 < 0 {
            self.ast_restore(sv1082);
        }
        res = a1081;
        if res < 0 {
            let sv1100 = self.ast_checkpoint();
            let mut q1101: i32 = pos;
            let sv1102 = self.ast_checkpoint();
            q1101 = self.r_relative_clauses(s, q1101);
            if q1101 >= 0 {
                q1101 = self.r_sumti_tail_1(s, q1101);
            }
            if q1101 < 0 {
                self.ast_restore(sv1102);
            }
            let a1099 = q1101;
            if a1099 < 0 {
                self.ast_restore(sv1100);
            }
            res = a1099;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(171, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_sumti_tail_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv1106 = self.ast_checkpoint();
        let mut q1107: i32 = pos;
        let sv1108 = self.ast_checkpoint();
        q1107 = self.r_selbri(s, q1107);
        if q1107 >= 0 {
            q1107 = optional!(self, s, q1107, r_relative_clauses);
        }
        if q1107 < 0 {
            self.ast_restore(sv1108);
        }
        let a1105 = q1107;
        if a1105 < 0 {
            self.ast_restore(sv1106);
        }
        res = a1105;
        if res < 0 {
            let sv1116 = self.ast_checkpoint();
            let mut q1117: i32 = pos;
            let sv1118 = self.ast_checkpoint();
            q1117 = self.r_quantifier(s, q1117);
            if q1117 >= 0 {
                q1117 = self.r_selbri(s, q1117);
            }
            if q1117 >= 0 {
                q1117 = optional!(self, s, q1117, r_relative_clauses);
            }
            if q1117 < 0 {
                self.ast_restore(sv1118);
            }
            let a1115 = q1117;
            if a1115 < 0 {
                self.ast_restore(sv1116);
            }
            res = a1115;
        }
        if res < 0 {
            let sv1127 = self.ast_checkpoint();
            let mut q1128: i32 = pos;
            let sv1129 = self.ast_checkpoint();
            q1128 = self.r_quantifier(s, q1128);
            if q1128 >= 0 {
                q1128 = self.r_sumti(s, q1128);
            }
            if q1128 < 0 {
                self.ast_restore(sv1129);
            }
            let a1126 = q1128;
            if a1126 < 0 {
                self.ast_restore(sv1127);
            }
            res = a1126;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(158, pos);
        }
        let mut q1132: i32 = pos;
        let sv1133 = self.ast_checkpoint();
        q1132 = self.r_relative_clause(s, q1132);
        if q1132 >= 0 {
            let mut r1136: i32 = q1132;
            let sa1140 = self.ast_checkpoint();
            let mut k1137: i32 = 0;
            loop {
                let sv1139 = self.ast_checkpoint();
                let mut q1141: i32 = r1136;
                let sv1142 = self.ast_checkpoint();
                q1141 = self.r_ZIhE_clause(s, q1141);
                if q1141 >= 0 {
                    (q1141, _) = self.repeat(s, q1141, Self::r_free);
                }
                if q1141 >= 0 {
                    q1141 = self.r_relative_clause(s, q1141);
                }
                if q1141 < 0 {
                    self.ast_restore(sv1142);
                }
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
        if q1132 < 0 {
            self.ast_restore(sv1133);
        }
        let res = q1132;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(158, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(157, pos);
        }
        let mut res: i32 = -1;
        let sv1152 = self.ast_checkpoint();
        let mut q1153: i32 = pos;
        let sv1154 = self.ast_checkpoint();
        q1153 = self.r_GOI_clause(s, q1153);
        if q1153 >= 0 {
            (q1153, _) = self.repeat(s, q1153, Self::r_free);
        }
        if q1153 >= 0 {
            q1153 = self.r_term(s, q1153);
        }
        if q1153 >= 0 {
            q1153 = optional!(self, s, q1153, r_GEhU_elidable);
        }
        if q1153 >= 0 {
            (q1153, _) = self.repeat(s, q1153, Self::r_free);
        }
        if q1153 < 0 {
            self.ast_restore(sv1154);
        }
        let a1151 = q1153;
        if a1151 < 0 {
            self.ast_restore(sv1152);
        }
        res = a1151;
        if res < 0 {
            let sv1175 = self.ast_checkpoint();
            let mut q1176: i32 = pos;
            let sv1177 = self.ast_checkpoint();
            q1176 = self.r_NOI_clause(s, q1176);
            if q1176 >= 0 {
                (q1176, _) = self.repeat(s, q1176, Self::r_free);
            }
            if q1176 >= 0 {
                q1176 = self.r_subsentence(s, q1176);
            }
            if q1176 >= 0 {
                q1176 = optional!(self, s, q1176, r_KUhO_elidable);
            }
            if q1176 >= 0 {
                (q1176, _) = self.repeat(s, q1176, Self::r_free);
            }
            if q1176 < 0 {
                self.ast_restore(sv1177);
            }
            let a1174 = q1176;
            if a1174 < 0 {
                self.ast_restore(sv1175);
            }
            res = a1174;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(157, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(161, pos);
        }
        let mut q1197: i32 = pos;
        let sv1198 = self.ast_checkpoint();
        q1197 = optional!(self, s, q1197, r_tag);
        if q1197 >= 0 {
            q1197 = self.r_selbri_1(s, q1197);
        }
        if q1197 < 0 {
            self.ast_restore(sv1198);
        }
        let res = q1197;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(161, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_selbri_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut res: i32 = -1;
        let sv1206 = self.ast_checkpoint();
        let a1205 = self.r_selbri_2(s, pos);
        if a1205 < 0 {
            self.ast_restore(sv1206);
        }
        res = a1205;
        if res < 0 {
            let sv1208 = self.ast_checkpoint();
            let mut q1209: i32 = pos;
            let sv1210 = self.ast_checkpoint();
            q1209 = self.r_NA_clause(s, q1209);
            if q1209 >= 0 {
                (q1209, _) = self.repeat(s, q1209, Self::r_free);
            }
            if q1209 >= 0 {
                q1209 = self.r_selbri(s, q1209);
            }
            if q1209 < 0 {
                self.ast_restore(sv1210);
            }
            let a1207 = q1209;
            if a1207 < 0 {
                self.ast_restore(sv1208);
            }
            res = a1207;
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
        let mut q1219: i32 = pos;
        let sv1220 = self.ast_checkpoint();
        q1219 = self.r_selbri_3(s, q1219);
        if q1219 >= 0 {
            let mut r1223: i32 = q1219;
            let sv1226 = self.ast_checkpoint();
            let mut q1227: i32 = r1223;
            let sv1228 = self.ast_checkpoint();
            q1227 = self.r_CO_clause(s, q1227);
            if q1227 >= 0 {
                (q1227, _) = self.repeat(s, q1227, Self::r_free);
            }
            if q1227 >= 0 {
                q1227 = self.r_selbri_2(s, q1227);
            }
            if q1227 < 0 {
                self.ast_restore(sv1228);
            }
            let n1225 = q1227;
            if n1225 < 0 {
                self.ast_restore(sv1226);
            }
            q1219 = if n1225 >= 0 { n1225 } else { r1223 };
        }
        if q1219 < 0 {
            self.ast_restore(sv1220);
        }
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
        let mut q1242: i32 = pos;
        let sv1243 = self.ast_checkpoint();
        q1242 = self.r_selbri_5(s, q1242);
        if q1242 >= 0 {
            let mut r1246: i32 = q1242;
            let sa1250 = self.ast_checkpoint();
            let mut k1247: i32 = 0;
            loop {
                let sv1249 = self.ast_checkpoint();
                let mut n1248: i32 = -1;
                let sv1252 = self.ast_checkpoint();
                let mut q1253: i32 = r1246;
                let sv1254 = self.ast_checkpoint();
                q1253 = self.r_joik_jek(s, q1253);
                if q1253 >= 0 {
                    q1253 = self.r_selbri_5(s, q1253);
                }
                if q1253 < 0 {
                    self.ast_restore(sv1254);
                }
                let a1251 = q1253;
                if a1251 < 0 {
                    self.ast_restore(sv1252);
                }
                n1248 = a1251;
                if n1248 < 0 {
                    let sv1258 = self.ast_checkpoint();
                    let mut q1259: i32 = r1246;
                    let sv1260 = self.ast_checkpoint();
                    q1259 = self.r_joik(s, q1259);
                    if q1259 >= 0 {
                        q1259 = optional!(self, s, q1259, r_stag);
                    }
                    if q1259 >= 0 {
                        q1259 = self.r_KE_clause(s, q1259);
                    }
                    if q1259 >= 0 {
                        (q1259, _) = self.repeat(s, q1259, Self::r_free);
                    }
                    if q1259 >= 0 {
                        q1259 = self.r_selbri_3(s, q1259);
                    }
                    if q1259 >= 0 {
                        q1259 = optional!(self, s, q1259, r_KEhE_elidable);
                    }
                    if q1259 >= 0 {
                        (q1259, _) = self.repeat(s, q1259, Self::r_free);
                    }
                    if q1259 < 0 {
                        self.ast_restore(sv1260);
                    }
                    let a1257 = q1259;
                    if a1257 < 0 {
                        self.ast_restore(sv1258);
                    }
                    n1248 = a1257;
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
        if q1242 < 0 {
            self.ast_restore(sv1243);
        }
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
        let mut q1286: i32 = pos;
        let sv1287 = self.ast_checkpoint();
        q1286 = self.r_selbri_6(s, q1286);
        if q1286 >= 0 {
            let mut r1290: i32 = q1286;
            let sv1293 = self.ast_checkpoint();
            let mut q1294: i32 = r1290;
            let sv1295 = self.ast_checkpoint();
            let mut t1296: i32 = -1;
            let sv1298 = self.ast_checkpoint();
            let a1297 = self.r_jek(s, q1294);
            if a1297 < 0 {
                self.ast_restore(sv1298);
            }
            t1296 = a1297;
            if t1296 < 0 {
                let sv1300 = self.ast_checkpoint();
                let a1299 = self.r_joik(s, q1294);
                if a1299 < 0 {
                    self.ast_restore(sv1300);
                }
                t1296 = a1299;
            }
            q1294 = t1296;
            if q1294 >= 0 {
                q1294 = optional!(self, s, q1294, r_stag);
            }
            if q1294 >= 0 {
                q1294 = self.r_BO_clause(s, q1294);
            }
            if q1294 >= 0 {
                (q1294, _) = self.repeat(s, q1294, Self::r_free);
            }
            if q1294 >= 0 {
                q1294 = self.r_selbri_5(s, q1294);
            }
            if q1294 < 0 {
                self.ast_restore(sv1295);
            }
            let n1292 = q1294;
            if n1292 < 0 {
                self.ast_restore(sv1293);
            }
            q1286 = if n1292 >= 0 { n1292 } else { r1290 };
        }
        if q1286 < 0 {
            self.ast_restore(sv1287);
        }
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
        let sv1315 = self.ast_checkpoint();
        let mut q1316: i32 = pos;
        let sv1317 = self.ast_checkpoint();
        q1316 = self.r_tanru_unit(s, q1316);
        if q1316 >= 0 {
            let mut r1320: i32 = q1316;
            let sv1323 = self.ast_checkpoint();
            let mut q1324: i32 = r1320;
            let sv1325 = self.ast_checkpoint();
            q1324 = self.r_BO_clause(s, q1324);
            if q1324 >= 0 {
                (q1324, _) = self.repeat(s, q1324, Self::r_free);
            }
            if q1324 >= 0 {
                q1324 = self.r_selbri_6(s, q1324);
            }
            if q1324 < 0 {
                self.ast_restore(sv1325);
            }
            let n1322 = q1324;
            if n1322 < 0 {
                self.ast_restore(sv1323);
            }
            q1316 = if n1322 >= 0 { n1322 } else { r1320 };
        }
        if q1316 < 0 {
            self.ast_restore(sv1317);
        }
        let a1314 = q1316;
        if a1314 < 0 {
            self.ast_restore(sv1315);
        }
        res = a1314;
        if res < 0 {
            let sv1335 = self.ast_checkpoint();
            let mut q1336: i32 = pos;
            let sv1337 = self.ast_checkpoint();
            q1336 = optional!(self, s, q1336, r_NAhE_clause);
            if q1336 >= 0 {
                (q1336, _) = self.repeat(s, q1336, Self::r_free);
            }
            if q1336 >= 0 {
                q1336 = self.r_guhek(s, q1336);
            }
            if q1336 >= 0 {
                q1336 = self.r_selbri(s, q1336);
            }
            if q1336 >= 0 {
                q1336 = self.r_gik(s, q1336);
            }
            if q1336 >= 0 {
                q1336 = self.r_selbri_6(s, q1336);
            }
            if q1336 < 0 {
                self.ast_restore(sv1337);
            }
            let a1334 = q1336;
            if a1334 < 0 {
                self.ast_restore(sv1335);
            }
            res = a1334;
        }
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_tanru_unit(&mut self, s: &[u8], pos: i32) -> i32 {
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(174, pos);
        }
        let mut q1353: i32 = pos;
        let sv1354 = self.ast_checkpoint();
        q1353 = self.r_tanru_unit_1(s, q1353);
        if q1353 >= 0 {
            let mut r1357: i32 = q1353;
            let sa1361 = self.ast_checkpoint();
            let mut k1358: i32 = 0;
            loop {
                let sv1360 = self.ast_checkpoint();
                let mut q1362: i32 = r1357;
                let sv1363 = self.ast_checkpoint();
                q1362 = self.r_CEI_clause(s, q1362);
                if q1362 >= 0 {
                    (q1362, _) = self.repeat(s, q1362, Self::r_free);
                }
                if q1362 >= 0 {
                    q1362 = self.r_tanru_unit_1(s, q1362);
                }
                if q1362 < 0 {
                    self.ast_restore(sv1363);
                }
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
        if q1353 < 0 {
            self.ast_restore(sv1354);
        }
        let res = q1353;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(174, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.note_max_pos(res);
        res
    }
    #[inline]
    pub(crate) fn r_tanru_unit_1(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q1372: i32 = pos;
        let sv1373 = self.ast_checkpoint();
        q1372 = self.r_tanru_unit_2(s, q1372);
        if q1372 >= 0 {
            q1372 = optional!(self, s, q1372, r_linkargs);
        }
        if q1372 < 0 {
            self.ast_restore(sv1373);
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(175, pos);
        }
        let mut res: i32 = -1;
        let sv1381 = self.ast_checkpoint();
        let mut q1382: i32 = pos;
        let sv1383 = self.ast_checkpoint();
        q1382 = self.r_GOhA_clause(s, q1382);
        if q1382 >= 0 {
            q1382 = optional!(self, s, q1382, r_RAhO_clause);
        }
        if q1382 >= 0 {
            (q1382, _) = self.repeat(s, q1382, Self::r_free);
        }
        if q1382 < 0 {
            self.ast_restore(sv1383);
        }
        let a1380 = q1382;
        if a1380 < 0 {
            self.ast_restore(sv1381);
        }
        res = a1380;
        if res < 0 {
            let sv1397 = self.ast_checkpoint();
            let mut q1398: i32 = pos;
            let sv1399 = self.ast_checkpoint();
            q1398 = self.r_BRIVLA_clause(s, q1398);
            if q1398 >= 0 {
                (q1398, _) = self.repeat(s, q1398, Self::r_free);
            }
            if q1398 < 0 {
                self.ast_restore(sv1399);
            }
            let a1396 = q1398;
            if a1396 < 0 {
                self.ast_restore(sv1397);
            }
            res = a1396;
        }
        if res < 0 {
            let sv1408 = self.ast_checkpoint();
            let mut q1409: i32 = pos;
            let sv1410 = self.ast_checkpoint();
            q1409 = self.r_KE_clause(s, q1409);
            if q1409 >= 0 {
                (q1409, _) = self.repeat(s, q1409, Self::r_free);
            }
            if q1409 >= 0 {
                q1409 = self.r_selbri_3(s, q1409);
            }
            if q1409 >= 0 {
                q1409 = optional!(self, s, q1409, r_KEhE_elidable);
            }
            if q1409 >= 0 {
                (q1409, _) = self.repeat(s, q1409, Self::r_free);
            }
            if q1409 < 0 {
                self.ast_restore(sv1410);
            }
            let a1407 = q1409;
            if a1407 < 0 {
                self.ast_restore(sv1408);
            }
            res = a1407;
        }
        if res < 0 {
            let sv1431 = self.ast_checkpoint();
            let mut q1432: i32 = pos;
            let sv1433 = self.ast_checkpoint();
            q1432 = self.r_ME_clause(s, q1432);
            if q1432 >= 0 {
                (q1432, _) = self.repeat(s, q1432, Self::r_free);
            }
            if q1432 >= 0 {
                let mut t1441: i32 = -1;
                let sv1443 = self.ast_checkpoint();
                let a1442 = self.r_sumti(s, q1432);
                if a1442 < 0 {
                    self.ast_restore(sv1443);
                }
                t1441 = a1442;
                if t1441 < 0 {
                    let sv1445 = self.ast_checkpoint();
                    let a1444 = self.r_lerfu_string(s, q1432);
                    if a1444 < 0 {
                        self.ast_restore(sv1445);
                    }
                    t1441 = a1444;
                }
                q1432 = t1441;
            }
            if q1432 >= 0 {
                q1432 = optional!(self, s, q1432, r_MEhU_elidable);
            }
            if q1432 >= 0 {
                (q1432, _) = self.repeat(s, q1432, Self::r_free);
            }
            if q1432 >= 0 {
                q1432 = optional!(self, s, q1432, r_MOI_clause);
            }
            if q1432 >= 0 {
                (q1432, _) = self.repeat(s, q1432, Self::r_free);
            }
            if q1432 < 0 {
                self.ast_restore(sv1433);
            }
            let a1430 = q1432;
            if a1430 < 0 {
                self.ast_restore(sv1431);
            }
            res = a1430;
        }
        if res < 0 {
            let sv1469 = self.ast_checkpoint();
            let mut q1470: i32 = pos;
            let sv1471 = self.ast_checkpoint();
            let mut t1472: i32 = -1;
            let sv1474 = self.ast_checkpoint();
            let a1473 = self.r_number(s, q1470);
            if a1473 < 0 {
                self.ast_restore(sv1474);
            }
            t1472 = a1473;
            if t1472 < 0 {
                let sv1476 = self.ast_checkpoint();
                let a1475 = self.r_lerfu_string(s, q1470);
                if a1475 < 0 {
                    self.ast_restore(sv1476);
                }
                t1472 = a1475;
            }
            q1470 = t1472;
            if q1470 >= 0 {
                q1470 = self.r_MOI_clause(s, q1470);
            }
            if q1470 >= 0 {
                (q1470, _) = self.repeat(s, q1470, Self::r_free);
            }
            if q1470 < 0 {
                self.ast_restore(sv1471);
            }
            let a1468 = q1470;
            if a1468 < 0 {
                self.ast_restore(sv1469);
            }
            res = a1468;
        }
        if res < 0 {
            let sv1485 = self.ast_checkpoint();
            let mut q1486: i32 = pos;
            let sv1487 = self.ast_checkpoint();
            q1486 = self.r_NUhA_clause(s, q1486);
            if q1486 >= 0 {
                (q1486, _) = self.repeat(s, q1486, Self::r_free);
            }
            if q1486 >= 0 {
                q1486 = self.r_mex_operator(s, q1486);
            }
            if q1486 < 0 {
                self.ast_restore(sv1487);
            }
            let a1484 = q1486;
            if a1484 < 0 {
                self.ast_restore(sv1485);
            }
            res = a1484;
        }
        if res < 0 {
            let sv1497 = self.ast_checkpoint();
            let mut q1498: i32 = pos;
            let sv1499 = self.ast_checkpoint();
            q1498 = self.r_SE_clause(s, q1498);
            if q1498 >= 0 {
                (q1498, _) = self.repeat(s, q1498, Self::r_free);
            }
            if q1498 >= 0 {
                q1498 = self.r_tanru_unit_2(s, q1498);
            }
            if q1498 < 0 {
                self.ast_restore(sv1499);
            }
            let a1496 = q1498;
            if a1496 < 0 {
                self.ast_restore(sv1497);
            }
            res = a1496;
        }
        if res < 0 {
            let sv1509 = self.ast_checkpoint();
            let mut q1510: i32 = pos;
            let sv1511 = self.ast_checkpoint();
            q1510 = self.r_JAI_clause(s, q1510);
            if q1510 >= 0 {
                (q1510, _) = self.repeat(s, q1510, Self::r_free);
            }
            if q1510 >= 0 {
                q1510 = optional!(self, s, q1510, r_tag);
            }
            if q1510 >= 0 {
                q1510 = self.r_tanru_unit_2(s, q1510);
            }
            if q1510 < 0 {
                self.ast_restore(sv1511);
            }
            let a1508 = q1510;
            if a1508 < 0 {
                self.ast_restore(sv1509);
            }
            res = a1508;
        }
        if res < 0 {
            let sv1526 = self.ast_checkpoint();
            let mut q1527: i32 = pos;
            let sv1528 = self.ast_checkpoint();
            q1527 = self.r_NAhE_clause(s, q1527);
            if q1527 >= 0 {
                (q1527, _) = self.repeat(s, q1527, Self::r_free);
            }
            if q1527 >= 0 {
                q1527 = self.r_tanru_unit_2(s, q1527);
            }
            if q1527 < 0 {
                self.ast_restore(sv1528);
            }
            let a1525 = q1527;
            if a1525 < 0 {
                self.ast_restore(sv1526);
            }
            res = a1525;
        }
        if res < 0 {
            let sv1538 = self.ast_checkpoint();
            let mut q1539: i32 = pos;
            let sv1540 = self.ast_checkpoint();
            q1539 = self.r_NU_clause(s, q1539);
            if q1539 >= 0 {
                q1539 = optional!(self, s, q1539, r_NAI_clause);
            }
            if q1539 >= 0 {
                (q1539, _) = self.repeat(s, q1539, Self::r_free);
            }
            if q1539 >= 0 {
                let mut r1554: i32 = q1539;
                let sa1558 = self.ast_checkpoint();
                let mut k1555: i32 = 0;
                loop {
                    let sv1557 = self.ast_checkpoint();
                    let mut q1559: i32 = r1554;
                    let sv1560 = self.ast_checkpoint();
                    q1559 = self.r_joik_jek(s, q1559);
                    if q1559 >= 0 {
                        q1559 = self.r_NU_clause(s, q1559);
                    }
                    if q1559 >= 0 {
                        q1559 = optional!(self, s, q1559, r_NAI_clause);
                    }
                    if q1559 >= 0 {
                        (q1559, _) = self.repeat(s, q1559, Self::r_free);
                    }
                    if q1559 < 0 {
                        self.ast_restore(sv1560);
                    }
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
            if q1539 >= 0 {
                q1539 = self.r_subsentence(s, q1539);
            }
            if q1539 >= 0 {
                q1539 = optional!(self, s, q1539, r_KEI_elidable);
            }
            if q1539 >= 0 {
                (q1539, _) = self.repeat(s, q1539, Self::r_free);
            }
            if q1539 < 0 {
                self.ast_restore(sv1540);
            }
            let a1537 = q1539;
            if a1537 < 0 {
                self.ast_restore(sv1538);
            }
            res = a1537;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(175, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(145, pos);
        }
        let mut q1586: i32 = pos;
        let sv1587 = self.ast_checkpoint();
        q1586 = self.r_BE_clause(s, q1586);
        if q1586 >= 0 {
            (q1586, _) = self.repeat(s, q1586, Self::r_free);
        }
        if q1586 >= 0 {
            q1586 = self.r_term(s, q1586);
        }
        if q1586 >= 0 {
            q1586 = optional!(self, s, q1586, r_links);
        }
        if q1586 >= 0 {
            q1586 = optional!(self, s, q1586, r_BEhO_elidable);
        }
        if q1586 >= 0 {
            (q1586, _) = self.repeat(s, q1586, Self::r_free);
        }
        if q1586 < 0 {
            self.ast_restore(sv1587);
        }
        let res = q1586;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(145, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(146, pos);
        }
        let mut q1612: i32 = pos;
        let sv1613 = self.ast_checkpoint();
        q1612 = self.r_BEI_clause(s, q1612);
        if q1612 >= 0 {
            (q1612, _) = self.repeat(s, q1612, Self::r_free);
        }
        if q1612 >= 0 {
            q1612 = self.r_term(s, q1612);
        }
        if q1612 >= 0 {
            q1612 = optional!(self, s, q1612, r_links);
        }
        if q1612 < 0 {
            self.ast_restore(sv1613);
        }
        let res = q1612;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(146, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(156, pos);
        }
        let mut res: i32 = -1;
        let sv1628 = self.ast_checkpoint();
        let mut q1629: i32 = pos;
        let sv1630 = self.ast_checkpoint();
        q1629 = self.r_number(s, q1629);
        if q1629 >= 0 {
            q1629 = self.not_ahead(s, q1629, Self::r_MOI_clause);
        }
        if q1629 >= 0 {
            q1629 = optional!(self, s, q1629, r_BOI_elidable);
        }
        if q1629 >= 0 {
            (q1629, _) = self.repeat(s, q1629, Self::r_free);
        }
        if q1629 < 0 {
            self.ast_restore(sv1630);
        }
        let a1627 = q1629;
        if a1627 < 0 {
            self.ast_restore(sv1628);
        }
        res = a1627;
        if res < 0 {
            let sv1648 = self.ast_checkpoint();
            let mut q1649: i32 = pos;
            let sv1650 = self.ast_checkpoint();
            q1649 = self.r_VEI_clause(s, q1649);
            if q1649 >= 0 {
                (q1649, _) = self.repeat(s, q1649, Self::r_free);
            }
            if q1649 >= 0 {
                q1649 = self.r_mex(s, q1649);
            }
            if q1649 >= 0 {
                q1649 = optional!(self, s, q1649, r_VEhO_elidable);
            }
            if q1649 >= 0 {
                (q1649, _) = self.repeat(s, q1649, Self::r_free);
            }
            if q1649 < 0 {
                self.ast_restore(sv1650);
            }
            let a1647 = q1649;
            if a1647 < 0 {
                self.ast_restore(sv1648);
            }
            res = a1647;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(156, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(148, pos);
        }
        let mut res: i32 = -1;
        let sv1671 = self.ast_checkpoint();
        let mut q1672: i32 = pos;
        let sv1673 = self.ast_checkpoint();
        q1672 = self.r_mex_1(s, q1672);
        if q1672 >= 0 {
            let mut r1676: i32 = q1672;
            let sa1680 = self.ast_checkpoint();
            let mut k1677: i32 = 0;
            loop {
                let sv1679 = self.ast_checkpoint();
                let mut q1681: i32 = r1676;
                let sv1682 = self.ast_checkpoint();
                q1681 = self.r_operator(s, q1681);
                if q1681 >= 0 {
                    q1681 = self.r_mex_1(s, q1681);
                }
                if q1681 < 0 {
                    self.ast_restore(sv1682);
                }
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
        if q1672 < 0 {
            self.ast_restore(sv1673);
        }
        let a1670 = q1672;
        if a1670 < 0 {
            self.ast_restore(sv1671);
        }
        res = a1670;
        if res < 0 {
            let sv1686 = self.ast_checkpoint();
            let a1685 = self.r_rp_clause(s, pos);
            if a1685 < 0 {
                self.ast_restore(sv1686);
            }
            res = a1685;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(148, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let mut q1687: i32 = pos;
        let sv1688 = self.ast_checkpoint();
        q1687 = self.r_mex_2(s, q1687);
        if q1687 >= 0 {
            let mut r1691: i32 = q1687;
            let sv1694 = self.ast_checkpoint();
            let mut q1695: i32 = r1691;
            let sv1696 = self.ast_checkpoint();
            q1695 = self.r_BIhE_clause(s, q1695);
            if q1695 >= 0 {
                (q1695, _) = self.repeat(s, q1695, Self::r_free);
            }
            if q1695 >= 0 {
                q1695 = self.r_operator(s, q1695);
            }
            if q1695 >= 0 {
                q1695 = self.r_mex_1(s, q1695);
            }
            if q1695 < 0 {
                self.ast_restore(sv1696);
            }
            let n1693 = q1695;
            if n1693 < 0 {
                self.ast_restore(sv1694);
            }
            q1687 = if n1693 >= 0 { n1693 } else { r1691 };
        }
        if q1687 < 0 {
            self.ast_restore(sv1688);
        }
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
        if a1706 < 0 {
            self.ast_restore(sv1707);
        }
        res = a1706;
        if res < 0 {
            let sv1709 = self.ast_checkpoint();
            let mut q1710: i32 = pos;
            let sv1711 = self.ast_checkpoint();
            q1710 = optional!(self, s, q1710, r_PEhO_clause);
            if q1710 >= 0 {
                (q1710, _) = self.repeat(s, q1710, Self::r_free);
            }
            if q1710 >= 0 {
                q1710 = self.r_operator(s, q1710);
            }
            if q1710 >= 0 {
                let sa1729 = self.ast_checkpoint();
                let (r1725, k1726) = self.repeat(s, q1710, Self::r_mex_2);
                if k1726 < 1 {
                    self.ast_restore(sa1729);
                }
                q1710 = if k1726 >= 1 { r1725 } else { -1 };
            }
            if q1710 >= 0 {
                q1710 = optional!(self, s, q1710, r_KUhE_elidable);
            }
            if q1710 >= 0 {
                (q1710, _) = self.repeat(s, q1710, Self::r_free);
            }
            if q1710 < 0 {
                self.ast_restore(sv1711);
            }
            let a1708 = q1710;
            if a1708 < 0 {
                self.ast_restore(sv1709);
            }
            res = a1708;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(159, pos);
        }
        let mut q1741: i32 = pos;
        let sv1742 = self.ast_checkpoint();
        q1741 = self.r_FUhA_clause(s, q1741);
        if q1741 >= 0 {
            (q1741, _) = self.repeat(s, q1741, Self::r_free);
        }
        if q1741 >= 0 {
            q1741 = self.r_rp_expression(s, q1741);
        }
        if q1741 < 0 {
            self.ast_restore(sv1742);
        }
        let res = q1741;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(159, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let mut q1751: i32 = pos;
        let sv1752 = self.ast_checkpoint();
        q1751 = self.r_operand(s, q1751);
        if q1751 >= 0 {
            let mut r1755: i32 = q1751;
            let sa1759 = self.ast_checkpoint();
            let mut k1756: i32 = 0;
            loop {
                let sv1758 = self.ast_checkpoint();
                let mut q1760: i32 = r1755;
                let sv1761 = self.ast_checkpoint();
                q1760 = self.r_rp_expression(s, q1760);
                if q1760 >= 0 {
                    q1760 = self.r_operator(s, q1760);
                }
                if q1760 < 0 {
                    self.ast_restore(sv1761);
                }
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
        if q1751 < 0 {
            self.ast_restore(sv1752);
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(152, pos);
        }
        let mut q1764: i32 = pos;
        let sv1765 = self.ast_checkpoint();
        q1764 = self.r_operator_1(s, q1764);
        if q1764 >= 0 {
            let mut r1768: i32 = q1764;
            let sa1772 = self.ast_checkpoint();
            let mut k1769: i32 = 0;
            loop {
                let sv1771 = self.ast_checkpoint();
                let mut n1770: i32 = -1;
                let sv1774 = self.ast_checkpoint();
                let mut q1775: i32 = r1768;
                let sv1776 = self.ast_checkpoint();
                q1775 = self.r_joik_jek(s, q1775);
                if q1775 >= 0 {
                    q1775 = self.r_operator_1(s, q1775);
                }
                if q1775 < 0 {
                    self.ast_restore(sv1776);
                }
                let a1773 = q1775;
                if a1773 < 0 {
                    self.ast_restore(sv1774);
                }
                n1770 = a1773;
                if n1770 < 0 {
                    let sv1780 = self.ast_checkpoint();
                    let mut q1781: i32 = r1768;
                    let sv1782 = self.ast_checkpoint();
                    q1781 = self.r_joik(s, q1781);
                    if q1781 >= 0 {
                        q1781 = optional!(self, s, q1781, r_stag);
                    }
                    if q1781 >= 0 {
                        q1781 = self.r_KE_clause(s, q1781);
                    }
                    if q1781 >= 0 {
                        (q1781, _) = self.repeat(s, q1781, Self::r_free);
                    }
                    if q1781 >= 0 {
                        q1781 = self.r_operator(s, q1781);
                    }
                    if q1781 >= 0 {
                        q1781 = optional!(self, s, q1781, r_KEhE_elidable);
                    }
                    if q1781 >= 0 {
                        (q1781, _) = self.repeat(s, q1781, Self::r_free);
                    }
                    if q1781 < 0 {
                        self.ast_restore(sv1782);
                    }
                    let a1779 = q1781;
                    if a1779 < 0 {
                        self.ast_restore(sv1780);
                    }
                    n1770 = a1779;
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
        if q1764 < 0 {
            self.ast_restore(sv1765);
        }
        let res = q1764;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(152, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        if a1808 < 0 {
            self.ast_restore(sv1809);
        }
        res = a1808;
        if res < 0 {
            let sv1811 = self.ast_checkpoint();
            let mut q1812: i32 = pos;
            let sv1813 = self.ast_checkpoint();
            q1812 = self.r_guhek(s, q1812);
            if q1812 >= 0 {
                q1812 = self.r_operator_1(s, q1812);
            }
            if q1812 >= 0 {
                q1812 = self.r_gik(s, q1812);
            }
            if q1812 >= 0 {
                q1812 = self.r_operator_2(s, q1812);
            }
            if q1812 < 0 {
                self.ast_restore(sv1813);
            }
            let a1810 = q1812;
            if a1810 < 0 {
                self.ast_restore(sv1811);
            }
            res = a1810;
        }
        if res < 0 {
            let sv1819 = self.ast_checkpoint();
            let mut q1820: i32 = pos;
            let sv1821 = self.ast_checkpoint();
            q1820 = self.r_operator_2(s, q1820);
            if q1820 >= 0 {
                let mut t1823: i32 = -1;
                let sv1825 = self.ast_checkpoint();
                let a1824 = self.r_jek(s, q1820);
                if a1824 < 0 {
                    self.ast_restore(sv1825);
                }
                t1823 = a1824;
                if t1823 < 0 {
                    let sv1827 = self.ast_checkpoint();
                    let a1826 = self.r_joik(s, q1820);
                    if a1826 < 0 {
                        self.ast_restore(sv1827);
                    }
                    t1823 = a1826;
                }
                q1820 = t1823;
            }
            if q1820 >= 0 {
                q1820 = optional!(self, s, q1820, r_stag);
            }
            if q1820 >= 0 {
                q1820 = self.r_BO_clause(s, q1820);
            }
            if q1820 >= 0 {
                (q1820, _) = self.repeat(s, q1820, Self::r_free);
            }
            if q1820 >= 0 {
                q1820 = self.r_operator_1(s, q1820);
            }
            if q1820 < 0 {
                self.ast_restore(sv1821);
            }
            let a1818 = q1820;
            if a1818 < 0 {
                self.ast_restore(sv1819);
            }
            res = a1818;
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
        if a1841 < 0 {
            self.ast_restore(sv1842);
        }
        res = a1841;
        if res < 0 {
            let sv1844 = self.ast_checkpoint();
            let mut q1845: i32 = pos;
            let sv1846 = self.ast_checkpoint();
            q1845 = self.r_KE_clause(s, q1845);
            if q1845 >= 0 {
                (q1845, _) = self.repeat(s, q1845, Self::r_free);
            }
            if q1845 >= 0 {
                q1845 = self.r_operator(s, q1845);
            }
            if q1845 >= 0 {
                q1845 = optional!(self, s, q1845, r_KEhE_elidable);
            }
            if q1845 >= 0 {
                (q1845, _) = self.repeat(s, q1845, Self::r_free);
            }
            if q1845 < 0 {
                self.ast_restore(sv1846);
            }
            let a1843 = q1845;
            if a1843 < 0 {
                self.ast_restore(sv1844);
            }
            res = a1843;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(149, pos);
        }
        let mut res: i32 = -1;
        let sv1867 = self.ast_checkpoint();
        let mut q1868: i32 = pos;
        let sv1869 = self.ast_checkpoint();
        q1868 = self.r_SE_clause(s, q1868);
        if q1868 >= 0 {
            (q1868, _) = self.repeat(s, q1868, Self::r_free);
        }
        if q1868 >= 0 {
            q1868 = self.r_mex_operator(s, q1868);
        }
        if q1868 < 0 {
            self.ast_restore(sv1869);
        }
        let a1866 = q1868;
        if a1866 < 0 {
            self.ast_restore(sv1867);
        }
        res = a1866;
        if res < 0 {
            let sv1879 = self.ast_checkpoint();
            let mut q1880: i32 = pos;
            let sv1881 = self.ast_checkpoint();
            q1880 = self.r_NAhE_clause(s, q1880);
            if q1880 >= 0 {
                (q1880, _) = self.repeat(s, q1880, Self::r_free);
            }
            if q1880 >= 0 {
                q1880 = self.r_mex_operator(s, q1880);
            }
            if q1880 < 0 {
                self.ast_restore(sv1881);
            }
            let a1878 = q1880;
            if a1878 < 0 {
                self.ast_restore(sv1879);
            }
            res = a1878;
        }
        if res < 0 {
            let sv1891 = self.ast_checkpoint();
            let mut q1892: i32 = pos;
            let sv1893 = self.ast_checkpoint();
            q1892 = self.r_MAhO_clause(s, q1892);
            if q1892 >= 0 {
                (q1892, _) = self.repeat(s, q1892, Self::r_free);
            }
            if q1892 >= 0 {
                q1892 = self.r_mex(s, q1892);
            }
            if q1892 >= 0 {
                q1892 = optional!(self, s, q1892, r_TEhU_elidable);
            }
            if q1892 >= 0 {
                (q1892, _) = self.repeat(s, q1892, Self::r_free);
            }
            if q1892 < 0 {
                self.ast_restore(sv1893);
            }
            let a1890 = q1892;
            if a1890 < 0 {
                self.ast_restore(sv1891);
            }
            res = a1890;
        }
        if res < 0 {
            let sv1914 = self.ast_checkpoint();
            let mut q1915: i32 = pos;
            let sv1916 = self.ast_checkpoint();
            q1915 = self.r_NAhU_clause(s, q1915);
            if q1915 >= 0 {
                (q1915, _) = self.repeat(s, q1915, Self::r_free);
            }
            if q1915 >= 0 {
                q1915 = self.r_selbri(s, q1915);
            }
            if q1915 >= 0 {
                q1915 = optional!(self, s, q1915, r_TEhU_elidable);
            }
            if q1915 >= 0 {
                (q1915, _) = self.repeat(s, q1915, Self::r_free);
            }
            if q1915 < 0 {
                self.ast_restore(sv1916);
            }
            let a1913 = q1915;
            if a1913 < 0 {
                self.ast_restore(sv1914);
            }
            res = a1913;
        }
        if res < 0 {
            let sv1937 = self.ast_checkpoint();
            let mut q1938: i32 = pos;
            let sv1939 = self.ast_checkpoint();
            q1938 = self.r_VUhU_clause(s, q1938);
            if q1938 >= 0 {
                (q1938, _) = self.repeat(s, q1938, Self::r_free);
            }
            if q1938 < 0 {
                self.ast_restore(sv1939);
            }
            let a1936 = q1938;
            if a1936 < 0 {
                self.ast_restore(sv1937);
            }
            res = a1936;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(149, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(151, pos);
        }
        let mut q1947: i32 = pos;
        let sv1948 = self.ast_checkpoint();
        q1947 = self.r_operand_1(s, q1947);
        if q1947 >= 0 {
            let mut r1951: i32 = q1947;
            let sv1954 = self.ast_checkpoint();
            let mut q1955: i32 = r1951;
            let sv1956 = self.ast_checkpoint();
            q1955 = self.r_joik_ek(s, q1955);
            if q1955 >= 0 {
                q1955 = optional!(self, s, q1955, r_stag);
            }
            if q1955 >= 0 {
                q1955 = self.r_KE_clause(s, q1955);
            }
            if q1955 >= 0 {
                (q1955, _) = self.repeat(s, q1955, Self::r_free);
            }
            if q1955 >= 0 {
                q1955 = self.r_operand(s, q1955);
            }
            if q1955 >= 0 {
                q1955 = optional!(self, s, q1955, r_KEhE_elidable);
            }
            if q1955 >= 0 {
                (q1955, _) = self.repeat(s, q1955, Self::r_free);
            }
            if q1955 < 0 {
                self.ast_restore(sv1956);
            }
            let n1953 = q1955;
            if n1953 < 0 {
                self.ast_restore(sv1954);
            }
            q1947 = if n1953 >= 0 { n1953 } else { r1951 };
        }
        if q1947 < 0 {
            self.ast_restore(sv1948);
        }
        let res = q1947;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(151, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let mut q1982: i32 = pos;
        let sv1983 = self.ast_checkpoint();
        q1982 = self.r_operand_2(s, q1982);
        if q1982 >= 0 {
            let mut r1986: i32 = q1982;
            let sa1990 = self.ast_checkpoint();
            let mut k1987: i32 = 0;
            loop {
                let sv1989 = self.ast_checkpoint();
                let mut q1991: i32 = r1986;
                let sv1992 = self.ast_checkpoint();
                q1991 = self.r_joik_ek(s, q1991);
                if q1991 >= 0 {
                    q1991 = self.r_operand_2(s, q1991);
                }
                if q1991 < 0 {
                    self.ast_restore(sv1992);
                }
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
        if q1982 < 0 {
            self.ast_restore(sv1983);
        }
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
        let mut q1995: i32 = pos;
        let sv1996 = self.ast_checkpoint();
        q1995 = self.r_operand_3(s, q1995);
        if q1995 >= 0 {
            let mut r1999: i32 = q1995;
            let sv2002 = self.ast_checkpoint();
            let mut q2003: i32 = r1999;
            let sv2004 = self.ast_checkpoint();
            q2003 = self.r_joik_ek(s, q2003);
            if q2003 >= 0 {
                q2003 = optional!(self, s, q2003, r_stag);
            }
            if q2003 >= 0 {
                q2003 = self.r_BO_clause(s, q2003);
            }
            if q2003 >= 0 {
                (q2003, _) = self.repeat(s, q2003, Self::r_free);
            }
            if q2003 >= 0 {
                q2003 = self.r_operand_2(s, q2003);
            }
            if q2003 < 0 {
                self.ast_restore(sv2004);
            }
            let n2001 = q2003;
            if n2001 < 0 {
                self.ast_restore(sv2002);
            }
            q1995 = if n2001 >= 0 { n2001 } else { r1999 };
        }
        if q1995 < 0 {
            self.ast_restore(sv1996);
        }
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
        if a2019 < 0 {
            self.ast_restore(sv2020);
        }
        res = a2019;
        if res < 0 {
            let sv2022 = self.ast_checkpoint();
            let mut q2023: i32 = pos;
            let sv2024 = self.ast_checkpoint();
            q2023 = self.r_lerfu_string(s, q2023);
            if q2023 >= 0 {
                q2023 = self.not_ahead(s, q2023, Self::r_MOI_clause);
            }
            if q2023 >= 0 {
                q2023 = optional!(self, s, q2023, r_BOI_elidable);
            }
            if q2023 >= 0 {
                (q2023, _) = self.repeat(s, q2023, Self::r_free);
            }
            if q2023 < 0 {
                self.ast_restore(sv2024);
            }
            let a2021 = q2023;
            if a2021 < 0 {
                self.ast_restore(sv2022);
            }
            res = a2021;
        }
        if res < 0 {
            let sv2042 = self.ast_checkpoint();
            let mut q2043: i32 = pos;
            let sv2044 = self.ast_checkpoint();
            q2043 = self.r_NIhE_clause(s, q2043);
            if q2043 >= 0 {
                (q2043, _) = self.repeat(s, q2043, Self::r_free);
            }
            if q2043 >= 0 {
                q2043 = self.r_selbri(s, q2043);
            }
            if q2043 >= 0 {
                q2043 = optional!(self, s, q2043, r_TEhU_elidable);
            }
            if q2043 >= 0 {
                (q2043, _) = self.repeat(s, q2043, Self::r_free);
            }
            if q2043 < 0 {
                self.ast_restore(sv2044);
            }
            let a2041 = q2043;
            if a2041 < 0 {
                self.ast_restore(sv2042);
            }
            res = a2041;
        }
        if res < 0 {
            let sv2065 = self.ast_checkpoint();
            let mut q2066: i32 = pos;
            let sv2067 = self.ast_checkpoint();
            q2066 = self.r_MOhE_clause(s, q2066);
            if q2066 >= 0 {
                (q2066, _) = self.repeat(s, q2066, Self::r_free);
            }
            if q2066 >= 0 {
                q2066 = self.r_sumti(s, q2066);
            }
            if q2066 >= 0 {
                q2066 = optional!(self, s, q2066, r_TEhU_elidable);
            }
            if q2066 >= 0 {
                (q2066, _) = self.repeat(s, q2066, Self::r_free);
            }
            if q2066 < 0 {
                self.ast_restore(sv2067);
            }
            let a2064 = q2066;
            if a2064 < 0 {
                self.ast_restore(sv2065);
            }
            res = a2064;
        }
        if res < 0 {
            let sv2088 = self.ast_checkpoint();
            let mut q2089: i32 = pos;
            let sv2090 = self.ast_checkpoint();
            q2089 = self.r_JOhI_clause(s, q2089);
            if q2089 >= 0 {
                (q2089, _) = self.repeat(s, q2089, Self::r_free);
            }
            if q2089 >= 0 {
                let sa2103 = self.ast_checkpoint();
                let (r2099, k2100) = self.repeat(s, q2089, Self::r_mex_2);
                if k2100 < 1 {
                    self.ast_restore(sa2103);
                }
                q2089 = if k2100 >= 1 { r2099 } else { -1 };
            }
            if q2089 >= 0 {
                q2089 = optional!(self, s, q2089, r_TEhU_elidable);
            }
            if q2089 >= 0 {
                (q2089, _) = self.repeat(s, q2089, Self::r_free);
            }
            if q2089 < 0 {
                self.ast_restore(sv2090);
            }
            let a2087 = q2089;
            if a2087 < 0 {
                self.ast_restore(sv2088);
            }
            res = a2087;
        }
        if res < 0 {
            let sv2116 = self.ast_checkpoint();
            let mut q2117: i32 = pos;
            let sv2118 = self.ast_checkpoint();
            q2117 = self.r_gek(s, q2117);
            if q2117 >= 0 {
                q2117 = self.r_operand(s, q2117);
            }
            if q2117 >= 0 {
                q2117 = self.r_gik(s, q2117);
            }
            if q2117 >= 0 {
                q2117 = self.r_operand_3(s, q2117);
            }
            if q2117 < 0 {
                self.ast_restore(sv2118);
            }
            let a2115 = q2117;
            if a2115 < 0 {
                self.ast_restore(sv2116);
            }
            res = a2115;
        }
        if res < 0 {
            let sv2124 = self.ast_checkpoint();
            let mut q2125: i32 = pos;
            let sv2126 = self.ast_checkpoint();
            let mut t2127: i32 = -1;
            let sv2129 = self.ast_checkpoint();
            let mut q2130: i32 = q2125;
            let sv2131 = self.ast_checkpoint();
            q2130 = self.r_LAhE_clause(s, q2130);
            if q2130 >= 0 {
                (q2130, _) = self.repeat(s, q2130, Self::r_free);
            }
            if q2130 < 0 {
                self.ast_restore(sv2131);
            }
            let a2128 = q2130;
            if a2128 < 0 {
                self.ast_restore(sv2129);
            }
            t2127 = a2128;
            if t2127 < 0 {
                let sv2140 = self.ast_checkpoint();
                let mut q2141: i32 = q2125;
                let sv2142 = self.ast_checkpoint();
                q2141 = self.r_NAhE_clause(s, q2141);
                if q2141 >= 0 {
                    q2141 = self.r_BO_clause(s, q2141);
                }
                if q2141 >= 0 {
                    (q2141, _) = self.repeat(s, q2141, Self::r_free);
                }
                if q2141 < 0 {
                    self.ast_restore(sv2142);
                }
                let a2139 = q2141;
                if a2139 < 0 {
                    self.ast_restore(sv2140);
                }
                t2127 = a2139;
            }
            q2125 = t2127;
            if q2125 >= 0 {
                q2125 = self.r_operand(s, q2125);
            }
            if q2125 >= 0 {
                q2125 = optional!(self, s, q2125, r_LUhU_elidable);
            }
            if q2125 >= 0 {
                (q2125, _) = self.repeat(s, q2125, Self::r_free);
            }
            if q2125 < 0 {
                self.ast_restore(sv2126);
            }
            let a2123 = q2125;
            if a2123 < 0 {
                self.ast_restore(sv2124);
            }
            res = a2123;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(150, pos);
        }
        let mut q2163: i32 = pos;
        let sv2164 = self.ast_checkpoint();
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
                if a2172 < 0 {
                    self.ast_restore(sv2173);
                }
                n2169 = a2172;
                if n2169 < 0 {
                    let sv2175 = self.ast_checkpoint();
                    let a2174 = self.r_lerfu_word(s, r2167);
                    if a2174 < 0 {
                        self.ast_restore(sv2175);
                    }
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
        if q2163 < 0 {
            self.ast_restore(sv2164);
        }
        let res = q2163;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(150, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(143, pos);
        }
        let mut q2176: i32 = pos;
        let sv2177 = self.ast_checkpoint();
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
                if a2185 < 0 {
                    self.ast_restore(sv2186);
                }
                n2182 = a2185;
                if n2182 < 0 {
                    let sv2188 = self.ast_checkpoint();
                    let a2187 = self.r_lerfu_word(s, r2180);
                    if a2187 < 0 {
                        self.ast_restore(sv2188);
                    }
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
        if q2176 < 0 {
            self.ast_restore(sv2177);
        }
        let res = q2176;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(143, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(144, pos);
        }
        let mut res: i32 = -1;
        let sv2190 = self.ast_checkpoint();
        let a2189 = self.r_BY_clause(s, pos);
        if a2189 < 0 {
            self.ast_restore(sv2190);
        }
        res = a2189;
        if res < 0 {
            let sv2192 = self.ast_checkpoint();
            let mut q2193: i32 = pos;
            let sv2194 = self.ast_checkpoint();
            q2193 = self.r_LAU_clause(s, q2193);
            if q2193 >= 0 {
                q2193 = self.r_lerfu_word(s, q2193);
            }
            if q2193 < 0 {
                self.ast_restore(sv2194);
            }
            let a2191 = q2193;
            if a2191 < 0 {
                self.ast_restore(sv2192);
            }
            res = a2191;
        }
        if res < 0 {
            let sv2198 = self.ast_checkpoint();
            let mut q2199: i32 = pos;
            let sv2200 = self.ast_checkpoint();
            q2199 = self.r_TEI_clause(s, q2199);
            if q2199 >= 0 {
                q2199 = self.r_lerfu_string(s, q2199);
            }
            if q2199 >= 0 {
                q2199 = self.r_FOI_clause(s, q2199);
            }
            if q2199 < 0 {
                self.ast_restore(sv2200);
            }
            let a2197 = q2199;
            if a2197 < 0 {
                self.ast_restore(sv2198);
            }
            res = a2197;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(144, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(129, pos);
        }
        let mut q2204: i32 = pos;
        let sv2205 = self.ast_checkpoint();
        q2204 = optional!(self, s, q2204, r_NA_clause);
        if q2204 >= 0 {
            q2204 = optional!(self, s, q2204, r_SE_clause);
        }
        if q2204 >= 0 {
            q2204 = self.r_A_clause(s, q2204);
        }
        if q2204 >= 0 {
            q2204 = optional!(self, s, q2204, r_NAI_clause);
        }
        if q2204 < 0 {
            self.ast_restore(sv2205);
        }
        let res = q2204;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(129, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(135, pos);
        }
        let mut q2222: i32 = pos;
        let sv2223 = self.ast_checkpoint();
        q2222 = optional!(self, s, q2222, r_NA_clause);
        if q2222 >= 0 {
            q2222 = optional!(self, s, q2222, r_SE_clause);
        }
        if q2222 >= 0 {
            q2222 = self.r_GIhA_clause(s, q2222);
        }
        if q2222 >= 0 {
            q2222 = optional!(self, s, q2222, r_NAI_clause);
        }
        if q2222 < 0 {
            self.ast_restore(sv2223);
        }
        let res = q2222;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(135, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(141, pos);
        }
        let mut q2240: i32 = pos;
        let sv2241 = self.ast_checkpoint();
        q2240 = optional!(self, s, q2240, r_NA_clause);
        if q2240 >= 0 {
            q2240 = optional!(self, s, q2240, r_SE_clause);
        }
        if q2240 >= 0 {
            q2240 = self.r_JA_clause(s, q2240);
        }
        if q2240 >= 0 {
            q2240 = optional!(self, s, q2240, r_NAI_clause);
        }
        if q2240 < 0 {
            self.ast_restore(sv2241);
        }
        let res = q2240;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(141, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(142, pos);
        }
        let mut res: i32 = -1;
        let sv2259 = self.ast_checkpoint();
        let mut q2260: i32 = pos;
        let sv2261 = self.ast_checkpoint();
        q2260 = optional!(self, s, q2260, r_SE_clause);
        if q2260 >= 0 {
            q2260 = self.r_JOI_clause(s, q2260);
        }
        if q2260 >= 0 {
            q2260 = optional!(self, s, q2260, r_NAI_clause);
        }
        if q2260 < 0 {
            self.ast_restore(sv2261);
        }
        let a2258 = q2260;
        if a2258 < 0 {
            self.ast_restore(sv2259);
        }
        res = a2258;
        if res < 0 {
            let sv2274 = self.ast_checkpoint();
            let a2273 = self.r_interval(s, pos);
            if a2273 < 0 {
                self.ast_restore(sv2274);
            }
            res = a2273;
        }
        if res < 0 {
            let sv2276 = self.ast_checkpoint();
            let mut q2277: i32 = pos;
            let sv2278 = self.ast_checkpoint();
            q2277 = self.r_GAhO_clause(s, q2277);
            if q2277 >= 0 {
                q2277 = self.r_interval(s, q2277);
            }
            if q2277 >= 0 {
                q2277 = self.r_GAhO_clause(s, q2277);
            }
            if q2277 < 0 {
                self.ast_restore(sv2278);
            }
            let a2275 = q2277;
            if a2275 < 0 {
                self.ast_restore(sv2276);
            }
            res = a2275;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(142, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let mut q2282: i32 = pos;
        let sv2283 = self.ast_checkpoint();
        q2282 = optional!(self, s, q2282, r_SE_clause);
        if q2282 >= 0 {
            q2282 = self.r_BIhI_clause(s, q2282);
        }
        if q2282 >= 0 {
            q2282 = optional!(self, s, q2282, r_NAI_clause);
        }
        if q2282 < 0 {
            self.ast_restore(sv2283);
        }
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
        let sv2296 = self.ast_checkpoint();
        let mut q2297: i32 = pos;
        let sv2298 = self.ast_checkpoint();
        q2297 = self.r_joik(s, q2297);
        if q2297 >= 0 {
            (q2297, _) = self.repeat(s, q2297, Self::r_free);
        }
        if q2297 < 0 {
            self.ast_restore(sv2298);
        }
        let a2295 = q2297;
        if a2295 < 0 {
            self.ast_restore(sv2296);
        }
        res = a2295;
        if res < 0 {
            let sv2307 = self.ast_checkpoint();
            let mut q2308: i32 = pos;
            let sv2309 = self.ast_checkpoint();
            q2308 = self.r_ek(s, q2308);
            if q2308 >= 0 {
                (q2308, _) = self.repeat(s, q2308, Self::r_free);
            }
            if q2308 < 0 {
                self.ast_restore(sv2309);
            }
            let a2306 = q2308;
            if a2306 < 0 {
                self.ast_restore(sv2307);
            }
            res = a2306;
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
        let sv2318 = self.ast_checkpoint();
        let mut q2319: i32 = pos;
        let sv2320 = self.ast_checkpoint();
        q2319 = self.r_joik(s, q2319);
        if q2319 >= 0 {
            (q2319, _) = self.repeat(s, q2319, Self::r_free);
        }
        if q2319 < 0 {
            self.ast_restore(sv2320);
        }
        let a2317 = q2319;
        if a2317 < 0 {
            self.ast_restore(sv2318);
        }
        res = a2317;
        if res < 0 {
            let sv2329 = self.ast_checkpoint();
            let mut q2330: i32 = pos;
            let sv2331 = self.ast_checkpoint();
            q2330 = self.r_jek(s, q2330);
            if q2330 >= 0 {
                (q2330, _) = self.repeat(s, q2330, Self::r_free);
            }
            if q2330 < 0 {
                self.ast_restore(sv2331);
            }
            let a2328 = q2330;
            if a2328 < 0 {
                self.ast_restore(sv2329);
            }
            res = a2328;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(133, pos);
        }
        let mut res: i32 = -1;
        let sv2340 = self.ast_checkpoint();
        let mut q2341: i32 = pos;
        let sv2342 = self.ast_checkpoint();
        q2341 = optional!(self, s, q2341, r_SE_clause);
        if q2341 >= 0 {
            q2341 = self.r_GA_clause(s, q2341);
        }
        if q2341 >= 0 {
            q2341 = optional!(self, s, q2341, r_NAI_clause);
        }
        if q2341 >= 0 {
            (q2341, _) = self.repeat(s, q2341, Self::r_free);
        }
        if q2341 < 0 {
            self.ast_restore(sv2342);
        }
        let a2339 = q2341;
        if a2339 < 0 {
            self.ast_restore(sv2340);
        }
        res = a2339;
        if res < 0 {
            let sv2361 = self.ast_checkpoint();
            let mut q2362: i32 = pos;
            let sv2363 = self.ast_checkpoint();
            q2362 = self.r_joik(s, q2362);
            if q2362 >= 0 {
                q2362 = self.r_GI_clause(s, q2362);
            }
            if q2362 >= 0 {
                (q2362, _) = self.repeat(s, q2362, Self::r_free);
            }
            if q2362 < 0 {
                self.ast_restore(sv2363);
            }
            let a2360 = q2362;
            if a2360 < 0 {
                self.ast_restore(sv2361);
            }
            res = a2360;
        }
        if res < 0 {
            let sv2373 = self.ast_checkpoint();
            let mut q2374: i32 = pos;
            let sv2375 = self.ast_checkpoint();
            q2374 = self.r_stag(s, q2374);
            if q2374 >= 0 {
                q2374 = self.r_gik(s, q2374);
            }
            if q2374 < 0 {
                self.ast_restore(sv2375);
            }
            let a2372 = q2374;
            if a2372 < 0 {
                self.ast_restore(sv2373);
            }
            res = a2372;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(133, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(138, pos);
        }
        let mut q2378: i32 = pos;
        let sv2379 = self.ast_checkpoint();
        q2378 = optional!(self, s, q2378, r_SE_clause);
        if q2378 >= 0 {
            q2378 = self.r_GUhA_clause(s, q2378);
        }
        if q2378 >= 0 {
            q2378 = optional!(self, s, q2378, r_NAI_clause);
        }
        if q2378 >= 0 {
            (q2378, _) = self.repeat(s, q2378, Self::r_free);
        }
        if q2378 < 0 {
            self.ast_restore(sv2379);
        }
        let res = q2378;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(138, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(136, pos);
        }
        let mut q2397: i32 = pos;
        let sv2398 = self.ast_checkpoint();
        q2397 = self.r_GI_clause(s, q2397);
        if q2397 >= 0 {
            q2397 = optional!(self, s, q2397, r_NAI_clause);
        }
        if q2397 >= 0 {
            (q2397, _) = self.repeat(s, q2397, Self::r_free);
        }
        if q2397 < 0 {
            self.ast_restore(sv2398);
        }
        let res = q2397;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(136, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(172, pos);
        }
        let mut q2411: i32 = pos;
        let sv2412 = self.ast_checkpoint();
        q2411 = self.r_tense_modal(s, q2411);
        if q2411 >= 0 {
            let mut r2415: i32 = q2411;
            let sa2419 = self.ast_checkpoint();
            let mut k2416: i32 = 0;
            loop {
                let sv2418 = self.ast_checkpoint();
                let mut q2420: i32 = r2415;
                let sv2421 = self.ast_checkpoint();
                q2420 = self.r_joik_jek(s, q2420);
                if q2420 >= 0 {
                    q2420 = self.r_tense_modal(s, q2420);
                }
                if q2420 < 0 {
                    self.ast_restore(sv2421);
                }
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
        if q2411 < 0 {
            self.ast_restore(sv2412);
        }
        let res = q2411;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(172, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(165, pos);
        }
        let mut res: i32 = -1;
        let sv2425 = self.ast_checkpoint();
        let mut q2426: i32 = pos;
        let sv2427 = self.ast_checkpoint();
        q2426 = self.r_simple_tense_modal(s, q2426);
        if q2426 >= 0 {
            let mut r2430: i32 = q2426;
            let sa2434 = self.ast_checkpoint();
            let mut k2431: i32 = 0;
            loop {
                let sv2433 = self.ast_checkpoint();
                let mut q2435: i32 = r2430;
                let sv2436 = self.ast_checkpoint();
                let mut t2437: i32 = -1;
                let sv2439 = self.ast_checkpoint();
                let a2438 = self.r_jek(s, q2435);
                if a2438 < 0 {
                    self.ast_restore(sv2439);
                }
                t2437 = a2438;
                if t2437 < 0 {
                    let sv2441 = self.ast_checkpoint();
                    let a2440 = self.r_joik(s, q2435);
                    if a2440 < 0 {
                        self.ast_restore(sv2441);
                    }
                    t2437 = a2440;
                }
                q2435 = t2437;
                if q2435 >= 0 {
                    q2435 = self.r_simple_tense_modal(s, q2435);
                }
                if q2435 < 0 {
                    self.ast_restore(sv2436);
                }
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
        if q2426 < 0 {
            self.ast_restore(sv2427);
        }
        let a2424 = q2426;
        if a2424 < 0 {
            self.ast_restore(sv2425);
        }
        res = a2424;
        if res < 0 {
            let sv2444 = self.ast_checkpoint();
            let mut q2445: i32 = pos;
            let sv2446 = self.ast_checkpoint();
            q2445 = self.r_tense_modal(s, q2445);
            if q2445 >= 0 {
                let mut r2449: i32 = q2445;
                let sa2453 = self.ast_checkpoint();
                let mut k2450: i32 = 0;
                loop {
                    let sv2452 = self.ast_checkpoint();
                    let mut q2454: i32 = r2449;
                    let sv2455 = self.ast_checkpoint();
                    q2454 = self.r_joik_jek(s, q2454);
                    if q2454 >= 0 {
                        q2454 = self.r_tense_modal(s, q2454);
                    }
                    if q2454 < 0 {
                        self.ast_restore(sv2455);
                    }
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
            if q2445 < 0 {
                self.ast_restore(sv2446);
            }
            let a2443 = q2445;
            if a2443 < 0 {
                self.ast_restore(sv2444);
            }
            res = a2443;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(165, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(176, pos);
        }
        let mut res: i32 = -1;
        let sv2459 = self.ast_checkpoint();
        let mut q2460: i32 = pos;
        let sv2461 = self.ast_checkpoint();
        q2460 = self.r_simple_tense_modal(s, q2460);
        if q2460 >= 0 {
            (q2460, _) = self.repeat(s, q2460, Self::r_free);
        }
        if q2460 < 0 {
            self.ast_restore(sv2461);
        }
        let a2458 = q2460;
        if a2458 < 0 {
            self.ast_restore(sv2459);
        }
        res = a2458;
        if res < 0 {
            let sv2470 = self.ast_checkpoint();
            let mut q2471: i32 = pos;
            let sv2472 = self.ast_checkpoint();
            q2471 = self.r_FIhO_clause(s, q2471);
            if q2471 >= 0 {
                (q2471, _) = self.repeat(s, q2471, Self::r_free);
            }
            if q2471 >= 0 {
                q2471 = self.r_selbri(s, q2471);
            }
            if q2471 >= 0 {
                q2471 = optional!(self, s, q2471, r_FEhU_elidable);
            }
            if q2471 >= 0 {
                (q2471, _) = self.repeat(s, q2471, Self::r_free);
            }
            if q2471 < 0 {
                self.ast_restore(sv2472);
            }
            let a2469 = q2471;
            if a2469 < 0 {
                self.ast_restore(sv2470);
            }
            res = a2469;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(176, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let sv2493 = self.ast_checkpoint();
        let mut q2494: i32 = pos;
        let sv2495 = self.ast_checkpoint();
        q2494 = optional!(self, s, q2494, r_NAhE_clause);
        if q2494 >= 0 {
            q2494 = optional!(self, s, q2494, r_SE_clause);
        }
        if q2494 >= 0 {
            q2494 = self.r_BAI_clause(s, q2494);
        }
        if q2494 >= 0 {
            q2494 = optional!(self, s, q2494, r_NAI_clause);
        }
        if q2494 >= 0 {
            q2494 = optional!(self, s, q2494, r_KI_clause);
        }
        if q2494 < 0 {
            self.ast_restore(sv2495);
        }
        let a2492 = q2494;
        if a2492 < 0 {
            self.ast_restore(sv2493);
        }
        res = a2492;
        if res < 0 {
            let sv2518 = self.ast_checkpoint();
            let mut q2519: i32 = pos;
            let sv2520 = self.ast_checkpoint();
            q2519 = optional!(self, s, q2519, r_NAhE_clause);
            if q2519 >= 0 {
                let mut t2526: i32 = -1;
                let sv2528 = self.ast_checkpoint();
                let mut q2529: i32 = q2519;
                let sv2530 = self.ast_checkpoint();
                q2529 = self.r_time(s, q2529);
                if q2529 >= 0 {
                    q2529 = optional!(self, s, q2529, r_space);
                }
                if q2529 < 0 {
                    self.ast_restore(sv2530);
                }
                let a2527 = q2529;
                if a2527 < 0 {
                    self.ast_restore(sv2528);
                }
                t2526 = a2527;
                if t2526 < 0 {
                    let sv2538 = self.ast_checkpoint();
                    let mut q2539: i32 = q2519;
                    let sv2540 = self.ast_checkpoint();
                    q2539 = self.r_space(s, q2539);
                    if q2539 >= 0 {
                        q2539 = optional!(self, s, q2539, r_time);
                    }
                    if q2539 < 0 {
                        self.ast_restore(sv2540);
                    }
                    let a2537 = q2539;
                    if a2537 < 0 {
                        self.ast_restore(sv2538);
                    }
                    t2526 = a2537;
                }
                q2519 = t2526;
            }
            if q2519 >= 0 {
                q2519 = optional!(self, s, q2519, r_CAhA_clause);
            }
            if q2519 < 0 {
                self.ast_restore(sv2520);
            }
            let a2517 = q2519;
            if a2517 < 0 {
                self.ast_restore(sv2518);
            }
            res = a2517;
        }
        if res < 0 {
            let sv2553 = self.ast_checkpoint();
            let mut q2554: i32 = pos;
            let sv2555 = self.ast_checkpoint();
            q2554 = optional!(self, s, q2554, r_NAhE_clause);
            if q2554 >= 0 {
                let mut r2562: i32 = q2554;
                let sv2565 = self.ast_checkpoint();
                let mut n2564: i32 = -1;
                let sv2567 = self.ast_checkpoint();
                let mut q2568: i32 = r2562;
                let sv2569 = self.ast_checkpoint();
                q2568 = self.r_time(s, q2568);
                if q2568 >= 0 {
                    q2568 = optional!(self, s, q2568, r_space);
                }
                if q2568 < 0 {
                    self.ast_restore(sv2569);
                }
                let a2566 = q2568;
                if a2566 < 0 {
                    self.ast_restore(sv2567);
                }
                n2564 = a2566;
                if n2564 < 0 {
                    let sv2577 = self.ast_checkpoint();
                    let mut q2578: i32 = r2562;
                    let sv2579 = self.ast_checkpoint();
                    q2578 = self.r_space(s, q2578);
                    if q2578 >= 0 {
                        q2578 = optional!(self, s, q2578, r_time);
                    }
                    if q2578 < 0 {
                        self.ast_restore(sv2579);
                    }
                    let a2576 = q2578;
                    if a2576 < 0 {
                        self.ast_restore(sv2577);
                    }
                    n2564 = a2576;
                }
                if n2564 < 0 {
                    self.ast_restore(sv2565);
                }
                q2554 = if n2564 >= 0 { n2564 } else { r2562 };
            }
            if q2554 >= 0 {
                q2554 = self.r_CAhA_clause(s, q2554);
            }
            if q2554 < 0 {
                self.ast_restore(sv2555);
            }
            let a2552 = q2554;
            if a2552 < 0 {
                self.ast_restore(sv2553);
            }
            res = a2552;
        }
        if res < 0 {
            let sv2588 = self.ast_checkpoint();
            let a2587 = self.r_KI_clause(s, pos);
            if a2587 < 0 {
                self.ast_restore(sv2588);
            }
            res = a2587;
        }
        if res < 0 {
            let sv2590 = self.ast_checkpoint();
            let a2589 = self.r_CUhE_clause(s, pos);
            if a2589 < 0 {
                self.ast_restore(sv2590);
            }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(181, pos);
        }
        let mut res: i32 = -1;
        let sv2592 = self.ast_checkpoint();
        let mut q2593: i32 = pos;
        let sv2594 = self.ast_checkpoint();
        q2593 = self.r_ZI_clause(s, q2593);
        if q2593 >= 0 {
            (q2593, _) = self.repeat(s, q2593, Self::r_time_offset);
        }
        if q2593 >= 0 {
            let mut r2603: i32 = q2593;
            let sv2606 = self.ast_checkpoint();
            let mut q2607: i32 = r2603;
            let sv2608 = self.ast_checkpoint();
            q2607 = self.r_ZEhA_clause(s, q2607);
            if q2607 >= 0 {
                let mut r2611: i32 = q2607;
                let sv2614 = self.ast_checkpoint();
                let mut q2615: i32 = r2611;
                let sv2616 = self.ast_checkpoint();
                q2615 = self.r_PU_clause(s, q2615);
                if q2615 >= 0 {
                    q2615 = optional!(self, s, q2615, r_NAI_clause);
                }
                if q2615 < 0 {
                    self.ast_restore(sv2616);
                }
                let n2613 = q2615;
                if n2613 < 0 {
                    self.ast_restore(sv2614);
                }
                q2607 = if n2613 >= 0 { n2613 } else { r2611 };
            }
            if q2607 < 0 {
                self.ast_restore(sv2608);
            }
            let n2605 = q2607;
            if n2605 < 0 {
                self.ast_restore(sv2606);
            }
            q2593 = if n2605 >= 0 { n2605 } else { r2603 };
        }
        if q2593 >= 0 {
            (q2593, _) = self.repeat(s, q2593, Self::r_interval_property);
        }
        if q2593 < 0 {
            self.ast_restore(sv2594);
        }
        let a2591 = q2593;
        if a2591 < 0 {
            self.ast_restore(sv2592);
        }
        res = a2591;
        if res < 0 {
            let sv2630 = self.ast_checkpoint();
            let mut q2631: i32 = pos;
            let sv2632 = self.ast_checkpoint();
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
                let sv2648 = self.ast_checkpoint();
                let mut q2649: i32 = r2645;
                let sv2650 = self.ast_checkpoint();
                q2649 = self.r_ZEhA_clause(s, q2649);
                if q2649 >= 0 {
                    let mut r2653: i32 = q2649;
                    let sv2656 = self.ast_checkpoint();
                    let mut q2657: i32 = r2653;
                    let sv2658 = self.ast_checkpoint();
                    q2657 = self.r_PU_clause(s, q2657);
                    if q2657 >= 0 {
                        q2657 = optional!(self, s, q2657, r_NAI_clause);
                    }
                    if q2657 < 0 {
                        self.ast_restore(sv2658);
                    }
                    let n2655 = q2657;
                    if n2655 < 0 {
                        self.ast_restore(sv2656);
                    }
                    q2649 = if n2655 >= 0 { n2655 } else { r2653 };
                }
                if q2649 < 0 {
                    self.ast_restore(sv2650);
                }
                let n2647 = q2649;
                if n2647 < 0 {
                    self.ast_restore(sv2648);
                }
                q2631 = if n2647 >= 0 { n2647 } else { r2645 };
            }
            if q2631 >= 0 {
                (q2631, _) = self.repeat(s, q2631, Self::r_interval_property);
            }
            if q2631 < 0 {
                self.ast_restore(sv2632);
            }
            let a2629 = q2631;
            if a2629 < 0 {
                self.ast_restore(sv2630);
            }
            res = a2629;
        }
        if res < 0 {
            let sv2672 = self.ast_checkpoint();
            let mut q2673: i32 = pos;
            let sv2674 = self.ast_checkpoint();
            q2673 = optional!(self, s, q2673, r_ZI_clause);
            if q2673 >= 0 {
                (q2673, _) = self.repeat(s, q2673, Self::r_time_offset);
            }
            if q2673 >= 0 {
                q2673 = self.r_ZEhA_clause(s, q2673);
            }
            if q2673 >= 0 {
                let mut r2688: i32 = q2673;
                let sv2691 = self.ast_checkpoint();
                let mut q2692: i32 = r2688;
                let sv2693 = self.ast_checkpoint();
                q2692 = self.r_PU_clause(s, q2692);
                if q2692 >= 0 {
                    q2692 = optional!(self, s, q2692, r_NAI_clause);
                }
                if q2692 < 0 {
                    self.ast_restore(sv2693);
                }
                let n2690 = q2692;
                if n2690 < 0 {
                    self.ast_restore(sv2691);
                }
                q2673 = if n2690 >= 0 { n2690 } else { r2688 };
            }
            if q2673 >= 0 {
                (q2673, _) = self.repeat(s, q2673, Self::r_interval_property);
            }
            if q2673 < 0 {
                self.ast_restore(sv2674);
            }
            let a2671 = q2673;
            if a2671 < 0 {
                self.ast_restore(sv2672);
            }
            res = a2671;
        }
        if res < 0 {
            let sv2707 = self.ast_checkpoint();
            let mut q2708: i32 = pos;
            let sv2709 = self.ast_checkpoint();
            q2708 = optional!(self, s, q2708, r_ZI_clause);
            if q2708 >= 0 {
                (q2708, _) = self.repeat(s, q2708, Self::r_time_offset);
            }
            if q2708 >= 0 {
                let mut r2722: i32 = q2708;
                let sv2725 = self.ast_checkpoint();
                let mut q2726: i32 = r2722;
                let sv2727 = self.ast_checkpoint();
                q2726 = self.r_ZEhA_clause(s, q2726);
                if q2726 >= 0 {
                    let mut r2730: i32 = q2726;
                    let sv2733 = self.ast_checkpoint();
                    let mut q2734: i32 = r2730;
                    let sv2735 = self.ast_checkpoint();
                    q2734 = self.r_PU_clause(s, q2734);
                    if q2734 >= 0 {
                        q2734 = optional!(self, s, q2734, r_NAI_clause);
                    }
                    if q2734 < 0 {
                        self.ast_restore(sv2735);
                    }
                    let n2732 = q2734;
                    if n2732 < 0 {
                        self.ast_restore(sv2733);
                    }
                    q2726 = if n2732 >= 0 { n2732 } else { r2730 };
                }
                if q2726 < 0 {
                    self.ast_restore(sv2727);
                }
                let n2724 = q2726;
                if n2724 < 0 {
                    self.ast_restore(sv2725);
                }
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
            if q2708 < 0 {
                self.ast_restore(sv2709);
            }
            let a2706 = q2708;
            if a2706 < 0 {
                self.ast_restore(sv2707);
            }
            res = a2706;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(181, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let mut q2748: i32 = pos;
        let sv2749 = self.ast_checkpoint();
        q2748 = self.r_PU_clause(s, q2748);
        if q2748 >= 0 {
            q2748 = optional!(self, s, q2748, r_NAI_clause);
        }
        if q2748 >= 0 {
            q2748 = optional!(self, s, q2748, r_ZI_clause);
        }
        if q2748 < 0 {
            self.ast_restore(sv2749);
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(164, pos);
        }
        let mut res: i32 = -1;
        let sv2762 = self.ast_checkpoint();
        let mut q2763: i32 = pos;
        let sv2764 = self.ast_checkpoint();
        q2763 = self.r_VA_clause(s, q2763);
        if q2763 >= 0 {
            (q2763, _) = self.repeat(s, q2763, Self::r_space_offset);
        }
        if q2763 >= 0 {
            q2763 = optional!(self, s, q2763, r_space_interval);
        }
        if q2763 >= 0 {
            let mut r2778: i32 = q2763;
            let sv2781 = self.ast_checkpoint();
            let mut q2782: i32 = r2778;
            let sv2783 = self.ast_checkpoint();
            q2782 = self.r_MOhI_clause(s, q2782);
            if q2782 >= 0 {
                q2782 = self.r_space_offset(s, q2782);
            }
            if q2782 < 0 {
                self.ast_restore(sv2783);
            }
            let n2780 = q2782;
            if n2780 < 0 {
                self.ast_restore(sv2781);
            }
            q2763 = if n2780 >= 0 { n2780 } else { r2778 };
        }
        if q2763 < 0 {
            self.ast_restore(sv2764);
        }
        let a2761 = q2763;
        if a2761 < 0 {
            self.ast_restore(sv2762);
        }
        res = a2761;
        if res < 0 {
            let sv2787 = self.ast_checkpoint();
            let mut q2788: i32 = pos;
            let sv2789 = self.ast_checkpoint();
            q2788 = optional!(self, s, q2788, r_VA_clause);
            if q2788 >= 0 {
                let sa2800 = self.ast_checkpoint();
                let (r2796, k2797) = self.repeat(s, q2788, Self::r_space_offset);
                if k2797 < 1 {
                    self.ast_restore(sa2800);
                }
                q2788 = if k2797 >= 1 { r2796 } else { -1 };
            }
            if q2788 >= 0 {
                q2788 = optional!(self, s, q2788, r_space_interval);
            }
            if q2788 >= 0 {
                let mut r2807: i32 = q2788;
                let sv2810 = self.ast_checkpoint();
                let mut q2811: i32 = r2807;
                let sv2812 = self.ast_checkpoint();
                q2811 = self.r_MOhI_clause(s, q2811);
                if q2811 >= 0 {
                    q2811 = self.r_space_offset(s, q2811);
                }
                if q2811 < 0 {
                    self.ast_restore(sv2812);
                }
                let n2809 = q2811;
                if n2809 < 0 {
                    self.ast_restore(sv2810);
                }
                q2788 = if n2809 >= 0 { n2809 } else { r2807 };
            }
            if q2788 < 0 {
                self.ast_restore(sv2789);
            }
            let a2786 = q2788;
            if a2786 < 0 {
                self.ast_restore(sv2787);
            }
            res = a2786;
        }
        if res < 0 {
            let sv2816 = self.ast_checkpoint();
            let mut q2817: i32 = pos;
            let sv2818 = self.ast_checkpoint();
            q2817 = optional!(self, s, q2817, r_VA_clause);
            if q2817 >= 0 {
                (q2817, _) = self.repeat(s, q2817, Self::r_space_offset);
            }
            if q2817 >= 0 {
                q2817 = self.r_space_interval(s, q2817);
            }
            if q2817 >= 0 {
                let mut r2832: i32 = q2817;
                let sv2835 = self.ast_checkpoint();
                let mut q2836: i32 = r2832;
                let sv2837 = self.ast_checkpoint();
                q2836 = self.r_MOhI_clause(s, q2836);
                if q2836 >= 0 {
                    q2836 = self.r_space_offset(s, q2836);
                }
                if q2836 < 0 {
                    self.ast_restore(sv2837);
                }
                let n2834 = q2836;
                if n2834 < 0 {
                    self.ast_restore(sv2835);
                }
                q2817 = if n2834 >= 0 { n2834 } else { r2832 };
            }
            if q2817 < 0 {
                self.ast_restore(sv2818);
            }
            let a2815 = q2817;
            if a2815 < 0 {
                self.ast_restore(sv2816);
            }
            res = a2815;
        }
        if res < 0 {
            let sv2841 = self.ast_checkpoint();
            let mut q2842: i32 = pos;
            let sv2843 = self.ast_checkpoint();
            q2842 = optional!(self, s, q2842, r_VA_clause);
            if q2842 >= 0 {
                (q2842, _) = self.repeat(s, q2842, Self::r_space_offset);
            }
            if q2842 >= 0 {
                q2842 = optional!(self, s, q2842, r_space_interval);
            }
            if q2842 >= 0 {
                q2842 = self.r_MOhI_clause(s, q2842);
            }
            if q2842 >= 0 {
                q2842 = self.r_space_offset(s, q2842);
            }
            if q2842 < 0 {
                self.ast_restore(sv2843);
            }
            let a2840 = q2842;
            if a2840 < 0 {
                self.ast_restore(sv2841);
            }
            res = a2840;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(164, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let mut q2862: i32 = pos;
        let sv2863 = self.ast_checkpoint();
        q2862 = self.r_FAhA_clause(s, q2862);
        if q2862 >= 0 {
            q2862 = optional!(self, s, q2862, r_NAI_clause);
        }
        if q2862 >= 0 {
            q2862 = optional!(self, s, q2862, r_VA_clause);
        }
        if q2862 < 0 {
            self.ast_restore(sv2863);
        }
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
        let sv2876 = self.ast_checkpoint();
        let mut q2877: i32 = pos;
        let sv2878 = self.ast_checkpoint();
        let mut t2879: i32 = -1;
        let sv2881 = self.ast_checkpoint();
        let mut q2882: i32 = q2877;
        let sv2883 = self.ast_checkpoint();
        q2882 = self.r_VEhA_clause(s, q2882);
        if q2882 >= 0 {
            q2882 = optional!(self, s, q2882, r_VIhA_clause);
        }
        if q2882 < 0 {
            self.ast_restore(sv2883);
        }
        let a2880 = q2882;
        if a2880 < 0 {
            self.ast_restore(sv2881);
        }
        t2879 = a2880;
        if t2879 < 0 {
            let sv2891 = self.ast_checkpoint();
            let a2890 = self.r_VIhA_clause(s, q2877);
            if a2890 < 0 {
                self.ast_restore(sv2891);
            }
            t2879 = a2890;
        }
        q2877 = t2879;
        if q2877 >= 0 {
            let mut r2893: i32 = q2877;
            let sv2896 = self.ast_checkpoint();
            let mut q2897: i32 = r2893;
            let sv2898 = self.ast_checkpoint();
            q2897 = self.r_FAhA_clause(s, q2897);
            if q2897 >= 0 {
                q2897 = optional!(self, s, q2897, r_NAI_clause);
            }
            if q2897 < 0 {
                self.ast_restore(sv2898);
            }
            let n2895 = q2897;
            if n2895 < 0 {
                self.ast_restore(sv2896);
            }
            q2877 = if n2895 >= 0 { n2895 } else { r2893 };
        }
        if q2877 >= 0 {
            q2877 = optional!(self, s, q2877, r_space_int_props);
        }
        if q2877 < 0 {
            self.ast_restore(sv2878);
        }
        let a2875 = q2877;
        if a2875 < 0 {
            self.ast_restore(sv2876);
        }
        res = a2875;
        if res < 0 {
            let sv2911 = self.ast_checkpoint();
            let a2910 = self.r_space_int_props(s, pos);
            if a2910 < 0 {
                self.ast_restore(sv2911);
            }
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
            let mut q2917: i32 = r2912;
            let sv2918 = self.ast_checkpoint();
            q2917 = self.r_FEhE_clause(s, q2917);
            if q2917 >= 0 {
                q2917 = self.r_interval_property(s, q2917);
            }
            if q2917 < 0 {
                self.ast_restore(sv2918);
            }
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
        let sv2922 = self.ast_checkpoint();
        let mut q2923: i32 = pos;
        let sv2924 = self.ast_checkpoint();
        q2923 = self.r_number(s, q2923);
        if q2923 >= 0 {
            q2923 = self.r_ROI_clause(s, q2923);
        }
        if q2923 >= 0 {
            q2923 = optional!(self, s, q2923, r_NAI_clause);
        }
        if q2923 < 0 {
            self.ast_restore(sv2924);
        }
        let a2921 = q2923;
        if a2921 < 0 {
            self.ast_restore(sv2922);
        }
        res = a2921;
        if res < 0 {
            let sv2933 = self.ast_checkpoint();
            let mut q2934: i32 = pos;
            let sv2935 = self.ast_checkpoint();
            q2934 = self.r_TAhE_clause(s, q2934);
            if q2934 >= 0 {
                q2934 = optional!(self, s, q2934, r_NAI_clause);
            }
            if q2934 < 0 {
                self.ast_restore(sv2935);
            }
            let a2932 = q2934;
            if a2932 < 0 {
                self.ast_restore(sv2933);
            }
            res = a2932;
        }
        if res < 0 {
            let sv2943 = self.ast_checkpoint();
            let mut q2944: i32 = pos;
            let sv2945 = self.ast_checkpoint();
            q2944 = self.r_ZAhO_clause(s, q2944);
            if q2944 >= 0 {
                q2944 = optional!(self, s, q2944, r_NAI_clause);
            }
            if q2944 < 0 {
                self.ast_restore(sv2945);
            }
            let a2942 = q2944;
            if a2942 < 0 {
                self.ast_restore(sv2943);
            }
            res = a2942;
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(131, pos);
        }
        let mut res: i32 = -1;
        let sv2953 = self.ast_checkpoint();
        let mut q2954: i32 = pos;
        let sv2955 = self.ast_checkpoint();
        q2954 = self.r_SEI_clause(s, q2954);
        if q2954 >= 0 {
            (q2954, _) = self.repeat(s, q2954, Self::r_free);
        }
        if q2954 >= 0 {
            let mut r2964: i32 = q2954;
            let sv2967 = self.ast_checkpoint();
            let mut q2968: i32 = r2964;
            let sv2969 = self.ast_checkpoint();
            q2968 = self.r_terms(s, q2968);
            if q2968 >= 0 {
                q2968 = optional!(self, s, q2968, r_CU_elidable);
            }
            if q2968 >= 0 {
                (q2968, _) = self.repeat(s, q2968, Self::r_free);
            }
            if q2968 < 0 {
                self.ast_restore(sv2969);
            }
            let n2966 = q2968;
            if n2966 < 0 {
                self.ast_restore(sv2967);
            }
            q2954 = if n2966 >= 0 { n2966 } else { r2964 };
        }
        if q2954 >= 0 {
            q2954 = self.r_selbri(s, q2954);
        }
        if q2954 >= 0 {
            q2954 = optional!(self, s, q2954, r_SEhU_elidable);
        }
        if q2954 < 0 {
            self.ast_restore(sv2955);
        }
        let a2952 = q2954;
        if a2952 < 0 {
            self.ast_restore(sv2953);
        }
        res = a2952;
        if res < 0 {
            let sv2989 = self.ast_checkpoint();
            let mut q2990: i32 = pos;
            let sv2991 = self.ast_checkpoint();
            q2990 = self.r_SOI_clause(s, q2990);
            if q2990 >= 0 {
                (q2990, _) = self.repeat(s, q2990, Self::r_free);
            }
            if q2990 >= 0 {
                q2990 = self.r_sumti(s, q2990);
            }
            if q2990 >= 0 {
                q2990 = optional!(self, s, q2990, r_sumti);
            }
            if q2990 >= 0 {
                q2990 = optional!(self, s, q2990, r_SEhU_elidable);
            }
            if q2990 < 0 {
                self.ast_restore(sv2991);
            }
            let a2988 = q2990;
            if a2988 < 0 {
                self.ast_restore(sv2989);
            }
            res = a2988;
        }
        if res < 0 {
            let sv3011 = self.ast_checkpoint();
            let mut q3012: i32 = pos;
            let sv3013 = self.ast_checkpoint();
            q3012 = self.r_vocative(s, q3012);
            if q3012 >= 0 {
                q3012 = optional!(self, s, q3012, r_relative_clauses);
            }
            if q3012 >= 0 {
                q3012 = self.r_selbri(s, q3012);
            }
            if q3012 >= 0 {
                q3012 = optional!(self, s, q3012, r_relative_clauses);
            }
            if q3012 >= 0 {
                q3012 = optional!(self, s, q3012, r_DOhU_elidable);
            }
            if q3012 < 0 {
                self.ast_restore(sv3013);
            }
            let a3010 = q3012;
            if a3010 < 0 {
                self.ast_restore(sv3011);
            }
            res = a3010;
        }
        if res < 0 {
            let sv3032 = self.ast_checkpoint();
            let mut q3033: i32 = pos;
            let sv3034 = self.ast_checkpoint();
            q3033 = self.r_vocative(s, q3033);
            if q3033 >= 0 {
                q3033 = optional!(self, s, q3033, r_relative_clauses);
            }
            if q3033 >= 0 {
                let sa3046 = self.ast_checkpoint();
                let (r3042, k3043) = self.repeat(s, q3033, Self::r_CMENE_clause);
                if k3043 < 1 {
                    self.ast_restore(sa3046);
                }
                q3033 = if k3043 >= 1 { r3042 } else { -1 };
            }
            if q3033 >= 0 {
                (q3033, _) = self.repeat(s, q3033, Self::r_free);
            }
            if q3033 >= 0 {
                q3033 = optional!(self, s, q3033, r_relative_clauses);
            }
            if q3033 >= 0 {
                q3033 = optional!(self, s, q3033, r_DOhU_elidable);
            }
            if q3033 < 0 {
                self.ast_restore(sv3034);
            }
            let a3031 = q3033;
            if a3031 < 0 {
                self.ast_restore(sv3032);
            }
            res = a3031;
        }
        if res < 0 {
            let sv3064 = self.ast_checkpoint();
            let mut q3065: i32 = pos;
            let sv3066 = self.ast_checkpoint();
            q3065 = self.r_vocative(s, q3065);
            if q3065 >= 0 {
                q3065 = optional!(self, s, q3065, r_sumti);
            }
            if q3065 >= 0 {
                q3065 = optional!(self, s, q3065, r_DOhU_elidable);
            }
            if q3065 < 0 {
                self.ast_restore(sv3066);
            }
            let a3063 = q3065;
            if a3063 < 0 {
                self.ast_restore(sv3064);
            }
            res = a3063;
        }
        if res < 0 {
            let sv3079 = self.ast_checkpoint();
            let mut q3080: i32 = pos;
            let sv3081 = self.ast_checkpoint();
            let mut t3082: i32 = -1;
            let sv3084 = self.ast_checkpoint();
            let a3083 = self.r_number(s, q3080);
            if a3083 < 0 {
                self.ast_restore(sv3084);
            }
            t3082 = a3083;
            if t3082 < 0 {
                let sv3086 = self.ast_checkpoint();
                let a3085 = self.r_lerfu_string(s, q3080);
                if a3085 < 0 {
                    self.ast_restore(sv3086);
                }
                t3082 = a3085;
            }
            q3080 = t3082;
            if q3080 >= 0 {
                q3080 = self.r_MAI_clause(s, q3080);
            }
            if q3080 < 0 {
                self.ast_restore(sv3081);
            }
            let a3078 = q3080;
            if a3078 < 0 {
                self.ast_restore(sv3079);
            }
            res = a3078;
        }
        if res < 0 {
            let sv3089 = self.ast_checkpoint();
            let mut q3090: i32 = pos;
            let sv3091 = self.ast_checkpoint();
            q3090 = self.r_TO_clause(s, q3090);
            if q3090 >= 0 {
                q3090 = self.r_text(s, q3090);
            }
            if q3090 >= 0 {
                q3090 = optional!(self, s, q3090, r_TOI_elidable);
            }
            if q3090 < 0 {
                self.ast_restore(sv3091);
            }
            let a3088 = q3090;
            if a3088 < 0 {
                self.ast_restore(sv3089);
            }
            res = a3088;
        }
        if res < 0 {
            let sv3100 = self.ast_checkpoint();
            let mut q3101: i32 = pos;
            let sv3102 = self.ast_checkpoint();
            q3101 = self.r_XI_clause(s, q3101);
            if q3101 >= 0 {
                (q3101, _) = self.repeat(s, q3101, Self::r_free);
            }
            if q3101 >= 0 {
                let mut t3110: i32 = -1;
                let sv3112 = self.ast_checkpoint();
                let a3111 = self.r_number(s, q3101);
                if a3111 < 0 {
                    self.ast_restore(sv3112);
                }
                t3110 = a3111;
                if t3110 < 0 {
                    let sv3114 = self.ast_checkpoint();
                    let a3113 = self.r_lerfu_string(s, q3101);
                    if a3113 < 0 {
                        self.ast_restore(sv3114);
                    }
                    t3110 = a3113;
                }
                q3101 = t3110;
            }
            if q3101 >= 0 {
                q3101 = optional!(self, s, q3101, r_BOI_elidable);
            }
            if q3101 < 0 {
                self.ast_restore(sv3102);
            }
            let a3099 = q3101;
            if a3099 < 0 {
                self.ast_restore(sv3100);
            }
            res = a3099;
        }
        if res < 0 {
            let sv3121 = self.ast_checkpoint();
            let mut q3122: i32 = pos;
            let sv3123 = self.ast_checkpoint();
            q3122 = self.r_XI_clause(s, q3122);
            if q3122 >= 0 {
                (q3122, _) = self.repeat(s, q3122, Self::r_free);
            }
            if q3122 >= 0 {
                q3122 = self.r_VEI_clause(s, q3122);
            }
            if q3122 >= 0 {
                (q3122, _) = self.repeat(s, q3122, Self::r_free);
            }
            if q3122 >= 0 {
                q3122 = self.r_mex(s, q3122);
            }
            if q3122 >= 0 {
                q3122 = optional!(self, s, q3122, r_VEhO_elidable);
            }
            if q3122 < 0 {
                self.ast_restore(sv3123);
            }
            let a3120 = q3122;
            if a3120 < 0 {
                self.ast_restore(sv3121);
            }
            res = a3120;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(131, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(182, pos);
        }
        let mut res: i32 = -1;
        let sv3145 = self.ast_checkpoint();
        let mut q3146: i32 = pos;
        let sv3147 = self.ast_checkpoint();
        let mut r3149: i32 = q3146;
        let sa3153 = self.ast_checkpoint();
        let mut k3150: i32 = 0;
        loop {
            let sv3152 = self.ast_checkpoint();
            let mut q3154: i32 = r3149;
            let sv3155 = self.ast_checkpoint();
            q3154 = self.r_COI_clause(s, q3154);
            if q3154 >= 0 {
                q3154 = optional!(self, s, q3154, r_NAI_clause);
            }
            if q3154 < 0 {
                self.ast_restore(sv3155);
            }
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
        if q3146 >= 0 {
            q3146 = optional!(self, s, q3146, r_DOI_clause);
        }
        if q3146 < 0 {
            self.ast_restore(sv3147);
        }
        let a3144 = q3146;
        if a3144 < 0 {
            self.ast_restore(sv3145);
        }
        res = a3144;
        if res < 0 {
            let sv3168 = self.ast_checkpoint();
            let mut q3169: i32 = pos;
            let sv3170 = self.ast_checkpoint();
            let mut r3172: i32 = q3169;
            let sa3176 = self.ast_checkpoint();
            let mut k3173: i32 = 0;
            loop {
                let sv3175 = self.ast_checkpoint();
                let mut q3177: i32 = r3172;
                let sv3178 = self.ast_checkpoint();
                q3177 = self.r_COI_clause(s, q3177);
                if q3177 >= 0 {
                    q3177 = optional!(self, s, q3177, r_NAI_clause);
                }
                if q3177 < 0 {
                    self.ast_restore(sv3178);
                }
                let n3174 = q3177;
                if n3174 < 0 || n3174 == r3172 {
                    self.ast_restore(sv3175);
                    break;
                }
                r3172 = n3174;
                k3173 += 1;
            }
            q3169 = r3172;
            if q3169 >= 0 {
                q3169 = self.r_DOI_clause(s, q3169);
            }
            if q3169 < 0 {
                self.ast_restore(sv3170);
            }
            let a3167 = q3169;
            if a3167 < 0 {
                self.ast_restore(sv3168);
            }
            res = a3167;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(182, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_indicators_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 176);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(140, pos);
        }
        let mut q3186: i32 = pos;
        let sv3187 = self.ast_checkpoint();
        q3186 = optional!(self, s, q3186, r_FUhE_clause);
        if q3186 >= 0 {
            let sa3198 = self.ast_checkpoint();
            let (r3194, k3195) = self.repeat(s, q3186, Self::r_indicator);
            if k3195 < 1 {
                self.ast_restore(sa3198);
            }
            q3186 = if k3195 >= 1 { r3194 } else { -1 };
        }
        if q3186 < 0 {
            self.ast_restore(sv3187);
        }
        let res = q3186;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(140, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(139, pos);
        }
        let mut res: i32 = -1;
        let sv3200 = self.ast_checkpoint();
        let mut q3201: i32 = pos;
        let sv3202 = self.ast_checkpoint();
        let mut t3203: i32 = -1;
        let sv3205 = self.ast_checkpoint();
        let a3204 = self.r_UI_clause(s, q3201);
        if a3204 < 0 {
            self.ast_restore(sv3205);
        }
        t3203 = a3204;
        if t3203 < 0 {
            let sv3207 = self.ast_checkpoint();
            let a3206 = self.r_CAI_clause(s, q3201);
            if a3206 < 0 {
                self.ast_restore(sv3207);
            }
            t3203 = a3206;
        }
        q3201 = t3203;
        if q3201 >= 0 {
            q3201 = optional!(self, s, q3201, r_NAI_clause);
        }
        if q3201 < 0 {
            self.ast_restore(sv3202);
        }
        let a3199 = q3201;
        if a3199 < 0 {
            self.ast_restore(sv3200);
        }
        res = a3199;
        if res < 0 {
            let sv3214 = self.ast_checkpoint();
            let a3213 = self.r_DAhO_clause(s, pos);
            if a3213 < 0 {
                self.ast_restore(sv3214);
            }
            res = a3213;
        }
        if res < 0 {
            let sv3216 = self.ast_checkpoint();
            let a3215 = self.r_FUhO_clause(s, pos);
            if a3215 < 0 {
                self.ast_restore(sv3216);
            }
            res = a3215;
        }
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(139, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_pre_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 216);
        let mut q3217: i32 = pos;
        let sv3218 = self.ast_checkpoint();
        q3217 = optional!(self, s, q3217, r_sa_clause);
        if q3217 >= 0 {
            q3217 = optional!(self, s, q3217, r_si_clause);
        }
        if q3217 >= 0 {
            (q3217, _) = self.repeat(s, q3217, Self::r_BAhE_clause);
        }
        if q3217 < 0 {
            self.ast_restore(sv3218);
        }
        let res = q3217;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_post_clause_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 214);
        let mut q3235: i32 = pos;
        let sv3236 = self.ast_checkpoint();
        q3235 = optional!(self, s, q3235, r_spaces);
        if q3235 >= 0 {
            q3235 = self.not_ahead(s, q3235, Self::r_ZEI_clause);
        }
        if q3235 >= 0 {
            q3235 = self.not_ahead(s, q3235, Self::r_BU_clause);
        }
        if q3235 >= 0 {
            (q3235, _) = self.repeat(s, q3235, Self::r_indicators);
        }
        if q3235 < 0 {
            self.ast_restore(sv3236);
        }
        let res = q3235;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_su_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_su {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 260);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(167, pos);
        }
        let mut q3256: i32 = pos;
        let sv3257 = self.ast_checkpoint();
        let mut r3259: i32 = q3256;
        let sa3263 = self.ast_checkpoint();
        let mut k3260: i32 = 0;
        loop {
            let sv3262 = self.ast_checkpoint();
            let mut n3261: i32 = -1;
            let sv3265 = self.ast_checkpoint();
            let a3264 = self.r_erasable_clause(s, r3259);
            if a3264 < 0 {
                self.ast_restore(sv3265);
            }
            n3261 = a3264;
            if n3261 < 0 {
                let sv3267 = self.ast_checkpoint();
                let mut q3268: i32 = r3259;
                let sv3269 = self.ast_checkpoint();
                q3268 = self.not_ahead(s, q3268, Self::r_SU_clause);
                if q3268 >= 0 {
                    q3268 = self.r_any_word(s, q3268);
                }
                if q3268 < 0 {
                    self.ast_restore(sv3269);
                }
                let a3266 = q3268;
                if a3266 < 0 {
                    self.ast_restore(sv3267);
                }
                n3261 = a3266;
            }
            if n3261 < 0 || n3261 == r3259 {
                self.ast_restore(sv3262);
                break;
            }
            r3259 = n3261;
            k3260 += 1;
        }
        q3256 = r3259;
        if q3256 >= 0 {
            q3256 = self.r_SU_clause(s, q3256);
        }
        if q3256 < 0 {
            self.ast_restore(sv3257);
        }
        let res = q3256;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(167, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sa_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 226);
        let mut q3276: i32 = pos;
        let sv3277 = self.ast_checkpoint();
        q3276 = self.not_ahead(s, q3276, Self::r_SA);
        if q3276 >= 0 {
            q3276 = self.not_ahead(s, q3276, Self::r_SU);
        }
        if q3276 >= 0 {
            q3276 = self.r_erasable_clause(s, q3276);
        }
        if q3276 < 0 {
            self.ast_restore(sv3277);
        }
        let res = q3276;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_sa_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_sa {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 225);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(160, pos);
        }
        let mut r3287: i32 = pos;
        let sa3291 = self.ast_checkpoint();
        let mut k3288: i32 = 0;
        loop {
            let sv3290 = self.ast_checkpoint();
            let mut n3289: i32 = -1;
            let sv3293 = self.ast_checkpoint();
            let mut q3294: i32 = r3287;
            let sv3295 = self.ast_checkpoint();
            q3294 = self.and_ahead(s, q3294, Self::r_BRIVLA);
            if q3294 >= 0 {
                let sa3305 = self.ast_checkpoint();
                let (r3301, k3302) = self.repeat(s, q3294, Self::r_sa_word);
                if k3302 < 1 {
                    self.ast_restore(sa3305);
                }
                q3294 = if k3302 >= 1 { r3301 } else { -1 };
            }
            if q3294 >= 0 {
                q3294 = self.r_SA(s, q3294);
            }
            if q3294 >= 0 {
                q3294 = optional!(self, s, q3294, r_spaces);
            }
            if q3294 >= 0 {
                q3294 = self.and_ahead(s, q3294, Self::r_BRIVLA);
            }
            if q3294 < 0 {
                self.ast_restore(sv3295);
            }
            let a3292 = q3294;
            if a3292 < 0 {
                self.ast_restore(sv3293);
            }
            n3289 = a3292;
            if n3289 < 0 {
                let sv3317 = self.ast_checkpoint();
                let mut q3318: i32 = r3287;
                let sv3319 = self.ast_checkpoint();
                q3318 = self.and_ahead(s, q3318, Self::r_CMEVLA);
                if q3318 >= 0 {
                    let sa3329 = self.ast_checkpoint();
                    let (r3325, k3326) = self.repeat(s, q3318, Self::r_sa_word);
                    if k3326 < 1 {
                        self.ast_restore(sa3329);
                    }
                    q3318 = if k3326 >= 1 { r3325 } else { -1 };
                }
                if q3318 >= 0 {
                    q3318 = self.r_SA(s, q3318);
                }
                if q3318 >= 0 {
                    q3318 = optional!(self, s, q3318, r_spaces);
                }
                if q3318 >= 0 {
                    q3318 = self.and_ahead(s, q3318, Self::r_CMEVLA);
                }
                if q3318 < 0 {
                    self.ast_restore(sv3319);
                }
                let a3316 = q3318;
                if a3316 < 0 {
                    self.ast_restore(sv3317);
                }
                n3289 = a3316;
            }
            if n3289 < 0 {
                let sv3341 = self.ast_checkpoint();
                let mut q3342: i32 = r3287;
                let sv3343 = self.ast_checkpoint();
                q3342 = self.and_ahead(s, q3342, Self::r_LE);
                if q3342 >= 0 {
                    let sa3353 = self.ast_checkpoint();
                    let (r3349, k3350) = self.repeat(s, q3342, Self::r_sa_word);
                    if k3350 < 1 {
                        self.ast_restore(sa3353);
                    }
                    q3342 = if k3350 >= 1 { r3349 } else { -1 };
                }
                if q3342 >= 0 {
                    q3342 = self.r_SA(s, q3342);
                }
                if q3342 >= 0 {
                    q3342 = optional!(self, s, q3342, r_spaces);
                }
                if q3342 >= 0 {
                    q3342 = self.and_ahead(s, q3342, Self::r_LE);
                }
                if q3342 < 0 {
                    self.ast_restore(sv3343);
                }
                let a3340 = q3342;
                if a3340 < 0 {
                    self.ast_restore(sv3341);
                }
                n3289 = a3340;
            }
            if n3289 < 0 {
                let sv3365 = self.ast_checkpoint();
                let mut q3366: i32 = r3287;
                let sv3367 = self.ast_checkpoint();
                q3366 = self.and_ahead(s, q3366, Self::r_LA);
                if q3366 >= 0 {
                    let sa3377 = self.ast_checkpoint();
                    let (r3373, k3374) = self.repeat(s, q3366, Self::r_sa_word);
                    if k3374 < 1 {
                        self.ast_restore(sa3377);
                    }
                    q3366 = if k3374 >= 1 { r3373 } else { -1 };
                }
                if q3366 >= 0 {
                    q3366 = self.r_SA(s, q3366);
                }
                if q3366 >= 0 {
                    q3366 = optional!(self, s, q3366, r_spaces);
                }
                if q3366 >= 0 {
                    q3366 = self.and_ahead(s, q3366, Self::r_LA);
                }
                if q3366 < 0 {
                    self.ast_restore(sv3367);
                }
                let a3364 = q3366;
                if a3364 < 0 {
                    self.ast_restore(sv3365);
                }
                n3289 = a3364;
            }
            if n3289 < 0 {
                let sv3389 = self.ast_checkpoint();
                let mut q3390: i32 = r3287;
                let sv3391 = self.ast_checkpoint();
                q3390 = self.and_ahead(s, q3390, Self::r_KOhA);
                if q3390 >= 0 {
                    let sa3401 = self.ast_checkpoint();
                    let (r3397, k3398) = self.repeat(s, q3390, Self::r_sa_word);
                    if k3398 < 1 {
                        self.ast_restore(sa3401);
                    }
                    q3390 = if k3398 >= 1 { r3397 } else { -1 };
                }
                if q3390 >= 0 {
                    q3390 = self.r_SA(s, q3390);
                }
                if q3390 >= 0 {
                    q3390 = optional!(self, s, q3390, r_spaces);
                }
                if q3390 >= 0 {
                    q3390 = self.and_ahead(s, q3390, Self::r_KOhA);
                }
                if q3390 < 0 {
                    self.ast_restore(sv3391);
                }
                let a3388 = q3390;
                if a3388 < 0 {
                    self.ast_restore(sv3389);
                }
                n3289 = a3388;
            }
            if n3289 < 0 {
                let sv3413 = self.ast_checkpoint();
                let mut q3414: i32 = r3287;
                let sv3415 = self.ast_checkpoint();
                q3414 = self.and_ahead(s, q3414, Self::r_I);
                if q3414 >= 0 {
                    let sa3425 = self.ast_checkpoint();
                    let (r3421, k3422) = self.repeat(s, q3414, Self::r_sa_word);
                    if k3422 < 1 {
                        self.ast_restore(sa3425);
                    }
                    q3414 = if k3422 >= 1 { r3421 } else { -1 };
                }
                if q3414 >= 0 {
                    q3414 = self.r_SA(s, q3414);
                }
                if q3414 >= 0 {
                    q3414 = optional!(self, s, q3414, r_spaces);
                }
                if q3414 >= 0 {
                    q3414 = self.and_ahead(s, q3414, Self::r_I);
                }
                if q3414 < 0 {
                    self.ast_restore(sv3415);
                }
                let a3412 = q3414;
                if a3412 < 0 {
                    self.ast_restore(sv3413);
                }
                n3289 = a3412;
            }
            if n3289 < 0 {
                let sv3437 = self.ast_checkpoint();
                let mut q3438: i32 = r3287;
                let sv3439 = self.ast_checkpoint();
                q3438 = self.and_ahead(s, q3438, Self::r_NIhO);
                if q3438 >= 0 {
                    let sa3449 = self.ast_checkpoint();
                    let (r3445, k3446) = self.repeat(s, q3438, Self::r_sa_word);
                    if k3446 < 1 {
                        self.ast_restore(sa3449);
                    }
                    q3438 = if k3446 >= 1 { r3445 } else { -1 };
                }
                if q3438 >= 0 {
                    q3438 = self.r_SA(s, q3438);
                }
                if q3438 >= 0 {
                    q3438 = optional!(self, s, q3438, r_spaces);
                }
                if q3438 >= 0 {
                    q3438 = self.and_ahead(s, q3438, Self::r_NIhO);
                }
                if q3438 < 0 {
                    self.ast_restore(sv3439);
                }
                let a3436 = q3438;
                if a3436 < 0 {
                    self.ast_restore(sv3437);
                }
                n3289 = a3436;
            }
            if n3289 < 0 {
                let sv3461 = self.ast_checkpoint();
                let mut q3462: i32 = r3287;
                let sv3463 = self.ast_checkpoint();
                q3462 = self.and_ahead(s, q3462, Self::r_NU);
                if q3462 >= 0 {
                    let sa3473 = self.ast_checkpoint();
                    let (r3469, k3470) = self.repeat(s, q3462, Self::r_sa_word);
                    if k3470 < 1 {
                        self.ast_restore(sa3473);
                    }
                    q3462 = if k3470 >= 1 { r3469 } else { -1 };
                }
                if q3462 >= 0 {
                    q3462 = self.r_SA(s, q3462);
                }
                if q3462 >= 0 {
                    q3462 = optional!(self, s, q3462, r_spaces);
                }
                if q3462 >= 0 {
                    q3462 = self.and_ahead(s, q3462, Self::r_NU);
                }
                if q3462 < 0 {
                    self.ast_restore(sv3463);
                }
                let a3460 = q3462;
                if a3460 < 0 {
                    self.ast_restore(sv3461);
                }
                n3289 = a3460;
            }
            if n3289 < 0 {
                let sv3485 = self.ast_checkpoint();
                let mut q3486: i32 = r3287;
                let sv3487 = self.ast_checkpoint();
                q3486 = self.and_ahead(s, q3486, Self::r_NOI);
                if q3486 >= 0 {
                    let sa3497 = self.ast_checkpoint();
                    let (r3493, k3494) = self.repeat(s, q3486, Self::r_sa_word);
                    if k3494 < 1 {
                        self.ast_restore(sa3497);
                    }
                    q3486 = if k3494 >= 1 { r3493 } else { -1 };
                }
                if q3486 >= 0 {
                    q3486 = self.r_SA(s, q3486);
                }
                if q3486 >= 0 {
                    q3486 = optional!(self, s, q3486, r_spaces);
                }
                if q3486 >= 0 {
                    q3486 = self.and_ahead(s, q3486, Self::r_NOI);
                }
                if q3486 < 0 {
                    self.ast_restore(sv3487);
                }
                let a3484 = q3486;
                if a3484 < 0 {
                    self.ast_restore(sv3485);
                }
                n3289 = a3484;
            }
            if n3289 < 0 {
                let sv3509 = self.ast_checkpoint();
                let mut q3510: i32 = r3287;
                let sv3511 = self.ast_checkpoint();
                q3510 = self.and_ahead(s, q3510, Self::r_GOI);
                if q3510 >= 0 {
                    let sa3521 = self.ast_checkpoint();
                    let (r3517, k3518) = self.repeat(s, q3510, Self::r_sa_word);
                    if k3518 < 1 {
                        self.ast_restore(sa3521);
                    }
                    q3510 = if k3518 >= 1 { r3517 } else { -1 };
                }
                if q3510 >= 0 {
                    q3510 = self.r_SA(s, q3510);
                }
                if q3510 >= 0 {
                    q3510 = optional!(self, s, q3510, r_spaces);
                }
                if q3510 >= 0 {
                    q3510 = self.and_ahead(s, q3510, Self::r_GOI);
                }
                if q3510 < 0 {
                    self.ast_restore(sv3511);
                }
                let a3508 = q3510;
                if a3508 < 0 {
                    self.ast_restore(sv3509);
                }
                n3289 = a3508;
            }
            if n3289 < 0 {
                let sv3533 = self.ast_checkpoint();
                let mut q3534: i32 = r3287;
                let sv3535 = self.ast_checkpoint();
                q3534 = self.and_ahead(s, q3534, Self::r_FA);
                if q3534 >= 0 {
                    let sa3545 = self.ast_checkpoint();
                    let (r3541, k3542) = self.repeat(s, q3534, Self::r_sa_word);
                    if k3542 < 1 {
                        self.ast_restore(sa3545);
                    }
                    q3534 = if k3542 >= 1 { r3541 } else { -1 };
                }
                if q3534 >= 0 {
                    q3534 = self.r_SA(s, q3534);
                }
                if q3534 >= 0 {
                    q3534 = optional!(self, s, q3534, r_spaces);
                }
                if q3534 >= 0 {
                    q3534 = self.and_ahead(s, q3534, Self::r_FA);
                }
                if q3534 < 0 {
                    self.ast_restore(sv3535);
                }
                let a3532 = q3534;
                if a3532 < 0 {
                    self.ast_restore(sv3533);
                }
                n3289 = a3532;
            }
            if n3289 < 0 {
                let sv3557 = self.ast_checkpoint();
                let mut q3558: i32 = r3287;
                let sv3559 = self.ast_checkpoint();
                q3558 = self.and_ahead(s, q3558, Self::r_PU);
                if q3558 >= 0 {
                    let sa3569 = self.ast_checkpoint();
                    let (r3565, k3566) = self.repeat(s, q3558, Self::r_sa_word);
                    if k3566 < 1 {
                        self.ast_restore(sa3569);
                    }
                    q3558 = if k3566 >= 1 { r3565 } else { -1 };
                }
                if q3558 >= 0 {
                    q3558 = self.r_SA(s, q3558);
                }
                if q3558 >= 0 {
                    q3558 = optional!(self, s, q3558, r_spaces);
                }
                if q3558 >= 0 {
                    q3558 = self.and_ahead(s, q3558, Self::r_PU);
                }
                if q3558 < 0 {
                    self.ast_restore(sv3559);
                }
                let a3556 = q3558;
                if a3556 < 0 {
                    self.ast_restore(sv3557);
                }
                n3289 = a3556;
            }
            if n3289 < 0 {
                let sv3581 = self.ast_checkpoint();
                let mut q3582: i32 = r3287;
                let sv3583 = self.ast_checkpoint();
                q3582 = self.and_ahead(s, q3582, Self::r_BAI);
                if q3582 >= 0 {
                    let sa3593 = self.ast_checkpoint();
                    let (r3589, k3590) = self.repeat(s, q3582, Self::r_sa_word);
                    if k3590 < 1 {
                        self.ast_restore(sa3593);
                    }
                    q3582 = if k3590 >= 1 { r3589 } else { -1 };
                }
                if q3582 >= 0 {
                    q3582 = self.r_SA(s, q3582);
                }
                if q3582 >= 0 {
                    q3582 = optional!(self, s, q3582, r_spaces);
                }
                if q3582 >= 0 {
                    q3582 = self.and_ahead(s, q3582, Self::r_BAI);
                }
                if q3582 < 0 {
                    self.ast_restore(sv3583);
                }
                let a3580 = q3582;
                if a3580 < 0 {
                    self.ast_restore(sv3581);
                }
                n3289 = a3580;
            }
            if n3289 < 0 {
                let sv3605 = self.ast_checkpoint();
                let mut q3606: i32 = r3287;
                let sv3607 = self.ast_checkpoint();
                q3606 = self.and_ahead(s, q3606, Self::r_A);
                if q3606 >= 0 {
                    let sa3617 = self.ast_checkpoint();
                    let (r3613, k3614) = self.repeat(s, q3606, Self::r_sa_word);
                    if k3614 < 1 {
                        self.ast_restore(sa3617);
                    }
                    q3606 = if k3614 >= 1 { r3613 } else { -1 };
                }
                if q3606 >= 0 {
                    q3606 = self.r_SA(s, q3606);
                }
                if q3606 >= 0 {
                    q3606 = optional!(self, s, q3606, r_spaces);
                }
                if q3606 >= 0 {
                    q3606 = self.and_ahead(s, q3606, Self::r_A);
                }
                if q3606 < 0 {
                    self.ast_restore(sv3607);
                }
                let a3604 = q3606;
                if a3604 < 0 {
                    self.ast_restore(sv3605);
                }
                n3289 = a3604;
            }
            if n3289 < 0 {
                let sv3629 = self.ast_checkpoint();
                let mut q3630: i32 = r3287;
                let sv3631 = self.ast_checkpoint();
                q3630 = self.and_ahead(s, q3630, Self::r_JA);
                if q3630 >= 0 {
                    let sa3641 = self.ast_checkpoint();
                    let (r3637, k3638) = self.repeat(s, q3630, Self::r_sa_word);
                    if k3638 < 1 {
                        self.ast_restore(sa3641);
                    }
                    q3630 = if k3638 >= 1 { r3637 } else { -1 };
                }
                if q3630 >= 0 {
                    q3630 = self.r_SA(s, q3630);
                }
                if q3630 >= 0 {
                    q3630 = optional!(self, s, q3630, r_spaces);
                }
                if q3630 >= 0 {
                    q3630 = self.and_ahead(s, q3630, Self::r_JA);
                }
                if q3630 < 0 {
                    self.ast_restore(sv3631);
                }
                let a3628 = q3630;
                if a3628 < 0 {
                    self.ast_restore(sv3629);
                }
                n3289 = a3628;
            }
            if n3289 < 0 {
                let sv3653 = self.ast_checkpoint();
                let mut q3654: i32 = r3287;
                let sv3655 = self.ast_checkpoint();
                q3654 = self.and_ahead(s, q3654, Self::r_GIhA);
                if q3654 >= 0 {
                    let sa3665 = self.ast_checkpoint();
                    let (r3661, k3662) = self.repeat(s, q3654, Self::r_sa_word);
                    if k3662 < 1 {
                        self.ast_restore(sa3665);
                    }
                    q3654 = if k3662 >= 1 { r3661 } else { -1 };
                }
                if q3654 >= 0 {
                    q3654 = self.r_SA(s, q3654);
                }
                if q3654 >= 0 {
                    q3654 = optional!(self, s, q3654, r_spaces);
                }
                if q3654 >= 0 {
                    q3654 = self.and_ahead(s, q3654, Self::r_GIhA);
                }
                if q3654 < 0 {
                    self.ast_restore(sv3655);
                }
                let a3652 = q3654;
                if a3652 < 0 {
                    self.ast_restore(sv3653);
                }
                n3289 = a3652;
            }
            if n3289 < 0 {
                let sv3677 = self.ast_checkpoint();
                let mut q3678: i32 = r3287;
                let sv3679 = self.ast_checkpoint();
                q3678 = self.and_ahead(s, q3678, Self::r_JOI);
                if q3678 >= 0 {
                    let sa3689 = self.ast_checkpoint();
                    let (r3685, k3686) = self.repeat(s, q3678, Self::r_sa_word);
                    if k3686 < 1 {
                        self.ast_restore(sa3689);
                    }
                    q3678 = if k3686 >= 1 { r3685 } else { -1 };
                }
                if q3678 >= 0 {
                    q3678 = self.r_SA(s, q3678);
                }
                if q3678 >= 0 {
                    q3678 = optional!(self, s, q3678, r_spaces);
                }
                if q3678 >= 0 {
                    q3678 = self.and_ahead(s, q3678, Self::r_JOI);
                }
                if q3678 < 0 {
                    self.ast_restore(sv3679);
                }
                let a3676 = q3678;
                if a3676 < 0 {
                    self.ast_restore(sv3677);
                }
                n3289 = a3676;
            }
            if n3289 < 0 {
                let sv3701 = self.ast_checkpoint();
                let mut q3702: i32 = r3287;
                let sv3703 = self.ast_checkpoint();
                q3702 = self.and_ahead(s, q3702, Self::r_GA);
                if q3702 >= 0 {
                    let sa3713 = self.ast_checkpoint();
                    let (r3709, k3710) = self.repeat(s, q3702, Self::r_sa_word);
                    if k3710 < 1 {
                        self.ast_restore(sa3713);
                    }
                    q3702 = if k3710 >= 1 { r3709 } else { -1 };
                }
                if q3702 >= 0 {
                    q3702 = self.r_SA(s, q3702);
                }
                if q3702 >= 0 {
                    q3702 = optional!(self, s, q3702, r_spaces);
                }
                if q3702 >= 0 {
                    q3702 = self.and_ahead(s, q3702, Self::r_GA);
                }
                if q3702 < 0 {
                    self.ast_restore(sv3703);
                }
                let a3700 = q3702;
                if a3700 < 0 {
                    self.ast_restore(sv3701);
                }
                n3289 = a3700;
            }
            if n3289 < 0 {
                let sv3725 = self.ast_checkpoint();
                let mut q3726: i32 = r3287;
                let sv3727 = self.ast_checkpoint();
                q3726 = self.and_ahead(s, q3726, Self::r_KE);
                if q3726 >= 0 {
                    let sa3737 = self.ast_checkpoint();
                    let (r3733, k3734) = self.repeat(s, q3726, Self::r_sa_word);
                    if k3734 < 1 {
                        self.ast_restore(sa3737);
                    }
                    q3726 = if k3734 >= 1 { r3733 } else { -1 };
                }
                if q3726 >= 0 {
                    q3726 = self.r_SA(s, q3726);
                }
                if q3726 >= 0 {
                    q3726 = optional!(self, s, q3726, r_spaces);
                }
                if q3726 >= 0 {
                    q3726 = self.and_ahead(s, q3726, Self::r_KE);
                }
                if q3726 < 0 {
                    self.ast_restore(sv3727);
                }
                let a3724 = q3726;
                if a3724 < 0 {
                    self.ast_restore(sv3725);
                }
                n3289 = a3724;
            }
            if n3289 < 0 {
                let sv3749 = self.ast_checkpoint();
                let mut q3750: i32 = r3287;
                let sv3751 = self.ast_checkpoint();
                q3750 = self.and_ahead(s, q3750, Self::r_TO);
                if q3750 >= 0 {
                    let sa3761 = self.ast_checkpoint();
                    let (r3757, k3758) = self.repeat(s, q3750, Self::r_sa_word);
                    if k3758 < 1 {
                        self.ast_restore(sa3761);
                    }
                    q3750 = if k3758 >= 1 { r3757 } else { -1 };
                }
                if q3750 >= 0 {
                    q3750 = self.r_SA(s, q3750);
                }
                if q3750 >= 0 {
                    q3750 = optional!(self, s, q3750, r_spaces);
                }
                if q3750 >= 0 {
                    q3750 = self.and_ahead(s, q3750, Self::r_TO);
                }
                if q3750 < 0 {
                    self.ast_restore(sv3751);
                }
                let a3748 = q3750;
                if a3748 < 0 {
                    self.ast_restore(sv3749);
                }
                n3289 = a3748;
            }
            if n3289 < 0 {
                let sv3773 = self.ast_checkpoint();
                let mut q3774: i32 = r3287;
                let sv3775 = self.ast_checkpoint();
                q3774 = self.and_ahead(s, q3774, Self::r_SEI);
                if q3774 >= 0 {
                    let sa3785 = self.ast_checkpoint();
                    let (r3781, k3782) = self.repeat(s, q3774, Self::r_sa_word);
                    if k3782 < 1 {
                        self.ast_restore(sa3785);
                    }
                    q3774 = if k3782 >= 1 { r3781 } else { -1 };
                }
                if q3774 >= 0 {
                    q3774 = self.r_SA(s, q3774);
                }
                if q3774 >= 0 {
                    q3774 = optional!(self, s, q3774, r_spaces);
                }
                if q3774 >= 0 {
                    q3774 = self.and_ahead(s, q3774, Self::r_SEI);
                }
                if q3774 < 0 {
                    self.ast_restore(sv3775);
                }
                let a3772 = q3774;
                if a3772 < 0 {
                    self.ast_restore(sv3773);
                }
                n3289 = a3772;
            }
            if n3289 < 0 {
                let sv3797 = self.ast_checkpoint();
                let mut q3798: i32 = r3287;
                let sv3799 = self.ast_checkpoint();
                q3798 = self.and_ahead(s, q3798, Self::r_LU);
                if q3798 >= 0 {
                    let sa3809 = self.ast_checkpoint();
                    let (r3805, k3806) = self.repeat(s, q3798, Self::r_sa_word);
                    if k3806 < 1 {
                        self.ast_restore(sa3809);
                    }
                    q3798 = if k3806 >= 1 { r3805 } else { -1 };
                }
                if q3798 >= 0 {
                    q3798 = self.r_SA(s, q3798);
                }
                if q3798 >= 0 {
                    q3798 = optional!(self, s, q3798, r_spaces);
                }
                if q3798 >= 0 {
                    q3798 = self.and_ahead(s, q3798, Self::r_LU);
                }
                if q3798 < 0 {
                    self.ast_restore(sv3799);
                }
                let a3796 = q3798;
                if a3796 < 0 {
                    self.ast_restore(sv3797);
                }
                n3289 = a3796;
            }
            if n3289 < 0 {
                let sv3821 = self.ast_checkpoint();
                let mut q3822: i32 = r3287;
                let sv3823 = self.ast_checkpoint();
                q3822 = self.and_ahead(s, q3822, Self::r_ZO);
                if q3822 >= 0 {
                    let sa3833 = self.ast_checkpoint();
                    let (r3829, k3830) = self.repeat(s, q3822, Self::r_sa_word);
                    if k3830 < 1 {
                        self.ast_restore(sa3833);
                    }
                    q3822 = if k3830 >= 1 { r3829 } else { -1 };
                }
                if q3822 >= 0 {
                    q3822 = self.r_SA(s, q3822);
                }
                if q3822 >= 0 {
                    q3822 = optional!(self, s, q3822, r_spaces);
                }
                if q3822 >= 0 {
                    q3822 = self.and_ahead(s, q3822, Self::r_ZO);
                }
                if q3822 < 0 {
                    self.ast_restore(sv3823);
                }
                let a3820 = q3822;
                if a3820 < 0 {
                    self.ast_restore(sv3821);
                }
                n3289 = a3820;
            }
            if n3289 < 0 {
                let sv3845 = self.ast_checkpoint();
                let mut q3846: i32 = r3287;
                let sv3847 = self.ast_checkpoint();
                q3846 = self.and_ahead(s, q3846, Self::r_ZOI);
                if q3846 >= 0 {
                    let sa3857 = self.ast_checkpoint();
                    let (r3853, k3854) = self.repeat(s, q3846, Self::r_sa_word);
                    if k3854 < 1 {
                        self.ast_restore(sa3857);
                    }
                    q3846 = if k3854 >= 1 { r3853 } else { -1 };
                }
                if q3846 >= 0 {
                    q3846 = self.r_SA(s, q3846);
                }
                if q3846 >= 0 {
                    q3846 = optional!(self, s, q3846, r_spaces);
                }
                if q3846 >= 0 {
                    q3846 = self.and_ahead(s, q3846, Self::r_ZOI);
                }
                if q3846 < 0 {
                    self.ast_restore(sv3847);
                }
                let a3844 = q3846;
                if a3844 < 0 {
                    self.ast_restore(sv3845);
                }
                n3289 = a3844;
            }
            if n3289 < 0 {
                let sv3869 = self.ast_checkpoint();
                let mut q3870: i32 = r3287;
                let sv3871 = self.ast_checkpoint();
                q3870 = self.and_ahead(s, q3870, Self::r_LOhU);
                if q3870 >= 0 {
                    let sa3881 = self.ast_checkpoint();
                    let (r3877, k3878) = self.repeat(s, q3870, Self::r_sa_word);
                    if k3878 < 1 {
                        self.ast_restore(sa3881);
                    }
                    q3870 = if k3878 >= 1 { r3877 } else { -1 };
                }
                if q3870 >= 0 {
                    q3870 = self.r_SA(s, q3870);
                }
                if q3870 >= 0 {
                    q3870 = optional!(self, s, q3870, r_spaces);
                }
                if q3870 >= 0 {
                    q3870 = self.and_ahead(s, q3870, Self::r_LOhU);
                }
                if q3870 < 0 {
                    self.ast_restore(sv3871);
                }
                let a3868 = q3870;
                if a3868 < 0 {
                    self.ast_restore(sv3869);
                }
                n3289 = a3868;
            }
            if n3289 < 0 {
                let sv3893 = self.ast_checkpoint();
                let mut q3894: i32 = r3287;
                let sv3895 = self.ast_checkpoint();
                q3894 = self.and_ahead(s, q3894, Self::r_COI);
                if q3894 >= 0 {
                    let sa3905 = self.ast_checkpoint();
                    let (r3901, k3902) = self.repeat(s, q3894, Self::r_sa_word);
                    if k3902 < 1 {
                        self.ast_restore(sa3905);
                    }
                    q3894 = if k3902 >= 1 { r3901 } else { -1 };
                }
                if q3894 >= 0 {
                    q3894 = self.r_SA(s, q3894);
                }
                if q3894 >= 0 {
                    q3894 = optional!(self, s, q3894, r_spaces);
                }
                if q3894 >= 0 {
                    q3894 = self.and_ahead(s, q3894, Self::r_COI);
                }
                if q3894 < 0 {
                    self.ast_restore(sv3895);
                }
                let a3892 = q3894;
                if a3892 < 0 {
                    self.ast_restore(sv3893);
                }
                n3289 = a3892;
            }
            if n3289 < 0 {
                let sv3917 = self.ast_checkpoint();
                let mut q3918: i32 = r3287;
                let sv3919 = self.ast_checkpoint();
                q3918 = self.and_ahead(s, q3918, Self::r_PA);
                if q3918 >= 0 {
                    let sa3929 = self.ast_checkpoint();
                    let (r3925, k3926) = self.repeat(s, q3918, Self::r_sa_word);
                    if k3926 < 1 {
                        self.ast_restore(sa3929);
                    }
                    q3918 = if k3926 >= 1 { r3925 } else { -1 };
                }
                if q3918 >= 0 {
                    q3918 = self.r_SA(s, q3918);
                }
                if q3918 >= 0 {
                    q3918 = optional!(self, s, q3918, r_spaces);
                }
                if q3918 >= 0 {
                    q3918 = self.and_ahead(s, q3918, Self::r_PA);
                }
                if q3918 < 0 {
                    self.ast_restore(sv3919);
                }
                let a3916 = q3918;
                if a3916 < 0 {
                    self.ast_restore(sv3917);
                }
                n3289 = a3916;
            }
            if n3289 < 0 {
                let sv3941 = self.ast_checkpoint();
                let mut q3942: i32 = r3287;
                let sv3943 = self.ast_checkpoint();
                q3942 = self.and_ahead(s, q3942, Self::r_LI);
                if q3942 >= 0 {
                    let sa3953 = self.ast_checkpoint();
                    let (r3949, k3950) = self.repeat(s, q3942, Self::r_sa_word);
                    if k3950 < 1 {
                        self.ast_restore(sa3953);
                    }
                    q3942 = if k3950 >= 1 { r3949 } else { -1 };
                }
                if q3942 >= 0 {
                    q3942 = self.r_SA(s, q3942);
                }
                if q3942 >= 0 {
                    q3942 = optional!(self, s, q3942, r_spaces);
                }
                if q3942 >= 0 {
                    q3942 = self.and_ahead(s, q3942, Self::r_LI);
                }
                if q3942 < 0 {
                    self.ast_restore(sv3943);
                }
                let a3940 = q3942;
                if a3940 < 0 {
                    self.ast_restore(sv3941);
                }
                n3289 = a3940;
            }
            if n3289 < 0 {
                let sv3965 = self.ast_checkpoint();
                let mut q3966: i32 = r3287;
                let sv3967 = self.ast_checkpoint();
                q3966 = self.and_ahead(s, q3966, Self::r_PEhO);
                if q3966 >= 0 {
                    let sa3977 = self.ast_checkpoint();
                    let (r3973, k3974) = self.repeat(s, q3966, Self::r_sa_word);
                    if k3974 < 1 {
                        self.ast_restore(sa3977);
                    }
                    q3966 = if k3974 >= 1 { r3973 } else { -1 };
                }
                if q3966 >= 0 {
                    q3966 = self.r_SA(s, q3966);
                }
                if q3966 >= 0 {
                    q3966 = optional!(self, s, q3966, r_spaces);
                }
                if q3966 >= 0 {
                    q3966 = self.and_ahead(s, q3966, Self::r_PEhO);
                }
                if q3966 < 0 {
                    self.ast_restore(sv3967);
                }
                let a3964 = q3966;
                if a3964 < 0 {
                    self.ast_restore(sv3965);
                }
                n3289 = a3964;
            }
            if n3289 < 0 {
                let sv3989 = self.ast_checkpoint();
                let mut q3990: i32 = r3287;
                let sv3991 = self.ast_checkpoint();
                q3990 = self.and_ahead(s, q3990, Self::r_VEI);
                if q3990 >= 0 {
                    let sa4001 = self.ast_checkpoint();
                    let (r3997, k3998) = self.repeat(s, q3990, Self::r_sa_word);
                    if k3998 < 1 {
                        self.ast_restore(sa4001);
                    }
                    q3990 = if k3998 >= 1 { r3997 } else { -1 };
                }
                if q3990 >= 0 {
                    q3990 = self.r_SA(s, q3990);
                }
                if q3990 >= 0 {
                    q3990 = optional!(self, s, q3990, r_spaces);
                }
                if q3990 >= 0 {
                    q3990 = self.and_ahead(s, q3990, Self::r_VEI);
                }
                if q3990 < 0 {
                    self.ast_restore(sv3991);
                }
                let a3988 = q3990;
                if a3988 < 0 {
                    self.ast_restore(sv3989);
                }
                n3289 = a3988;
            }
            if n3289 < 0 {
                let sv4013 = self.ast_checkpoint();
                let mut q4014: i32 = r3287;
                let sv4015 = self.ast_checkpoint();
                q4014 = self.and_ahead(s, q4014, Self::r_NUhI);
                if q4014 >= 0 {
                    let sa4025 = self.ast_checkpoint();
                    let (r4021, k4022) = self.repeat(s, q4014, Self::r_sa_word);
                    if k4022 < 1 {
                        self.ast_restore(sa4025);
                    }
                    q4014 = if k4022 >= 1 { r4021 } else { -1 };
                }
                if q4014 >= 0 {
                    q4014 = self.r_SA(s, q4014);
                }
                if q4014 >= 0 {
                    q4014 = optional!(self, s, q4014, r_spaces);
                }
                if q4014 >= 0 {
                    q4014 = self.and_ahead(s, q4014, Self::r_NUhI);
                }
                if q4014 < 0 {
                    self.ast_restore(sv4015);
                }
                let a4012 = q4014;
                if a4012 < 0 {
                    self.ast_restore(sv4013);
                }
                n3289 = a4012;
            }
            if n3289 < 0 {
                let sv4037 = self.ast_checkpoint();
                let mut q4038: i32 = r3287;
                let sv4039 = self.ast_checkpoint();
                q4038 = self.and_ahead(s, q4038, Self::r_FIhO);
                if q4038 >= 0 {
                    let sa4049 = self.ast_checkpoint();
                    let (r4045, k4046) = self.repeat(s, q4038, Self::r_sa_word);
                    if k4046 < 1 {
                        self.ast_restore(sa4049);
                    }
                    q4038 = if k4046 >= 1 { r4045 } else { -1 };
                }
                if q4038 >= 0 {
                    q4038 = self.r_SA(s, q4038);
                }
                if q4038 >= 0 {
                    q4038 = optional!(self, s, q4038, r_spaces);
                }
                if q4038 >= 0 {
                    q4038 = self.and_ahead(s, q4038, Self::r_FIhO);
                }
                if q4038 < 0 {
                    self.ast_restore(sv4039);
                }
                let a4036 = q4038;
                if a4036 < 0 {
                    self.ast_restore(sv4037);
                }
                n3289 = a4036;
            }
            if n3289 < 0 {
                let sv4061 = self.ast_checkpoint();
                let mut q4062: i32 = r3287;
                let sv4063 = self.ast_checkpoint();
                q4062 = self.and_ahead(s, q4062, Self::r_TUhE);
                if q4062 >= 0 {
                    let sa4073 = self.ast_checkpoint();
                    let (r4069, k4070) = self.repeat(s, q4062, Self::r_sa_word);
                    if k4070 < 1 {
                        self.ast_restore(sa4073);
                    }
                    q4062 = if k4070 >= 1 { r4069 } else { -1 };
                }
                if q4062 >= 0 {
                    q4062 = self.r_SA(s, q4062);
                }
                if q4062 >= 0 {
                    q4062 = optional!(self, s, q4062, r_spaces);
                }
                if q4062 >= 0 {
                    q4062 = self.and_ahead(s, q4062, Self::r_TUhE);
                }
                if q4062 < 0 {
                    self.ast_restore(sv4063);
                }
                let a4060 = q4062;
                if a4060 < 0 {
                    self.ast_restore(sv4061);
                }
                n3289 = a4060;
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
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(160, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline]
    pub(crate) fn r_si_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_si_clause_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_si_clause_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_si {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 236);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(163, pos);
        }
        let mut r4084: i32 = pos;
        let sa4088 = self.ast_checkpoint();
        let mut k4085: i32 = 0;
        loop {
            let sv4087 = self.ast_checkpoint();
            let mut q4089: i32 = r4084;
            let sv4090 = self.ast_checkpoint();
            q4089 = self.r_erasable_clause(s, q4089);
            if q4089 >= 0 {
                q4089 = optional!(self, s, q4089, r_si_clause);
            }
            if q4089 >= 0 {
                q4089 = self.r_SI(s, q4089);
            }
            if q4089 >= 0 {
                q4089 = optional!(self, s, q4089, r_spaces);
            }
            if q4089 < 0 {
                self.ast_restore(sv4090);
            }
            let n4086 = q4089;
            if n4086 < 0 || n4086 == r4084 {
                self.ast_restore(sv4087);
                break;
            }
            r4084 = n4086;
            k4085 += 1;
        }
        if k4085 < 1 {
            self.ast_restore(sa4088);
        }
        let res = if k4085 >= 1 { r4084 } else { -1 };
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(163, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_erasable_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 156);
        let mut q4103: i32 = pos;
        let sv4104 = self.ast_checkpoint();
        q4103 = self.not_ahead(s, q4103, Self::r_SI);
        if q4103 >= 0 {
            q4103 = self.not_ahead(s, q4103, Self::r_SU);
        }
        if q4103 >= 0 {
            let mut t4113: i32 = -1;
            let sv4115 = self.ast_checkpoint();
            let mut q4116: i32 = q4103;
            let sv4117 = self.ast_checkpoint();
            q4116 = self.r_ZO(s, q4116);
            if q4116 >= 0 {
                q4116 = optional!(self, s, q4116, r_initial_spaces);
            }
            if q4116 >= 0 {
                q4116 = self.r_any_word(s, q4116);
            }
            if q4116 < 0 {
                self.ast_restore(sv4117);
            }
            let a4114 = q4116;
            if a4114 < 0 {
                self.ast_restore(sv4115);
            }
            t4113 = a4114;
            if t4113 < 0 {
                let sv4126 = self.ast_checkpoint();
                let mut q4127: i32 = q4103;
                let sv4128 = self.ast_checkpoint();
                q4127 = self.r_ZOI(s, q4127);
                if q4127 >= 0 {
                    q4127 = optional!(self, s, q4127, r_spaces);
                }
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
                if q4127 >= 0 {
                    q4127 = self.r_zoi_close(s, q4127, zoi_delim);
                }
                if q4127 < 0 {
                    self.ast_restore(sv4128);
                }
                let a4125 = q4127;
                if a4125 < 0 {
                    self.ast_restore(sv4126);
                }
                t4113 = a4125;
            }
            if t4113 < 0 {
                let sv4144 = self.ast_checkpoint();
                let mut q4145: i32 = q4103;
                let sv4146 = self.ast_checkpoint();
                q4145 = self.r_LOhU(s, q4145);
                if q4145 >= 0 {
                    q4145 = optional!(self, s, q4145, r_spaces);
                }
                if q4145 >= 0 {
                    let mut r4154: i32 = q4145;
                    let sa4158 = self.ast_checkpoint();
                    let mut k4155: i32 = 0;
                    loop {
                        let sv4157 = self.ast_checkpoint();
                        let mut q4159: i32 = r4154;
                        let sv4160 = self.ast_checkpoint();
                        q4159 = self.not_ahead(s, q4159, Self::r_LEhU);
                        if q4159 >= 0 {
                            q4159 = self.r_any_word(s, q4159);
                        }
                        if q4159 < 0 {
                            self.ast_restore(sv4160);
                        }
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
                if q4145 >= 0 {
                    q4145 = self.r_LEhU(s, q4145);
                }
                if q4145 >= 0 {
                    q4145 = optional!(self, s, q4145, r_spaces);
                }
                if q4145 < 0 {
                    self.ast_restore(sv4146);
                }
                let a4143 = q4145;
                if a4143 < 0 {
                    self.ast_restore(sv4144);
                }
                t4113 = a4143;
            }
            if t4113 < 0 {
                let sv4173 = self.ast_checkpoint();
                let a4172 = self.r_zei_clause(s, q4103);
                if a4172 < 0 {
                    self.ast_restore(sv4173);
                }
                t4113 = a4172;
            }
            if t4113 < 0 {
                let sv4175 = self.ast_checkpoint();
                let a4174 = self.r_bu_clause(s, q4103);
                if a4174 < 0 {
                    self.ast_restore(sv4175);
                }
                t4113 = a4174;
            }
            if t4113 < 0 {
                let sv4177 = self.ast_checkpoint();
                let mut q4178: i32 = q4103;
                let sv4179 = self.ast_checkpoint();
                q4178 = self.not_ahead(s, q4178, Self::r_ZO);
                if q4178 >= 0 {
                    q4178 = self.not_ahead(s, q4178, Self::r_ZOI);
                }
                if q4178 >= 0 {
                    q4178 = self.not_ahead(s, q4178, Self::r_LOhU);
                }
                if q4178 >= 0 {
                    q4178 = self.r_any_word(s, q4178);
                }
                if q4178 < 0 {
                    self.ast_restore(sv4179);
                }
                let a4176 = q4178;
                if a4176 < 0 {
                    self.ast_restore(sv4177);
                }
                t4113 = a4176;
            }
            q4103 = t4113;
        }
        if q4103 < 0 {
            self.ast_restore(sv4104);
        }
        let res = q4103;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_faho_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 157);
        let mut r4193: i32 = pos;
        let sv4196 = self.ast_checkpoint();
        let mut q4197: i32 = r4193;
        let sv4198 = self.ast_checkpoint();
        q4197 = self.r_FAhO_clause(s, q4197);
        if q4197 >= 0 {
            let mut r4201: i32 = q4197;
            let sa4205 = self.ast_checkpoint();
            let mut k4202: i32 = 0;
            loop {
                let sv4204 = self.ast_checkpoint();
                let mut q4206: i32 = r4201;
                let sv4207 = self.ast_checkpoint();
                q4206 = self.not_ahead(s, q4206, Self::r_EOF);
                if q4206 >= 0 {
                    let t4212: i32 = if (q4206 as usize) < s.len() {
                        q4206 + 1
                    } else {
                        -1
                    };
                    q4206 = t4212;
                }
                if q4206 < 0 {
                    self.ast_restore(sv4207);
                }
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
        if q4197 < 0 {
            self.ast_restore(sv4198);
        }
        let n4195 = q4197;
        if n4195 < 0 {
            self.ast_restore(sv4196);
        }
        let res = if n4195 >= 0 { n4195 } else { r4193 };
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_lojban_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 194);
        let mut res: i32 = -1;
        let sv4214 = self.ast_checkpoint();
        let a4213 = self.r_CMEVLA(s, pos);
        if a4213 < 0 {
            self.ast_restore(sv4214);
        }
        res = a4213;
        if res < 0 {
            let sv4216 = self.ast_checkpoint();
            let a4215 = self.r_CMAVO(s, pos);
            if a4215 < 0 {
                self.ast_restore(sv4216);
            }
            res = a4215;
        }
        if res < 0 {
            let sv4218 = self.ast_checkpoint();
            let a4217 = self.r_BRIVLA(s, pos);
            if a4217 < 0 {
                self.ast_restore(sv4218);
            }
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
        let mut q4219: i32 = pos;
        let sv4220 = self.ast_checkpoint();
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
        if q4219 >= 0 {
            q4219 = optional!(self, s, q4219, r_spaces);
        }
        if q4219 < 0 {
            self.ast_restore(sv4220);
        }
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
        let mut q4227: i32 = pos;
        let sv4228 = self.ast_checkpoint();
        q4227 = self.r_pre_clause(s, q4227);
        if q4227 >= 0 {
            q4227 = self.r_CMEVLA(s, q4227);
        }
        if q4227 >= 0 {
            q4227 = self.r_post_clause(s, q4227);
        }
        if q4227 < 0 {
            self.ast_restore(sv4228);
        }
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
        let mut q4304: i32 = pos;
        let sv4305 = self.ast_checkpoint();
        q4304 = self.r_pre_clause(s, q4304);
        if q4304 >= 0 {
            let mut t4307: i32 = -1;
            let sv4309 = self.ast_checkpoint();
            let a4308 = self.r_zei_clause(s, q4304);
            if a4308 < 0 {
                self.ast_restore(sv4309);
            }
            t4307 = a4308;
            if t4307 < 0 {
                let sv4311 = self.ast_checkpoint();
                let a4310 = self.r_BRIVLA(s, q4304);
                if a4310 < 0 {
                    self.ast_restore(sv4311);
                }
                t4307 = a4310;
            }
            q4304 = t4307;
        }
        if q4304 >= 0 {
            q4304 = self.r_post_clause(s, q4304);
        }
        if q4304 < 0 {
            self.ast_restore(sv4305);
        }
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
            let mut q4318: i32 = r4313;
            let sv4319 = self.ast_checkpoint();
            q4318 = self.r_ZEI(s, q4318);
            if q4318 >= 0 {
                q4318 = optional!(self, s, q4318, r_spaces);
            }
            if q4318 >= 0 {
                let mut q4327: i32 = q4318;
                let sv4328 = self.ast_checkpoint();
                q4327 = self.not_ahead(s, q4327, Self::r_ZEI);
                if q4327 >= 0 {
                    q4327 = self.not_ahead(s, q4327, Self::r_BU);
                }
                if q4327 >= 0 {
                    q4327 = self.r_any_word(s, q4327);
                }
                if q4327 < 0 {
                    self.ast_restore(sv4328);
                }
                q4318 = q4327;
            }
            if q4318 < 0 {
                self.ast_restore(sv4319);
            }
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
            let mut q4343: i32 = r4338;
            let sv4344 = self.ast_checkpoint();
            q4343 = self.r_BU(s, q4343);
            if q4343 >= 0 {
                q4343 = optional!(self, s, q4343, r_spaces);
            }
            if q4343 < 0 {
                self.ast_restore(sv4344);
            }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(183, pos);
        }
        let mut q4351: i32 = pos;
        let sv4352 = self.ast_checkpoint();
        let mut q4354: i32 = q4351;
        let sv4355 = self.ast_checkpoint();
        q4354 = self.not_ahead(s, q4354, Self::r_ZEI);
        if q4354 >= 0 {
            q4354 = self.not_ahead(s, q4354, Self::r_BU);
        }
        if q4354 >= 0 {
            q4354 = self.r_any_word(s, q4354);
        }
        if q4354 < 0 {
            self.ast_restore(sv4355);
        }
        q4351 = q4354;
        if q4351 >= 0 {
            q4351 = optional!(self, s, q4351, r_bu_tail);
        }
        if q4351 >= 0 {
            q4351 = self.r_zei_tail(s, q4351);
        }
        if q4351 < 0 {
            self.ast_restore(sv4352);
        }
        let res = q4351;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(183, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        if a4371 < 0 {
            self.ast_restore(sv4372);
        }
        res = a4371;
        if res < 0 {
            let sv4374 = self.ast_checkpoint();
            let a4373 = self.r_lujvo(s, pos);
            if a4373 < 0 {
                self.ast_restore(sv4374);
            }
            res = a4373;
        }
        if res < 0 {
            let sv4376 = self.ast_checkpoint();
            let a4375 = self.r_fuhivla(s, pos);
            if a4375 < 0 {
                self.ast_restore(sv4376);
            }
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
        let mut q4377: i32 = pos;
        let sv4378 = self.ast_checkpoint();
        let mut t4379: i32 = -1;
        let sv4381 = self.ast_checkpoint();
        let mut q4382: i32 = q4377;
        let sv4383 = self.ast_checkpoint();
        q4382 = self.r_initial_pair(s, q4382);
        if q4382 >= 0 {
            q4382 = self.r_stressed_vowel(s, q4382);
        }
        if q4382 < 0 {
            self.ast_restore(sv4383);
        }
        let a4380 = q4382;
        if a4380 < 0 {
            self.ast_restore(sv4381);
        }
        t4379 = a4380;
        if t4379 < 0 {
            let sv4387 = self.ast_checkpoint();
            let mut q4388: i32 = q4377;
            let sv4389 = self.ast_checkpoint();
            q4388 = self.r_consonant(s, q4388);
            if q4388 >= 0 {
                q4388 = self.r_stressed_vowel(s, q4388);
            }
            if q4388 >= 0 {
                q4388 = self.r_consonant(s, q4388);
            }
            if q4388 < 0 {
                self.ast_restore(sv4389);
            }
            let a4386 = q4388;
            if a4386 < 0 {
                self.ast_restore(sv4387);
            }
            t4379 = a4386;
        }
        q4377 = t4379;
        if q4377 >= 0 {
            q4377 = self.and_ahead(s, q4377, Self::r_final_syllable);
        }
        if q4377 >= 0 {
            q4377 = self.r_consonant(s, q4377);
        }
        if q4377 >= 0 {
            q4377 = self.r_vowel(s, q4377);
        }
        if q4377 >= 0 {
            q4377 = self.and_ahead(s, q4377, Self::r_post_word);
        }
        if q4377 < 0 {
            self.ast_restore(sv4378);
        }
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
        let mut q4403: i32 = pos;
        let sv4404 = self.ast_checkpoint();
        q4403 = self.not_ahead(s, q4403, Self::r_gismu);
        if q4403 >= 0 {
            q4403 = self.not_ahead(s, q4403, Self::r_fuhivla);
        }
        if q4403 >= 0 {
            q4403 = self.not_ahead(s, q4403, Self::r_cmavo);
        }
        if q4403 >= 0 {
            (q4403, _) = self.repeat(s, q4403, Self::r_initial_rafsi);
        }
        if q4403 >= 0 {
            let mut t4423: i32 = -1;
            let sv4425 = self.ast_checkpoint();
            let a4424 = self.r_brivla_core(s, q4403);
            if a4424 < 0 {
                self.ast_restore(sv4425);
            }
            t4423 = a4424;
            if t4423 < 0 {
                let sv4427 = self.ast_checkpoint();
                let mut q4428: i32 = q4403;
                let sv4429 = self.ast_checkpoint();
                q4428 = self.r_stressed_brivla_rafsi(s, q4428);
                if q4428 >= 0 {
                    let mut t4431: i32 = -1;
                    let sv4433 = self.ast_checkpoint();
                    let a4432 = self.r_brivla_core(s, q4428);
                    if a4432 < 0 {
                        self.ast_restore(sv4433);
                    }
                    t4431 = a4432;
                    if t4431 < 0 {
                        let sv4435 = self.ast_checkpoint();
                        let a4434 = self.r_short_final_rafsi(s, q4428);
                        if a4434 < 0 {
                            self.ast_restore(sv4435);
                        }
                        t4431 = a4434;
                    }
                    q4428 = t4431;
                }
                if q4428 < 0 {
                    self.ast_restore(sv4429);
                }
                let a4426 = q4428;
                if a4426 < 0 {
                    self.ast_restore(sv4427);
                }
                t4423 = a4426;
            }
            q4403 = t4423;
        }
        if q4403 >= 0 {
            q4403 = self.and_ahead(s, q4403, Self::r_post_word);
        }
        if q4403 < 0 {
            self.ast_restore(sv4404);
        }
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
        let mut q4440: i32 = pos;
        let sv4441 = self.ast_checkpoint();
        q4440 = self.and_ahead(s, q4440, Self::r_has_cluster_in_5);
        if q4440 >= 0 {
            q4440 = self.r_fuhivla_head(s, q4440);
        }
        if q4440 >= 0 {
            q4440 = self.r_stressed_syllable(s, q4440);
        }
        if q4440 >= 0 {
            (q4440, _) = self.repeat(s, q4440, Self::r_consonantal_syllable);
        }
        if q4440 >= 0 {
            q4440 = self.r_final_syllable(s, q4440);
        }
        if q4440 >= 0 {
            q4440 = self.and_ahead(s, q4440, Self::r_post_word);
        }
        if q4440 < 0 {
            self.ast_restore(sv4441);
        }
        let res = q4440;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_fuhivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 165);
        let mut q4520: i32 = pos;
        let sv4521 = self.ast_checkpoint();
        q4520 = self.not_ahead(s, q4520, Self::r_rafsi_string);
        if q4520 >= 0 {
            q4520 = self.r_brivla_head(s, q4520);
        }
        if q4520 < 0 {
            self.ast_restore(sv4521);
        }
        let res = q4520;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_brivla_head(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 141);
        let mut q4527: i32 = pos;
        let sv4528 = self.ast_checkpoint();
        q4527 = self.not_ahead(s, q4527, Self::r_cmavo);
        if q4527 >= 0 {
            q4527 = self.not_ahead(s, q4527, Self::r_slinkuhi);
        }
        if q4527 >= 0 {
            q4527 = self.not_ahead(s, q4527, Self::r_h);
        }
        if q4527 >= 0 {
            q4527 = self.and_ahead(s, q4527, Self::r_onset);
        }
        if q4527 >= 0 {
            (q4527, _) = self.repeat(s, q4527, Self::r_unstressed_syllable);
        }
        if q4527 < 0 {
            self.ast_restore(sv4528);
        }
        let res = q4527;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_brivla_core(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 140);
        let mut res: i32 = -1;
        let sv4552 = self.ast_checkpoint();
        let a4551 = self.r_fuhivla(s, pos);
        if a4551 < 0 {
            self.ast_restore(sv4552);
        }
        res = a4551;
        if res < 0 {
            let sv4554 = self.ast_checkpoint();
            let a4553 = self.r_gismu(s, pos);
            if a4553 < 0 {
                self.ast_restore(sv4554);
            }
            res = a4553;
        }
        if res < 0 {
            let sv4556 = self.ast_checkpoint();
            let a4555 = self.r_CVV_final_rafsi(s, pos);
            if a4555 < 0 {
                self.ast_restore(sv4556);
            }
            res = a4555;
        }
        if res < 0 {
            let sv4558 = self.ast_checkpoint();
            let mut q4559: i32 = pos;
            let sv4560 = self.ast_checkpoint();
            q4559 = self.r_stressed_brivla_rafsi(s, q4559);
            if q4559 >= 0 {
                q4559 = self.r_short_final_rafsi(s, q4559);
            }
            if q4559 < 0 {
                self.ast_restore(sv4560);
            }
            let a4557 = q4559;
            if a4557 < 0 {
                self.ast_restore(sv4558);
            }
            res = a4557;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_slinkuhi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 238);
        let mut q4563: i32 = pos;
        let sv4564 = self.ast_checkpoint();
        q4563 = self.not_ahead(s, q4563, Self::r_rafsi_string);
        if q4563 >= 0 {
            q4563 = self.r_consonant(s, q4563);
        }
        if q4563 >= 0 {
            q4563 = self.r_rafsi_string(s, q4563);
        }
        if q4563 < 0 {
            self.ast_restore(sv4564);
        }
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
        let mut q4571: i32 = pos;
        let sv4572 = self.ast_checkpoint();
        let mut r4574: i32 = q4571;
        let sa4578 = self.ast_checkpoint();
        let mut k4575: i32 = 0;
        loop {
            let sv4577 = self.ast_checkpoint();
            let mut n4576: i32 = -1;
            let sv4580 = self.ast_checkpoint();
            let a4579 = self.r_y_rafsi(s, r4574);
            if a4579 < 0 {
                self.ast_restore(sv4580);
            }
            n4576 = a4579;
            if n4576 < 0 {
                let sv4582 = self.ast_checkpoint();
                let a4581 = self.r_y_less_rafsi(s, r4574);
                if a4581 < 0 {
                    self.ast_restore(sv4582);
                }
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
            if a4584 < 0 {
                self.ast_restore(sv4585);
            }
            t4583 = a4584;
            if t4583 < 0 {
                let sv4587 = self.ast_checkpoint();
                let a4586 = self.r_CVV_final_rafsi(s, q4571);
                if a4586 < 0 {
                    self.ast_restore(sv4587);
                }
                t4583 = a4586;
            }
            if t4583 < 0 {
                let sv4589 = self.ast_checkpoint();
                let mut q4590: i32 = q4571;
                let sv4591 = self.ast_checkpoint();
                q4590 = self.r_stressed_brivla_rafsi(s, q4590);
                if q4590 >= 0 {
                    let mut t4593: i32 = -1;
                    let sv4595 = self.ast_checkpoint();
                    let a4594 = self.r_gismu(s, q4590);
                    if a4594 < 0 {
                        self.ast_restore(sv4595);
                    }
                    t4593 = a4594;
                    if t4593 < 0 {
                        let sv4597 = self.ast_checkpoint();
                        let a4596 = self.r_CVV_final_rafsi(s, q4590);
                        if a4596 < 0 {
                            self.ast_restore(sv4597);
                        }
                        t4593 = a4596;
                    }
                    if t4593 < 0 {
                        let sv4599 = self.ast_checkpoint();
                        let a4598 = self.r_short_final_rafsi(s, q4590);
                        if a4598 < 0 {
                            self.ast_restore(sv4599);
                        }
                        t4593 = a4598;
                    }
                    q4590 = t4593;
                }
                if q4590 < 0 {
                    self.ast_restore(sv4591);
                }
                let a4588 = q4590;
                if a4588 < 0 {
                    self.ast_restore(sv4589);
                }
                t4583 = a4588;
            }
            if t4583 < 0 {
                let sv4601 = self.ast_checkpoint();
                let a4600 = self.r_short_final_rafsi(s, q4571);
                if a4600 < 0 {
                    self.ast_restore(sv4601);
                }
                t4583 = a4600;
            }
            q4571 = t4583;
        }
        if q4571 >= 0 {
            q4571 = self.and_ahead(s, q4571, Self::r_post_word);
        }
        if q4571 < 0 {
            self.ast_restore(sv4572);
        }
        let res = q4571;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_brivla_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 253);
        let mut res: i32 = -1;
        let sv4607 = self.ast_checkpoint();
        let a4606 = self.r_stressed_y_rafsi(s, pos);
        if a4606 < 0 {
            self.ast_restore(sv4607);
        }
        res = a4606;
        if res < 0 {
            let sv4609 = self.ast_checkpoint();
            let a4608 = self.r_stressed_y_less_rafsi(s, pos);
            if a4608 < 0 {
                self.ast_restore(sv4609);
            }
            res = a4608;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_y_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 259);
        let mut q4610: i32 = pos;
        let sv4611 = self.ast_checkpoint();
        let mut t4612: i32 = -1;
        let sv4614 = self.ast_checkpoint();
        let a4613 = self.r_stressed_long_rafsi(s, q4610);
        if a4613 < 0 {
            self.ast_restore(sv4614);
        }
        t4612 = a4613;
        if t4612 < 0 {
            let sv4616 = self.ast_checkpoint();
            let a4615 = self.r_stressed_CVC_rafsi(s, q4610);
            if a4615 < 0 {
                self.ast_restore(sv4616);
            }
            t4612 = a4615;
        }
        q4610 = t4612;
        if q4610 >= 0 {
            q4610 = self.r_y(s, q4610);
        }
        if q4610 < 0 {
            self.ast_restore(sv4611);
        }
        let res = q4610;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_y_less_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 258);
        let mut res: i32 = -1;
        let sv4619 = self.ast_checkpoint();
        let mut q4620: i32 = pos;
        let sv4621 = self.ast_checkpoint();
        q4620 = self.r_stressed_CVC_rafsi(s, q4620);
        if q4620 >= 0 {
            q4620 = self.not_ahead(s, q4620, Self::r_y);
        }
        if q4620 < 0 {
            self.ast_restore(sv4621);
        }
        let a4618 = q4620;
        if a4618 < 0 {
            self.ast_restore(sv4619);
        }
        res = a4618;
        if res < 0 {
            let sv4628 = self.ast_checkpoint();
            let a4627 = self.r_stressed_CCV_rafsi(s, pos);
            if a4627 < 0 {
                self.ast_restore(sv4628);
            }
            res = a4627;
        }
        if res < 0 {
            let sv4630 = self.ast_checkpoint();
            let a4629 = self.r_stressed_CVV_rafsi(s, pos);
            if a4629 < 0 {
                self.ast_restore(sv4630);
            }
            res = a4629;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_long_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 255);
        let mut res: i32 = -1;
        let sv4632 = self.ast_checkpoint();
        let mut q4633: i32 = pos;
        let sv4634 = self.ast_checkpoint();
        q4633 = self.r_initial_pair(s, q4633);
        if q4633 >= 0 {
            q4633 = self.r_stressed_vowel(s, q4633);
        }
        if q4633 >= 0 {
            q4633 = self.r_consonant(s, q4633);
        }
        if q4633 < 0 {
            self.ast_restore(sv4634);
        }
        let a4631 = q4633;
        if a4631 < 0 {
            self.ast_restore(sv4632);
        }
        res = a4631;
        if res < 0 {
            let sv4639 = self.ast_checkpoint();
            let mut q4640: i32 = pos;
            let sv4641 = self.ast_checkpoint();
            q4640 = self.r_consonant(s, q4640);
            if q4640 >= 0 {
                q4640 = self.r_stressed_vowel(s, q4640);
            }
            if q4640 >= 0 {
                q4640 = self.r_consonant(s, q4640);
            }
            if q4640 >= 0 {
                q4640 = self.r_consonant(s, q4640);
            }
            if q4640 < 0 {
                self.ast_restore(sv4641);
            }
            let a4638 = q4640;
            if a4638 < 0 {
                self.ast_restore(sv4639);
            }
            res = a4638;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_CVC_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 251);
        let mut q4646: i32 = pos;
        let sv4647 = self.ast_checkpoint();
        q4646 = self.r_consonant(s, q4646);
        if q4646 >= 0 {
            q4646 = self.r_stressed_vowel(s, q4646);
        }
        if q4646 >= 0 {
            q4646 = self.r_consonant(s, q4646);
        }
        if q4646 < 0 {
            self.ast_restore(sv4647);
        }
        let res = q4646;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_CCV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 250);
        let mut q4651: i32 = pos;
        let sv4652 = self.ast_checkpoint();
        q4651 = self.r_initial_pair(s, q4651);
        if q4651 >= 0 {
            q4651 = self.r_stressed_vowel(s, q4651);
        }
        if q4651 < 0 {
            self.ast_restore(sv4652);
        }
        let res = q4651;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_CVV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 252);
        let mut q4655: i32 = pos;
        let sv4656 = self.ast_checkpoint();
        q4655 = self.r_consonant(s, q4655);
        if q4655 >= 0 {
            let mut t4658: i32 = -1;
            let sv4660 = self.ast_checkpoint();
            let mut q4661: i32 = q4655;
            let sv4662 = self.ast_checkpoint();
            q4661 = self.r_unstressed_vowel(s, q4661);
            if q4661 >= 0 {
                q4661 = self.r_h(s, q4661);
            }
            if q4661 >= 0 {
                q4661 = self.r_stressed_vowel(s, q4661);
            }
            if q4661 < 0 {
                self.ast_restore(sv4662);
            }
            let a4659 = q4661;
            if a4659 < 0 {
                self.ast_restore(sv4660);
            }
            t4658 = a4659;
            if t4658 < 0 {
                let sv4667 = self.ast_checkpoint();
                let a4666 = self.r_stressed_diphthong(s, q4655);
                if a4666 < 0 {
                    self.ast_restore(sv4667);
                }
                t4658 = a4666;
            }
            q4655 = t4658;
        }
        if q4655 >= 0 {
            q4655 = optional!(self, s, q4655, r_r_hyphen);
        }
        if q4655 < 0 {
            self.ast_restore(sv4656);
        }
        let res = q4655;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_y_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 297);
        let mut q4673: i32 = pos;
        let sv4674 = self.ast_checkpoint();
        let mut t4675: i32 = -1;
        let sv4677 = self.ast_checkpoint();
        let a4676 = self.r_long_rafsi(s, q4673);
        if a4676 < 0 {
            self.ast_restore(sv4677);
        }
        t4675 = a4676;
        if t4675 < 0 {
            let sv4679 = self.ast_checkpoint();
            let a4678 = self.r_CVC_rafsi(s, q4673);
            if a4678 < 0 {
                self.ast_restore(sv4679);
            }
            t4675 = a4678;
        }
        q4673 = t4675;
        if q4673 >= 0 {
            q4673 = self.r_y(s, q4673);
        }
        if q4673 >= 0 {
            q4673 = optional!(self, s, q4673, r_h);
        }
        if q4673 < 0 {
            self.ast_restore(sv4674);
        }
        let res = q4673;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_y_less_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 295);
        let mut q4686: i32 = pos;
        let sv4687 = self.ast_checkpoint();
        q4686 = self.not_ahead(s, q4686, Self::r_y_rafsi);
        if q4686 >= 0 {
            q4686 = self.not_ahead(s, q4686, Self::r_stressed_y_rafsi);
        }
        if q4686 >= 0 {
            q4686 = self.not_ahead(s, q4686, Self::r_stressed_y_less_rafsi);
        }
        if q4686 >= 0 {
            let mut t4700: i32 = -1;
            let sv4702 = self.ast_checkpoint();
            let a4701 = self.r_CVC_rafsi(s, q4686);
            if a4701 < 0 {
                self.ast_restore(sv4702);
            }
            t4700 = a4701;
            if t4700 < 0 {
                let sv4704 = self.ast_checkpoint();
                let a4703 = self.r_CCV_rafsi(s, q4686);
                if a4703 < 0 {
                    self.ast_restore(sv4704);
                }
                t4700 = a4703;
            }
            if t4700 < 0 {
                let sv4706 = self.ast_checkpoint();
                let a4705 = self.r_CVV_rafsi(s, q4686);
                if a4705 < 0 {
                    self.ast_restore(sv4706);
                }
                t4700 = a4705;
            }
            q4686 = t4700;
        }
        if q4686 < 0 {
            self.ast_restore(sv4687);
        }
        let res = q4686;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_long_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 195);
        let mut res: i32 = -1;
        let sv4708 = self.ast_checkpoint();
        let mut q4709: i32 = pos;
        let sv4710 = self.ast_checkpoint();
        q4709 = self.r_initial_pair(s, q4709);
        if q4709 >= 0 {
            q4709 = self.r_unstressed_vowel(s, q4709);
        }
        if q4709 >= 0 {
            q4709 = self.r_consonant(s, q4709);
        }
        if q4709 < 0 {
            self.ast_restore(sv4710);
        }
        let a4707 = q4709;
        if a4707 < 0 {
            self.ast_restore(sv4708);
        }
        res = a4707;
        if res < 0 {
            let sv4715 = self.ast_checkpoint();
            let mut q4716: i32 = pos;
            let sv4717 = self.ast_checkpoint();
            q4716 = self.r_consonant(s, q4716);
            if q4716 >= 0 {
                q4716 = self.r_unstressed_vowel(s, q4716);
            }
            if q4716 >= 0 {
                q4716 = self.r_consonant(s, q4716);
            }
            if q4716 >= 0 {
                q4716 = self.r_consonant(s, q4716);
            }
            if q4716 < 0 {
                self.ast_restore(sv4717);
            }
            let a4714 = q4716;
            if a4714 < 0 {
                self.ast_restore(sv4715);
            }
            res = a4714;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CVC_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 28);
        let mut q4722: i32 = pos;
        let sv4723 = self.ast_checkpoint();
        q4722 = self.r_consonant(s, q4722);
        if q4722 >= 0 {
            q4722 = self.r_unstressed_vowel(s, q4722);
        }
        if q4722 >= 0 {
            q4722 = self.r_consonant(s, q4722);
        }
        if q4722 < 0 {
            self.ast_restore(sv4723);
        }
        let res = q4722;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CCV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 17);
        let mut q4727: i32 = pos;
        let sv4728 = self.ast_checkpoint();
        q4727 = self.r_initial_pair(s, q4727);
        if q4727 >= 0 {
            q4727 = self.r_unstressed_vowel(s, q4727);
        }
        if q4727 < 0 {
            self.ast_restore(sv4728);
        }
        let res = q4727;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CVV_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 31);
        let mut q4731: i32 = pos;
        let sv4732 = self.ast_checkpoint();
        q4731 = self.r_consonant(s, q4731);
        if q4731 >= 0 {
            let mut t4734: i32 = -1;
            let sv4736 = self.ast_checkpoint();
            let mut q4737: i32 = q4731;
            let sv4738 = self.ast_checkpoint();
            q4737 = self.r_unstressed_vowel(s, q4737);
            if q4737 >= 0 {
                q4737 = self.r_h(s, q4737);
            }
            if q4737 >= 0 {
                q4737 = self.r_unstressed_vowel(s, q4737);
            }
            if q4737 < 0 {
                self.ast_restore(sv4738);
            }
            let a4735 = q4737;
            if a4735 < 0 {
                self.ast_restore(sv4736);
            }
            t4734 = a4735;
            if t4734 < 0 {
                let sv4743 = self.ast_checkpoint();
                let a4742 = self.r_unstressed_diphthong(s, q4731);
                if a4742 < 0 {
                    self.ast_restore(sv4743);
                }
                t4734 = a4742;
            }
            q4731 = t4734;
        }
        if q4731 >= 0 {
            q4731 = optional!(self, s, q4731, r_r_hyphen);
        }
        if q4731 < 0 {
            self.ast_restore(sv4732);
        }
        let res = q4731;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_CVV_final_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 30);
        let mut q4749: i32 = pos;
        let sv4750 = self.ast_checkpoint();
        q4749 = self.r_consonant(s, q4749);
        if q4749 >= 0 {
            let mut t4752: i32 = -1;
            let sv4754 = self.ast_checkpoint();
            let mut q4755: i32 = q4749;
            let sv4756 = self.ast_checkpoint();
            q4755 = self.r_stressed_vowel(s, q4755);
            if q4755 >= 0 {
                q4755 = self.r_h(s, q4755);
            }
            if q4755 >= 0 {
                q4755 = self.r_unstressed_vowel(s, q4755);
            }
            if q4755 < 0 {
                self.ast_restore(sv4756);
            }
            let a4753 = q4755;
            if a4753 < 0 {
                self.ast_restore(sv4754);
            }
            t4752 = a4753;
            if t4752 < 0 {
                let sv4761 = self.ast_checkpoint();
                let a4760 = self.r_stressed_diphthong(s, q4749);
                if a4760 < 0 {
                    self.ast_restore(sv4761);
                }
                t4752 = a4760;
            }
            q4749 = t4752;
        }
        if q4749 >= 0 {
            q4749 = self.and_ahead(s, q4749, Self::r_post_word);
        }
        if q4749 < 0 {
            self.ast_restore(sv4750);
        }
        let res = q4749;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_r_hyphen(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 219);
        let mut res: i32 = -1;
        let sv4767 = self.ast_checkpoint();
        let mut q4768: i32 = pos;
        let sv4769 = self.ast_checkpoint();
        let t4770: i32 = if (q4768 as usize) < s.len() && (s[q4768 as usize] | 32) == 114 {
            q4768 + 1
        } else {
            -1
        };
        q4768 = t4770;
        if q4768 >= 0 {
            let sv4773 = self.ast_checkpoint();
            let sm4774 = self.ast_mode;
            self.ast_mode = false;
            let l4772: i32 = if (q4768 as usize) < s.len() && (s[q4768 as usize] | 32) == 114 {
                q4768 + 1
            } else {
                -1
            };
            self.ast_mode = sm4774;
            self.ast_restore(sv4773);
            q4768 = if l4772 < 0 { q4768 } else { -1 };
        }
        if q4768 >= 0 {
            q4768 = self.and_ahead(s, q4768, Self::r_consonant);
        }
        if q4768 < 0 {
            self.ast_restore(sv4769);
        }
        let a4766 = q4768;
        if a4766 < 0 {
            self.ast_restore(sv4767);
        }
        res = a4766;
        if res < 0 {
            let sv4780 = self.ast_checkpoint();
            let mut q4781: i32 = pos;
            let sv4782 = self.ast_checkpoint();
            let t4783: i32 = if (q4781 as usize) < s.len() && (s[q4781 as usize] | 32) == 110 {
                q4781 + 1
            } else {
                -1
            };
            q4781 = t4783;
            if q4781 >= 0 {
                let sv4786 = self.ast_checkpoint();
                let sm4787 = self.ast_mode;
                self.ast_mode = false;
                let l4785: i32 = if (q4781 as usize) < s.len() && (s[q4781 as usize] | 32) == 114 {
                    q4781 + 1
                } else {
                    -1
                };
                self.ast_mode = sm4787;
                self.ast_restore(sv4786);
                q4781 = if l4785 >= 0 { q4781 } else { -1 };
            }
            if q4781 < 0 {
                self.ast_restore(sv4782);
            }
            let a4779 = q4781;
            if a4779 < 0 {
                self.ast_restore(sv4780);
            }
            res = a4779;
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
        let sv4857 = self.ast_checkpoint();
        let mut q4858: i32 = pos;
        let sv4859 = self.ast_checkpoint();
        q4858 = self.r_CVC_rafsi(s, q4858);
        if q4858 >= 0 {
            q4858 = self.r_y(s, q4858);
        }
        if q4858 >= 0 {
            q4858 = optional!(self, s, q4858, r_h);
        }
        if q4858 >= 0 {
            (q4858, _) = self.repeat(s, q4858, Self::r_initial_rafsi);
        }
        if q4858 >= 0 {
            q4858 = self.r_brivla_core(s, q4858);
        }
        if q4858 < 0 {
            self.ast_restore(sv4859);
        }
        let a4856 = q4858;
        if a4856 < 0 {
            self.ast_restore(sv4857);
        }
        res = a4856;
        if res < 0 {
            let sv4875 = self.ast_checkpoint();
            let mut q4876: i32 = pos;
            let sv4877 = self.ast_checkpoint();
            q4876 = self.r_stressed_CVC_rafsi(s, q4876);
            if q4876 >= 0 {
                q4876 = self.r_y(s, q4876);
            }
            if q4876 >= 0 {
                q4876 = self.r_short_final_rafsi(s, q4876);
            }
            if q4876 < 0 {
                self.ast_restore(sv4877);
            }
            let a4874 = q4876;
            if a4874 < 0 {
                self.ast_restore(sv4875);
            }
            res = a4874;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_initial_rafsi(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 179);
        let mut res: i32 = -1;
        let sv4882 = self.ast_checkpoint();
        let a4881 = self.r_y_rafsi(s, pos);
        if a4881 < 0 {
            self.ast_restore(sv4882);
        }
        res = a4881;
        if res < 0 {
            let sv4884 = self.ast_checkpoint();
            let mut q4885: i32 = pos;
            let sv4886 = self.ast_checkpoint();
            q4885 = self.not_ahead(s, q4885, Self::r_any_fuhivla_head);
            if q4885 >= 0 {
                q4885 = self.r_y_less_rafsi(s, q4885);
            }
            if q4885 < 0 {
                self.ast_restore(sv4886);
            }
            let a4883 = q4885;
            if a4883 < 0 {
                self.ast_restore(sv4884);
            }
            res = a4883;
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
        let mut q4892: i32 = pos;
        let sv4893 = self.ast_checkpoint();
        q4892 = self.and_ahead(s, q4892, Self::r_final_syllable);
        if q4892 >= 0 {
            let mut t4898: i32 = -1;
            let sv4900 = self.ast_checkpoint();
            let mut q4901: i32 = q4892;
            let sv4902 = self.ast_checkpoint();
            q4901 = self.r_consonant(s, q4901);
            if q4901 >= 0 {
                q4901 = self.r_falling_diphthong(s, q4901);
            }
            if q4901 < 0 {
                self.ast_restore(sv4902);
            }
            let a4899 = q4901;
            if a4899 < 0 {
                self.ast_restore(sv4900);
            }
            t4898 = a4899;
            if t4898 < 0 {
                let sv4906 = self.ast_checkpoint();
                let mut q4907: i32 = q4892;
                let sv4908 = self.ast_checkpoint();
                q4907 = self.r_initial_pair(s, q4907);
                if q4907 >= 0 {
                    q4907 = self.r_vowel(s, q4907);
                }
                if q4907 < 0 {
                    self.ast_restore(sv4908);
                }
                let a4905 = q4907;
                if a4905 < 0 {
                    self.ast_restore(sv4906);
                }
                t4898 = a4905;
            }
            q4892 = t4898;
        }
        if q4892 >= 0 {
            q4892 = self.and_ahead(s, q4892, Self::r_post_word);
        }
        if q4892 < 0 {
            self.ast_restore(sv4893);
        }
        let res = q4892;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_final_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 159);
        let mut q4915: i32 = pos;
        let sv4916 = self.ast_checkpoint();
        q4915 = self.r_onset(s, q4915);
        if q4915 >= 0 {
            q4915 = self.not_ahead(s, q4915, Self::r_y);
        }
        if q4915 >= 0 {
            q4915 = self.not_ahead(s, q4915, Self::r_stressed);
        }
        if q4915 >= 0 {
            q4915 = self.r_nucleus(s, q4915);
        }
        if q4915 >= 0 {
            q4915 = self.not_ahead(s, q4915, Self::r_cmevla);
        }
        if q4915 >= 0 {
            q4915 = self.and_ahead(s, q4915, Self::r_post_word);
        }
        if q4915 < 0 {
            self.ast_restore(sv4916);
        }
        let res = q4915;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 256);
        let mut res: i32 = -1;
        let sv4936 = self.ast_checkpoint();
        let mut q4937: i32 = pos;
        let sv4938 = self.ast_checkpoint();
        q4937 = self.and_ahead(s, q4937, Self::r_stressed);
        if q4937 >= 0 {
            q4937 = self.r_syllable(s, q4937);
        }
        if q4937 < 0 {
            self.ast_restore(sv4938);
        }
        let a4935 = q4937;
        if a4935 < 0 {
            self.ast_restore(sv4936);
        }
        res = a4935;
        if res < 0 {
            let sv4945 = self.ast_checkpoint();
            let mut q4946: i32 = pos;
            let sv4947 = self.ast_checkpoint();
            q4946 = self.r_syllable(s, q4946);
            if q4946 >= 0 {
                q4946 = self.and_ahead(s, q4946, Self::r_stress);
            }
            if q4946 < 0 {
                self.ast_restore(sv4947);
            }
            let a4944 = q4946;
            if a4944 < 0 {
                self.ast_restore(sv4945);
            }
            res = a4944;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 254);
        let mut res: i32 = -1;
        let sv4954 = self.ast_checkpoint();
        let mut q4955: i32 = pos;
        let sv4956 = self.ast_checkpoint();
        q4955 = self.and_ahead(s, q4955, Self::r_stressed);
        if q4955 >= 0 {
            q4955 = self.r_falling_diphthong(s, q4955);
        }
        if q4955 < 0 {
            self.ast_restore(sv4956);
        }
        let a4953 = q4955;
        if a4953 < 0 {
            self.ast_restore(sv4954);
        }
        res = a4953;
        if res < 0 {
            let sv4963 = self.ast_checkpoint();
            let mut q4964: i32 = pos;
            let sv4965 = self.ast_checkpoint();
            q4964 = self.r_falling_diphthong(s, q4964);
            if q4964 >= 0 {
                q4964 = self.and_ahead(s, q4964, Self::r_stress);
            }
            if q4964 < 0 {
                self.ast_restore(sv4965);
            }
            let a4962 = q4964;
            if a4962 < 0 {
                self.ast_restore(sv4963);
            }
            res = a4962;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stressed_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 257);
        let mut res: i32 = -1;
        let sv4972 = self.ast_checkpoint();
        let mut q4973: i32 = pos;
        let sv4974 = self.ast_checkpoint();
        q4973 = self.and_ahead(s, q4973, Self::r_stressed);
        if q4973 >= 0 {
            q4973 = self.r_vowel(s, q4973);
        }
        if q4973 < 0 {
            self.ast_restore(sv4974);
        }
        let a4971 = q4973;
        if a4971 < 0 {
            self.ast_restore(sv4972);
        }
        res = a4971;
        if res < 0 {
            let sv4981 = self.ast_checkpoint();
            let mut q4982: i32 = pos;
            let sv4983 = self.ast_checkpoint();
            q4982 = self.r_vowel(s, q4982);
            if q4982 >= 0 {
                q4982 = self.and_ahead(s, q4982, Self::r_stress);
            }
            if q4982 < 0 {
                self.ast_restore(sv4983);
            }
            let a4980 = q4982;
            if a4980 < 0 {
                self.ast_restore(sv4981);
            }
            res = a4980;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_unstressed_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 290);
        let mut res: i32 = -1;
        let sv4990 = self.ast_checkpoint();
        let mut q4991: i32 = pos;
        let sv4992 = self.ast_checkpoint();
        q4991 = self.r_onset(s, q4991);
        if q4991 >= 0 {
            q4991 = self.not_ahead(s, q4991, Self::r_y);
        }
        if q4991 >= 0 {
            q4991 = self.not_ahead(s, q4991, Self::r_stressed);
        }
        if q4991 >= 0 {
            q4991 = self.r_nucleus(s, q4991);
        }
        if q4991 >= 0 {
            q4991 = self.not_ahead(s, q4991, Self::r_stress);
        }
        if q4991 >= 0 {
            q4991 = optional!(self, s, q4991, r_coda);
        }
        if q4991 < 0 {
            self.ast_restore(sv4992);
        }
        let a4989 = q4991;
        if a4989 < 0 {
            self.ast_restore(sv4990);
        }
        res = a4989;
        if res < 0 {
            let sv5013 = self.ast_checkpoint();
            let a5012 = self.r_consonantal_syllable(s, pos);
            if a5012 < 0 {
                self.ast_restore(sv5013);
            }
            res = a5012;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_unstressed_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 289);
        let mut q5014: i32 = pos;
        let sv5015 = self.ast_checkpoint();
        q5014 = self.not_ahead(s, q5014, Self::r_stressed);
        if q5014 >= 0 {
            q5014 = self.r_falling_diphthong(s, q5014);
        }
        if q5014 >= 0 {
            q5014 = self.not_ahead(s, q5014, Self::r_stress);
        }
        if q5014 < 0 {
            self.ast_restore(sv5015);
        }
        let res = q5014;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_unstressed_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 291);
        let mut q5025: i32 = pos;
        let sv5026 = self.ast_checkpoint();
        q5025 = self.not_ahead(s, q5025, Self::r_stressed);
        if q5025 >= 0 {
            q5025 = self.r_vowel(s, q5025);
        }
        if q5025 >= 0 {
            q5025 = self.not_ahead(s, q5025, Self::r_stress);
        }
        if q5025 < 0 {
            self.ast_restore(sv5026);
        }
        let res = q5025;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_stress(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 249);
        let mut q5036: i32 = pos;
        let sv5037 = self.ast_checkpoint();
        let mut r5039: i32 = q5036;
        let sa5043 = self.ast_checkpoint();
        let mut k5040: i32 = 0;
        loop {
            let sv5042 = self.ast_checkpoint();
            let mut q5044: i32 = r5039;
            let sv5045 = self.ast_checkpoint();
            q5044 = self.not_ahead(s, q5044, Self::r_syllable);
            if q5044 >= 0 {
                let mut t5050: i32 = -1;
                let sv5052 = self.ast_checkpoint();
                let a5051 = self.r_consonant(s, q5044);
                if a5051 < 0 {
                    self.ast_restore(sv5052);
                }
                t5050 = a5051;
                if t5050 < 0 {
                    let sv5054 = self.ast_checkpoint();
                    let a5053 = self.r_glide(s, q5044);
                    if a5053 < 0 {
                        self.ast_restore(sv5054);
                    }
                    t5050 = a5053;
                }
                q5044 = t5050;
            }
            if q5044 < 0 {
                self.ast_restore(sv5045);
            }
            let n5041 = q5044;
            if n5041 < 0 || n5041 == r5039 {
                self.ast_restore(sv5042);
                break;
            }
            r5039 = n5041;
            k5040 += 1;
        }
        q5036 = r5039;
        if q5036 >= 0 {
            q5036 = optional!(self, s, q5036, r_y);
        }
        if q5036 >= 0 {
            q5036 = self.r_syllable(s, q5036);
        }
        if q5036 >= 0 {
            q5036 = self.r_pause(s, q5036);
        }
        if q5036 < 0 {
            self.ast_restore(sv5037);
        }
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
        let sv5063 = self.ast_checkpoint();
        let mut q5064: i32 = pos;
        let sv5065 = self.ast_checkpoint();
        q5064 = optional!(self, s, q5064, r_onset);
        if q5064 >= 0 {
            q5064 = self.r_nucleus(s, q5064);
        }
        if q5064 >= 0 {
            q5064 = optional!(self, s, q5064, r_coda);
        }
        if q5064 < 0 {
            self.ast_restore(sv5065);
        }
        let a5062 = q5064;
        if a5062 < 0 {
            self.ast_restore(sv5063);
        }
        res = a5062;
        if res < 0 {
            let sv5078 = self.ast_checkpoint();
            let a5077 = self.r_consonantal_syllable(s, pos);
            if a5077 < 0 {
                self.ast_restore(sv5078);
            }
            res = a5077;
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 271);
        let mut q5079: i32 = pos;
        let sv5080 = self.ast_checkpoint();
        q5079 = self.r_onset(s, q5079);
        if q5079 >= 0 {
            q5079 = self.not_ahead(s, q5079, Self::r_y);
        }
        if q5079 >= 0 {
            q5079 = self.r_nucleus(s, q5079);
        }
        if q5079 >= 0 {
            q5079 = optional!(self, s, q5079, r_coda);
        }
        if q5079 < 0 {
            self.ast_restore(sv5080);
        }
        let res = q5079;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_consonantal_syllable(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 153);
        let mut q5092: i32 = pos;
        let sv5093 = self.ast_checkpoint();
        q5092 = self.r_consonant(s, q5092);
        if q5092 >= 0 {
            q5092 = self.and_ahead(s, q5092, Self::r_syllabic);
        }
        if q5092 >= 0 {
            q5092 = self.r_coda(s, q5092);
        }
        if q5092 < 0 {
            self.ast_restore(sv5093);
        }
        let res = q5092;
        self.memo_finish(memo_idx, memo_key, res)
    }
    pub(crate) fn r_coda(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 151);
        let mut res: i32 = -1;
        let sv5101 = self.ast_checkpoint();
        let mut q5102: i32 = pos;
        let sv5103 = self.ast_checkpoint();
        q5102 = self.not_ahead(s, q5102, Self::r_any_syllable);
        if q5102 >= 0 {
            q5102 = self.r_consonant(s, q5102);
        }
        if q5102 >= 0 {
            q5102 = self.and_ahead(s, q5102, Self::r_any_syllable);
        }
        if q5102 < 0 {
            self.ast_restore(sv5103);
        }
        let a5100 = q5102;
        if a5100 < 0 {
            self.ast_restore(sv5101);
        }
        res = a5100;
        if res < 0 {
            let sv5114 = self.ast_checkpoint();
            let mut q5115: i32 = pos;
            let sv5116 = self.ast_checkpoint();
            q5115 = optional!(self, s, q5115, r_syllabic);
            if q5115 >= 0 {
                q5115 = optional!(self, s, q5115, r_consonant);
            }
            if q5115 >= 0 {
                q5115 = self.and_ahead(s, q5115, Self::r_pause);
            }
            if q5115 < 0 {
                self.ast_restore(sv5116);
            }
            let a5113 = q5115;
            if a5113 < 0 {
                self.ast_restore(sv5114);
            }
            res = a5113;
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
            if a5968 < 0 {
                self.ast_restore(sv5969);
            }
            n5965 = a5968;
            if n5965 < 0 {
                let sv5971 = self.ast_checkpoint();
                let a5970 = self.r_Y_clause(s, r5963);
                if a5970 < 0 {
                    self.ast_restore(sv5971);
                }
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
        let mut q5985: i32 = pos;
        let sv5986 = self.ast_checkpoint();
        q5985 = self.r_BAhE(s, q5985);
        if q5985 >= 0 {
            q5985 = self.r_post_clause(s, q5985);
        }
        if q5985 < 0 {
            self.ast_restore(sv5986);
        }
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
        let mut q6029: i32 = pos;
        let sv6030 = self.ast_checkpoint();
        q6029 = self.r_pre_clause(s, q6029);
        if q6029 >= 0 {
            let mut t6032: i32 = -1;
            let sv6034 = self.ast_checkpoint();
            let a6033 = self.r_bu_clause(s, q6029);
            if a6033 < 0 {
                self.ast_restore(sv6034);
            }
            t6032 = a6033;
            if t6032 < 0 {
                let sv6036 = self.ast_checkpoint();
                let a6035 = self.r_BY(s, q6029);
                if a6035 < 0 {
                    self.ast_restore(sv6036);
                }
                t6032 = a6035;
            }
            if t6032 < 0 {
                let sv6038 = self.ast_checkpoint();
                let a6037 = self.r_ybu(s, q6029);
                if a6037 < 0 {
                    self.ast_restore(sv6038);
                }
                t6032 = a6037;
            }
            q6029 = t6032;
        }
        if q6029 >= 0 {
            q6029 = self.r_post_clause(s, q6029);
        }
        if q6029 < 0 {
            self.ast_restore(sv6030);
        }
        let res = q6029;
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(never)]
    pub(crate) fn r_bu_clause_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup!(self, pos, 142);
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(128, pos);
        }
        let mut q6040: i32 = pos;
        let sv6041 = self.ast_checkpoint();
        let mut q6043: i32 = q6040;
        let sv6044 = self.ast_checkpoint();
        q6043 = self.not_ahead(s, q6043, Self::r_ZEI);
        if q6043 >= 0 {
            q6043 = self.not_ahead(s, q6043, Self::r_BU);
        }
        if q6043 >= 0 {
            q6043 = self.r_any_word(s, q6043);
        }
        if q6043 < 0 {
            self.ast_restore(sv6044);
        }
        q6040 = q6043;
        if q6040 >= 0 {
            q6040 = optional!(self, s, q6040, r_zei_tail);
        }
        if q6040 >= 0 {
            q6040 = self.r_bu_tail(s, q6040);
        }
        if q6040 < 0 {
            self.ast_restore(sv6041);
        }
        let res = q6040;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(128, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let mut q6155: i32 = pos;
        let sv6156 = self.ast_checkpoint();
        q6155 = self.r_pre_clause(s, q6155);
        if q6155 >= 0 {
            q6155 = self.r_FUhE(s, q6155);
        }
        if q6155 >= 0 {
            q6155 = optional!(self, s, q6155, r_spaces);
        }
        if q6155 < 0 {
            self.ast_restore(sv6156);
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(64, pos);
        }
        let mut q6314: i32 = pos;
        let sv6315 = self.ast_checkpoint();
        q6314 = self.r_pre_clause(s, q6314);
        if q6314 >= 0 {
            q6314 = self.r_LOhU(s, q6314);
        }
        if q6314 >= 0 {
            q6314 = optional!(self, s, q6314, r_spaces);
        }
        if q6314 >= 0 {
            let mut r6324: i32 = q6314;
            let sa6328 = self.ast_checkpoint();
            let mut k6325: i32 = 0;
            loop {
                let sv6327 = self.ast_checkpoint();
                let mut q6329: i32 = r6324;
                let sv6330 = self.ast_checkpoint();
                q6329 = self.not_ahead(s, q6329, Self::r_LEhU);
                if q6329 >= 0 {
                    q6329 = self.r_any_word(s, q6329);
                }
                if q6329 < 0 {
                    self.ast_restore(sv6330);
                }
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
        if q6314 >= 0 {
            q6314 = self.r_LEhU_clause(s, q6314);
        }
        if q6314 >= 0 {
            q6314 = self.r_post_clause(s, q6314);
        }
        if q6314 < 0 {
            self.ast_restore(sv6315);
        }
        let res = q6314;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(64, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(115, pos);
        }
        let mut q6578: i32 = pos;
        let sv6579 = self.ast_checkpoint();
        let sa6585 = self.ast_checkpoint();
        let (r6581, k6582) = self.repeat(s, q6578, Self::r_y);
        if k6582 < 1 {
            self.ast_restore(sa6585);
        }
        q6578 = if k6582 >= 1 { r6581 } else { -1 };
        if q6578 >= 0 {
            q6578 = self.not_ahead(s, q6578, Self::r_h);
        }
        if q6578 >= 0 {
            q6578 = self.not_ahead(s, q6578, Self::r_BU);
        }
        if q6578 >= 0 {
            q6578 = self.and_ahead(s, q6578, Self::r_pause);
        }
        if q6578 >= 0 {
            q6578 = optional!(self, s, q6578, r_initial_spaces);
        }
        if q6578 < 0 {
            self.ast_restore(sv6579);
        }
        let res = q6578;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(115, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
        self.memo_finish(memo_idx, memo_key, res)
    }
    #[inline(always)]
    pub(crate) fn r_ZAhO_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        self.eval_selmao_clause(s, pos, SELMAO_ZAhO, 116, 125)
    }
    #[inline(always)]
    pub(crate) fn r_ZEI_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_zei {
            return -1;
        }
        self.eval_selmao_clause(s, pos, SELMAO_ZEI, 117, 126)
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(124, pos);
        }
        let mut q6628: i32 = pos;
        let sv6629 = self.ast_checkpoint();
        q6628 = self.r_pre_clause(s, q6628);
        if q6628 >= 0 {
            q6628 = self.r_ZO(s, q6628);
        }
        if q6628 >= 0 {
            q6628 = optional!(self, s, q6628, r_initial_spaces);
        }
        if q6628 >= 0 {
            q6628 = self.r_any_word(s, q6628);
        }
        if q6628 >= 0 {
            q6628 = self.r_post_clause(s, q6628);
        }
        if q6628 < 0 {
            self.ast_restore(sv6629);
        }
        let res = q6628;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(124, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        let ast_mark = self.ast_checkpoint();
        if self.ast_mode {
            self.ast_push_enter(123, pos);
        }
        let mut q6639: i32 = pos;
        let sv6640 = self.ast_checkpoint();
        q6639 = self.r_pre_clause(s, q6639);
        if q6639 >= 0 {
            q6639 = self.r_ZOI(s, q6639);
        }
        if q6639 >= 0 {
            q6639 = optional!(self, s, q6639, r_spaces);
        }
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
        if q6639 >= 0 {
            q6639 = self.r_zoi_close(s, q6639, zoi_delim);
        }
        if q6639 >= 0 {
            q6639 = self.r_post_clause(s, q6639);
        }
        if q6639 < 0 {
            self.ast_restore(sv6640);
        }
        let res = q6639;
        if self.ast_mode {
            if res >= 0 {
                self.ast_push_exit(123, res);
            } else {
                self.ast_restore(ast_mark);
            }
        }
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
        if n6664 < 0 {
            self.ast_restore(sv6665);
        }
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
        if n6668 < 0 {
            self.ast_restore(sv6669);
        }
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
        if n6672 < 0 {
            self.ast_restore(sv6673);
        }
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
        if n6676 < 0 {
            self.ast_restore(sv6677);
        }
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
        if n6680 < 0 {
            self.ast_restore(sv6681);
        }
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
        if n6684 < 0 {
            self.ast_restore(sv6685);
        }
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
        if n6688 < 0 {
            self.ast_restore(sv6689);
        }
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
        if n6692 < 0 {
            self.ast_restore(sv6693);
        }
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
        if n6696 < 0 {
            self.ast_restore(sv6697);
        }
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
        if n6700 < 0 {
            self.ast_restore(sv6701);
        }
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
        if n6704 < 0 {
            self.ast_restore(sv6705);
        }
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
        if n6708 < 0 {
            self.ast_restore(sv6709);
        }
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
        if n6712 < 0 {
            self.ast_restore(sv6713);
        }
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
        if n6716 < 0 {
            self.ast_restore(sv6717);
        }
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
        if n6720 < 0 {
            self.ast_restore(sv6721);
        }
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
        if n6724 < 0 {
            self.ast_restore(sv6725);
        }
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
        if n6728 < 0 {
            self.ast_restore(sv6729);
        }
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
        if n6732 < 0 {
            self.ast_restore(sv6733);
        }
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
        if n6736 < 0 {
            self.ast_restore(sv6737);
        }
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
        if n6740 < 0 {
            self.ast_restore(sv6741);
        }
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
        if n6744 < 0 {
            self.ast_restore(sv6745);
        }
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
        if n6748 < 0 {
            self.ast_restore(sv6749);
        }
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
        let mut q6750: i32 = pos;
        let sv6751 = self.ast_checkpoint();
        let t6752 = self.r_lojban_word(s, q6750);
        q6750 = t6752;
        if q6750 >= 0 {
            q6750 = self.r_pause(s, q6750);
        }
        if q6750 >= 0 {
            q6750 = optional!(self, s, q6750, r_spaces);
        }
        if q6750 < 0 {
            self.ast_restore(sv6751);
        }
        let res = q6750;
        let delim = if res >= 0 {
            &s[pos as usize..t6752 as usize]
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
        let mut q6759: i32 = pos;
        let sv6760 = self.ast_checkpoint();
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
                let mut q6771: i32 = r6766;
                let sv6772 = self.ast_checkpoint();
                q6771 = self.not_ahead(s, q6771, Self::r_space_char);
                if q6771 >= 0 {
                    let t6777: i32 = if (q6771 as usize) < s.len() {
                        q6771 + 1
                    } else {
                        -1
                    };
                    q6771 = t6777;
                }
                if q6771 < 0 {
                    self.ast_restore(sv6772);
                }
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
        if q6759 >= 0 {
            q6759 = self.r_pause(s, q6759);
        }
        if q6759 >= 0 {
            q6759 = optional!(self, s, q6759, r_spaces);
        }
        if q6759 < 0 {
            self.ast_restore(sv6760);
        }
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
        let mut q6784: i32 = pos;
        let sv6785 = self.ast_checkpoint();
        let t6786 = self.r_lojban_word(s, q6784);
        q6784 = t6786;
        if q6784 >= 0 {
            q6784 = self.r_pause(s, q6784);
        }
        if q6784 >= 0 {
            q6784 = optional!(self, s, q6784, r_spaces);
        }
        if q6784 < 0 {
            self.ast_restore(sv6785);
        }
        let res = q6784;
        if res >= 0
            && !delim.is_empty()
            && Self::zoi_delimiters_equal(delim, &s[pos as usize..t6786 as usize])
        {
            return res;
        }
        -1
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
        let mut q7712: i32 = pos;
        let sv7713 = self.ast_checkpoint();
        q7712 = self.r_Y_clause(s, q7712);
        if q7712 >= 0 {
            q7712 = self.r_BU_clause(s, q7712);
        }
        if q7712 < 0 {
            self.ast_restore(sv7713);
        }
        let res = q7712;
        self.memo_finish(memo_idx, memo_key, res)
    }
}
