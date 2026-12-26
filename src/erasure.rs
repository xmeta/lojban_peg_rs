//! camxes モードの消去（SI・SA・SU、#96）。
//!
//! 上流の camxes は、SA を構文ごとの規則（`term_sa`・`sentence_sa` など）で扱い、SI と SU が消す単位も
//! peg モードと違う。文法は `scripts/grammar_variants.py` の `erasure` にある。
//!
//! 消えた範囲は、AST では `sa_clause`・`si_clause`・`su_clause` の節 1 つだけを記録し、中身は記録しない。

#![allow(non_upper_case_globals)] // selma'o の定数名（`SELMAO_NIhO` など）

use crate::grammar::Rule;
use crate::landmarks::{Landmarks, WordRun, MARKS};
use crate::tables::selmao::*;
use crate::{LojbanParser, Mode, ParseLimit};

/// AST ノード `sa_clause` の番号。
const SA_CLAUSE: u32 = 160;

/// SA で消してやり直せる構文。`X_sa <- start (!start (sa_word / SA_clause !start))* SA_clause &after`。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sa {
    Sentence,
    BridiTail,
    Term,
    Pehe,
    Cehe,
    RelativeClause,
    Linkargs,
    Links,
    Mex,
    Operator,
    Operand,
    Gihek,
    JoikEk,
}

/// `Sa` の種類の数。
const SA_KINDS: usize = 13;
/// SU が消す語の並び。
const RUN_SU: usize = SA_KINDS;
/// camxes モードの走査の種類の数。
pub(crate) const ERASURE_RUNS: usize = SA_KINDS + 1;
/// `X_sa` のメモの番号は、ここから `Sa` の順に並ぶ。
const SA_MEMO: u32 = 302;
/// `X_sa` のメモの番号の範囲（INV-1 の検査用）。
#[cfg(test)]
pub(crate) const SA_MEMO_IDS: core::ops::Range<u32> = SA_MEMO..SA_MEMO + SA_KINDS as u32;

/// `si_scan` で開いている語の種類を、深さごとに 1 ビットずつ覚える。覚えるのは最も深い 128 語だけで、
/// それより外側の種類が必要になったら、入れ子が深すぎるとみなす。
struct OpenWords {
    /// ZEI か BU が続けば、複合語になる語。
    base: u128,
    /// ZEI か BU が続かなければ、開いていない語（SU）。
    must_join: u128,
    /// この深さより外側は忘れた。
    known_from: usize,
}

impl OpenWords {
    const fn bit(depth: usize) -> u128 {
        1 << (depth % 128)
    }
    fn open(&mut self, depth: usize, base: bool, must_join: bool) {
        let bit = Self::bit(depth);
        self.base = if base {
            self.base | bit
        } else {
            self.base & !bit
        };
        self.must_join = if must_join {
            self.must_join | bit
        } else {
            self.must_join & !bit
        };
        self.known_from = self.known_from.min(depth).max(depth.saturating_sub(127));
    }
}

impl LojbanParser {
    /// `X_sa*`：SA で消えた部分を読み飛ばす。peg モードと、後ろに SA がない位置では何もしない。
    #[inline(always)]
    pub(crate) fn sa_star(&mut self, s: &[u8], pos: i32, kind: Sa) -> i32 {
        if pos > self.last_sa || self.mode == Mode::Peg {
            return pos;
        }
        self.sa_star_slow(s, pos, kind)
    }
    #[inline(never)]
    fn sa_star_slow(&mut self, s: &[u8], pos: i32, kind: Sa) -> i32 {
        self.repeat(s, pos, |p, s, q| {
            let end = p.sa_erased(s, q, kind);
            if end >= 0 && p.ast_mode {
                p.ast_push_leaf(SA_CLAUSE, q, end);
            }
            end
        })
        .0
    }
    /// `X_sa`
    fn sa_erased(&mut self, s: &[u8], pos: i32, kind: Sa) -> i32 {
        if pos > self.last_sa {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, SA_MEMO + kind as u32);
        let end = self.lookahead(s, pos, |p, s, pos| {
            let mut q = p.sa_restart(s, pos, kind);
            if let Some(after) = Self::sa_after(kind) {
                step!(q = p.and_ahead(s, q, after));
            }
            q
        });
        self.memo_finish(memo_idx, memo_key, end)
    }
    /// `start (!start (sa_word / SA_clause !start))* SA_clause`。後ろに何が続くかは調べない。
    fn sa_restart(&mut self, s: &[u8], pos: i32, kind: Sa) -> i32 {
        let mut q = Self::sa_start(kind)(self, s, pos);
        step!(q = self.erased_run(s, q, kind as usize, |p, s, q| p.sa_step(s, q, kind)));
        step!(q = self.sa_word_end(s, q));
        q
    }
    /// `!start (sa_word / SA_clause !start)`。`bridi_tail_sa` では、先に `term` を試す。
    fn sa_step(&mut self, s: &[u8], pos: i32, kind: Sa) -> i32 {
        if pos > self.last_sa {
            return -1;
        }
        if kind == Sa::BridiTail {
            let q = self.r_term(s, pos);
            if q >= 0 {
                return q;
            }
        }
        let start = Self::sa_stop(kind);
        if start(self, s, pos) >= 0 {
            return -1;
        }
        let q = self.zei_base(s, pos);
        if q >= 0 {
            return q;
        }
        let mut q = self.sa_word_end(s, pos);
        step!(q = self.not_ahead(s, q, start));
        q
    }
    /// `SA_clause <- pre_clause SA spaces?`
    fn sa_word_end(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_sa {
            return -1;
        }
        let mut q = self.r_pre_clause(s, pos);
        step!(q = self.r_SA(s, q));
        step!(q = optional!(self, s, q, r_spaces));
        q
    }
    /// 消える部分と、やり直した部分を始めるもの（`X_start`）。
    fn sa_start(kind: Sa) -> Rule {
        match kind {
            Sa::Sentence => Self::sentence_start,
            Sa::BridiTail => Self::r_bridi_tail_start,
            Sa::Term => Self::r_term_start,
            Sa::Pehe => |p, s, pos| p.word_clause(s, pos, &[SELMAO_PEhE]),
            Sa::Cehe => |p, s, pos| p.word_clause(s, pos, &[SELMAO_CEhE]),
            Sa::RelativeClause => |p, s, pos| p.word_clause(s, pos, &[SELMAO_GOI, SELMAO_NOI]),
            Sa::Linkargs => |p, s, pos| p.word_clause(s, pos, &[SELMAO_BE]),
            Sa::Links => |p, s, pos| p.word_clause(s, pos, &[SELMAO_BEI]),
            Sa::Mex => Self::mex_start,
            Sa::Operator => Self::operator_start,
            Sa::Operand => Self::operand_start,
            Sa::Gihek => Self::gihek_1,
            Sa::JoikEk => Self::joik_ek_1,
        }
    }
    /// `X_start` と成否が同じ（終わりの位置は同じとは限らない）。
    ///
    /// 1 語で成否が決まるものを先に調べる。項や selbri を終わりまで読むと、その中の SA の規則が、さらに
    /// 先の項を読む。文の残りの項の数だけ再帰して、再帰の上限に達する。
    fn sa_stop(kind: Sa) -> Rule {
        match kind {
            Sa::BridiTail => |p, s, pos| {
                p.first_of(
                    s,
                    pos,
                    &[
                        |p, s, pos| {
                            let mut q = p.r_pre_clause(s, pos);
                            step!(q = p.r_BRIVLA(s, q));
                            step!(q = p.r_post_clause(s, q));
                            q
                        },
                        |p, s, pos| p.word_clause(s, pos, &[SELMAO_GOhA]),
                        Self::r_bridi_tail_start,
                    ],
                )
            },
            Sa::Term => Self::r_term_stop,
            _ => Self::sa_start(kind),
        }
    }
    /// `term_start` と成否が同じ。
    pub(crate) fn r_term_stop(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_term_stop_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_term_stop_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        self.lookahead(s, pos, |p, s, pos| {
            p.first_of(
                s,
                pos,
                &[
                    |p, s, pos| {
                        let classes = [
                            SELMAO_KOhA,
                            SELMAO_LE,
                            SELMAO_LA,
                            SELMAO_LI,
                            SELMAO_LU,
                            SELMAO_LAhE,
                            SELMAO_FA,
                        ];
                        p.word_clause(s, pos, &classes)
                    },
                    |p, s, pos| {
                        let mut q = p.r_quantifier(s, pos);
                        step!(q = p.r_term_stop(s, q));
                        q
                    },
                    |p, s, pos| {
                        let mut q = p.r_tag(s, pos);
                        step!(q = p.r_term_stop(s, q));
                        q
                    },
                    Self::r_term_start,
                ],
            )
        })
    }
    /// SA の後ろに続かなければならないもの（`&after`）。
    ///
    /// 必要なのは成否だけなので、成否を決める先頭の部分だけを調べる。`text_1` や `mex_0` を終わりまで
    /// 読むと、SA のたびに文の残り全体を読み直し、SA の数だけ再帰する。
    fn sa_after(kind: Sa) -> Option<Rule> {
        Some(match kind {
            Sa::Sentence => Self::r_text_1_start,
            Sa::BridiTail => Self::bridi_tail_ok,
            Sa::Term => Self::term_abs,
            Sa::Pehe | Sa::Cehe => return None,
            Sa::RelativeClause => Self::relative_clause_1,
            Sa::Linkargs => |p, s, pos| {
                let mut q = p.word_clause(s, pos, &[SELMAO_BE]);
                step!(q = p.repeat(s, q, Self::r_free).0);
                step!(q = p.r_term(s, q));
                q
            },
            Sa::Links => |p, s, pos| {
                let mut q = p.word_clause(s, pos, &[SELMAO_BEI]);
                step!(q = p.repeat(s, q, Self::r_free).0);
                step!(q = p.r_term(s, q));
                q
            },
            Sa::Mex => |p, s, pos| {
                p.first_of(
                    s,
                    pos,
                    &[Self::r_operand_3, Self::r_mex_2, Self::r_rp_clause],
                )
            },
            Sa::Operator => {
                |p, s, pos| p.first_of(s, pos, &[Self::r_operator_2, Self::r_operator_1])
            }
            Sa::Operand => Self::r_operand_3,
            // `gihek <- gihek_sa* gihek_1` は、`gihek_1` と成否が同じである。`gihek_sa` は `gihek_1` で
            // 始まり、後ろに `gihek` があるときだけ成功する。
            Sa::Gihek => Self::gihek_1,
            Sa::JoikEk => Self::joik_ek_1,
        })
    }
    /// `bridi_tail` と成否が同じ。
    fn bridi_tail_ok(&mut self, s: &[u8], pos: i32) -> i32 {
        self.first_of(s, pos, &[Self::r_selbri, Self::r_gek_sentence])
    }
    /// SA で消えた文がないときの、`I_clause` か `NIhO_clause`。
    fn sentence_head(&mut self, s: &[u8], pos: i32) -> i32 {
        self.first_of(
            s,
            pos,
            &[Self::i_word, |p, s, pos| {
                p.clause_before_su(s, pos, SELMAO_NIhO, 79)
            }],
        )
    }
    /// `text_1` と成否が同じ（成功しても、終わりの位置は同じとは限らない）。
    pub(crate) fn r_text_1_start(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_text_1_start_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_text_1_start_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        const CLAUSES: [Rule; 2] = [LojbanParser::r_I_clause, LojbanParser::r_NIhO_clause];
        let head = self.sentence_head(s, pos);
        if head >= 0 && pos <= self.last_sa {
            // `sentence_sa* (I / NIhO)`：消える文が続くとき、次の文の始まりが I か NIhO なら、その文が
            // 消えても消えなくても成功する。そうでなければ、次から `text_1` が始まるときに限り、消えて
            // 失敗する。
            let next = self.sa_restart(s, pos, Sa::Sentence);
            if next < 0 || self.sentence_head(s, next) >= 0 || self.r_text_1_start(s, next) < 0 {
                return head;
            }
            return self.first_of(s, next, &CLAUSES);
        }
        if head >= 0 {
            return head;
        }
        let q = self.first_of(s, pos, &CLAUSES);
        if q >= 0 {
            return q;
        }
        // `paragraph` の最初の文か断片。`terms` は最初の項、`sentence` は最初の `bridi_tail` で決まる。
        self.first_of(
            s,
            pos,
            &[
                Self::term_abs,
                Self::bridi_tail_ok,
                |p, s, pos| p.sa_erased(s, pos, Sa::Term),
                |p, s, pos| p.sa_erased(s, pos, Sa::BridiTail),
                |p, s, pos| {
                    let q = optional!(p, s, pos, r_tag);
                    p.r_TUhE_clause(s, q)
                },
                Self::r_ek,
                Self::r_gihek,
                Self::r_quantifier,
                |p, s, pos| {
                    let mut q = p.word_clause(s, pos, &[SELMAO_NA]);
                    step!(q = p.not_ahead(s, q, |p, s, q| p.word_clause(s, q, &[SELMAO_JA])));
                    q
                },
            ],
        )
    }
    /// `pre_clause (X / Y / …) post_clause`。`classes` はその selma'o。AST は記録しない。
    #[inline(never)]
    fn word_clause(&mut self, s: &[u8], pos: i32, classes: &[u8]) -> i32 {
        self.lookahead(s, pos, |p, s, pos| {
            let mut q = p.r_pre_clause(s, pos);
            step!(
                q = {
                    let (sid, end) = p.classify_selmao(s, q);
                    if classes.contains(&sid) {
                        end
                    } else {
                        -1
                    }
                }
            );
            step!(q = p.r_post_clause(s, q));
            q
        })
    }
    /// `rules` のうち、最初に成功したものの終わり。
    #[inline(never)]
    fn first_of(&mut self, s: &[u8], pos: i32, rules: &[Rule]) -> i32 {
        for rule in rules {
            let q = rule(self, s, pos);
            if q >= 0 {
                return q;
            }
        }
        -1
    }
    /// `sentence_start <- pre_clause (I / NIhO) spaces?`
    fn sentence_start(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut q = self.r_pre_clause(s, pos);
        step!(q = self.first_of(s, q, &[Self::r_I, Self::r_NIhO]));
        step!(q = optional!(self, s, q, r_spaces));
        q
    }
    /// `term_abs <- !(!sumti !gek tag !tag selbri) term_1`
    #[inline(never)]
    pub(crate) fn term_abs(&mut self, s: &[u8], pos: i32) -> i32 {
        if self.tag_of_selbri(s, pos) {
            return -1;
        }
        self.r_term_1(s, pos)
    }
    pub(crate) fn r_term_start(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_term_start_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_term_start_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 316);
        let end = self.lookahead(s, pos, |p, s, pos| {
            p.first_of(
                s,
                pos,
                &[
                    Self::term_abs,
                    |p, s, pos| {
                        let classes = [
                            SELMAO_LA,
                            SELMAO_LE,
                            SELMAO_LI,
                            SELMAO_LU,
                            SELMAO_LAhE,
                            SELMAO_FA,
                        ];
                        p.word_clause(s, pos, &classes)
                    },
                    |p, s, pos| {
                        let mut q = p.r_quantifier(s, pos);
                        step!(q = p.r_term_start(s, q));
                        q
                    },
                    |p, s, pos| {
                        let mut q = p.r_gek(s, pos);
                        step!(q = p.r_sumti(s, q));
                        step!(q = p.r_gik(s, q));
                        q
                    },
                    |p, s, pos| {
                        let mut q = p.r_tag(s, pos);
                        step!(q = p.r_term_start(s, q));
                        q
                    },
                ],
            )
        });
        self.memo_finish(memo_idx, memo_key, end)
    }
    pub(crate) fn r_bridi_tail_start(&mut self, s: &[u8], pos: i32) -> i32 {
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_bridi_tail_start_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_bridi_tail_start_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 317);
        let end = self.lookahead(s, pos, |p, s, pos| {
            p.first_of(
                s,
                pos,
                &[
                    |p, s, pos| p.word_clause(s, pos, &[SELMAO_ME, SELMAO_NUhA, SELMAO_NU]),
                    |p, s, pos| {
                        let mut q = p.word_clause(s, pos, &[SELMAO_NA]);
                        step!(q = p.not_ahead(s, q, |p, s, q| p.word_clause(s, q, &[SELMAO_KU])));
                        q
                    },
                    |p, s, pos| {
                        let mut q = p.word_clause(s, pos, &[SELMAO_NAhE]);
                        step!(q = p.not_ahead(s, q, |p, s, q| p.word_clause(s, q, &[SELMAO_BO])));
                        q
                    },
                    Self::r_selbri,
                    |p, s, pos| {
                        let mut q = p.r_tag(s, pos);
                        step!(q = p.r_bridi_tail_start(s, q));
                        q
                    },
                    |p, s, pos| {
                        let mut q = p.word_clause(s, pos, &[SELMAO_KE]);
                        step!(q = p.r_bridi_tail_start(s, q));
                        q
                    },
                    Self::r_bridi_tail,
                ],
            )
        });
        self.memo_finish(memo_idx, memo_key, end)
    }
    fn mex_start(&mut self, s: &[u8], pos: i32) -> i32 {
        self.first_of(
            s,
            pos,
            &[
                |p, s, pos| p.word_clause(s, pos, &[SELMAO_FUhA, SELMAO_PEhO]),
                Self::operand_start,
            ],
        )
    }
    fn operand_start(&mut self, s: &[u8], pos: i32) -> i32 {
        self.first_of(
            s,
            pos,
            &[
                Self::r_quantifier,
                Self::r_lerfu_word,
                |p, s, pos| p.word_clause(s, pos, &[SELMAO_NIhE, SELMAO_MOhE, SELMAO_JOhI]),
                Self::r_gek, // NAhE で始まることもある
                |p, s, pos| p.word_clause(s, pos, &[SELMAO_LAhE, SELMAO_NAhE]),
            ],
        )
    }
    fn operator_start(&mut self, s: &[u8], pos: i32) -> i32 {
        let q = self.r_guhek(s, pos);
        if q >= 0 {
            return q;
        }
        let q = self.word_clause(s, pos, &[SELMAO_KE]);
        if q >= 0 {
            return q;
        }
        let q = self.word_clause(s, pos, &[SELMAO_SE]).max(pos);
        self.word_clause(s, q, &[SELMAO_NAhE, SELMAO_MAhO, SELMAO_VUhU])
    }

    /// 語の並びの終わり。種類ごとに直前の走査を覚えておき、同じ範囲を走査し直さない（`run_end`）。
    fn erased_run(
        &mut self,
        s: &[u8],
        pos: i32,
        kind: usize,
        word: impl Fn(&mut Self, &[u8], i32) -> i32,
    ) -> i32 {
        let old = self
            .erasure_runs
            .get(kind)
            .copied()
            .unwrap_or(WordRun::EMPTY);
        let (end, run) = self.scan_run(s, pos, &old, word);
        if let (Some(run), Some(slot)) = (run, self.erasure_runs.get_mut(kind)) {
            *slot = run;
        }
        end
    }

    /// `word_unit <- pre_clause &(BRIVLA / A / BAI) any_word / quote_word / !ZOI any_word`
    fn word_unit(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos <= self.last_bahe {
            seq_start!(self, q = pos, mark);
            q = self.r_pre_clause(s, q);
            if q > pos {
                step!(
                    q = self.and_ahead(s, q, |p, s, q| {
                        p.first_of(s, q, &[Self::r_BRIVLA, Self::r_A, Self::r_BAI])
                    })
                );
                step!(q = self.r_any_word(s, q));
                if q >= 0 {
                    return q;
                }
            }
            self.ast_restore(mark);
        }
        let mark = self.ast_checkpoint();
        let q = self.r_quote_word(s, pos);
        if q >= 0 {
            return q;
        }
        self.ast_restore(mark);
        if self.classify_selmao(s, pos).0 == SELMAO_ZOI {
            return -1;
        }
        self.r_any_word(s, pos)
    }
    /// `(pre_clause BU) / ZEI_clause / SI_clause / SA_clause / FAhO_clause`：消える語にならないもの。
    /// SU は、後ろに続くものによるので含めない。
    fn never_erased(&mut self, s: &[u8], pos: i32) -> bool {
        let q = self.r_pre_clause(s, pos);
        if [SELMAO_BU, SELMAO_ZEI, SELMAO_SA, SELMAO_FAhO].contains(&self.classify_selmao(s, q).0) {
            return true;
        }
        let q = optional!(self, s, pos, r_spaces);
        self.r_SI(s, q) >= 0
    }
    /// 複合語の土台、または 1 語（`zei_base`・`sa_word`）。直後に SI で消えた語があれば、それも含む。
    pub(crate) fn zei_base(&mut self, s: &[u8], pos: i32) -> i32 {
        let barred = self.lookahead(s, pos, |p, s, pos| {
            if p.never_erased(s, pos) {
                pos
            } else {
                p.r_SU_clause(s, pos)
            }
        });
        if barred >= 0 || self.limit_error.is_some() {
            return -1;
        }
        let mut q = self.word_unit(s, pos);
        step!(q = optional!(self, s, q, r_si_clause));
        q
    }
    /// 土台に続く ZEI と BU の列。終わりと、最後が BU だったか。
    fn zei_bu_tails(&mut self, s: &[u8], pos: i32) -> (i32, bool) {
        let (mut end, mut last_bu) = (pos, false);
        loop {
            let q = self.r_zei_tail(s, end);
            if q >= 0 {
                (end, last_bu) = (q, false);
            }
            let q = self.r_bu_tail(s, end);
            if q < 0 {
                return (end, last_bu);
            }
            (end, last_bu) = (q, true);
        }
    }
    /// `zei_clause`（`bu` が偽）と `bu_clause`（真）。複合語は、最後に付くものの規則になる。
    pub(crate) fn zei_bu_word(&mut self, s: &[u8], pos: i32, bu: bool) -> i32 {
        seq_start!(self, q = pos, mark);
        q = self.zei_base(s, q);
        if q >= 0 {
            let (end, last_bu) = self.zei_bu_tails(s, q);
            q = if end > q && last_bu == bu { end } else { -1 };
        }
        restore_if_failed!(self, q, mark);
        q
    }
    /// `erasable_clause <- (bu_clause / zei_clause) post_clause`
    fn erasable_compound(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bu.max(self.last_zei) {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 318);
        let end = self.lookahead(s, pos, |p, s, pos| {
            let base = p.zei_base(s, pos);
            if base < 0 {
                return -1;
            }
            let (end, _) = p.zei_bu_tails(s, base);
            if end == base {
                return -1;
            }
            p.r_post_clause(s, end)
        });
        self.memo_finish(memo_idx, memo_key, end)
    }

    /// camxes モードの `si_clause`。
    pub(crate) fn si_erased(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_si || self.si_unclosed.find(pos).is_some() {
            return -1;
        }
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 319);
        let end = self.lookahead(s, pos, Self::si_scan);
        self.memo_finish(memo_idx, memo_key, end)
    }
    /// `si_clause <- ((erasable_clause / zei_base / SA_clause) si_clause? SI_clause)+` の終わりを、再帰せずに求める。
    ///
    /// 語を開き括弧、SI を閉じ括弧とみなした、釣り合いの取れた最長の並びである（`si_extent` と同じ）。
    /// 語の後ろの、SI で閉じた部分の次に ZEI か BU があれば、語はそこで複合語になる。複合語の後ろの
    /// `indicators` を読む必要はない。その前の `si_clause?` が、SI で閉じる `ui` をすべて消している。
    fn si_scan(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut found = Landmarks::new(self.si_unclosed.after(pos));
        let mut words = OpenWords {
            base: 0,
            must_join: 0,
            known_from: 0,
        };
        let mut open = 0usize;
        let mut su_seen = false;
        let mut end = -1;
        let mut p = pos;
        let mut known = None;
        let enough = self.si_count.saturating_mul(2).saturating_add(MARKS);
        while p <= self.last_si && open < enough {
            if !self.charge_work() {
                return -1;
            }
            known = self.si_unclosed.find(p);
            if known.is_some() {
                break;
            }
            let top = OpenWords::bit(open.wrapping_sub(1));
            let q = optional!(self, s, p, r_spaces);
            let si = self.r_SI(s, q);
            if si >= 0 {
                if open == 0 {
                    break;
                }
                if su_seen {
                    if open <= words.known_from {
                        self.limit_error = Some(ParseLimit::RecursionLimit);
                    }
                    if words.must_join & top != 0 {
                        break;
                    }
                }
                p = optional!(self, s, si, r_spaces);
                open -= 1;
                found.close(open);
                if open == 0 {
                    end = p;
                }
                continue;
            }
            if open > 0 {
                let (tails, _) = self.zei_bu_tails(s, p);
                if tails > p {
                    if open <= words.known_from {
                        self.limit_error = Some(ParseLimit::RecursionLimit);
                    }
                    if words.base & top == 0 {
                        break;
                    }
                    words.open(open - 1, false, false);
                    p = optional!(self, s, tails, r_spaces);
                    continue;
                }
            }
            // 新しい語を開く。
            let sa = self.sa_word_end(s, p);
            let next = if sa >= 0 {
                words.open(open, false, false);
                sa
            } else {
                if self.never_erased(s, p) {
                    break;
                }
                let su = self.r_SU(s, p) >= 0;
                if !su && self.r_SU_clause(s, p) >= 0 {
                    break; // `ba'e su`
                }
                su_seen |= su;
                words.open(open, true, su);
                self.word_unit(s, p)
            };
            if next < 0 {
                break;
            }
            found.push(open, p);
            open += 1;
            p = next;
        }
        if self.limit_error.is_some() {
            return -1;
        }
        if open > 0 {
            if open >= enough {
                found.close(open - self.si_count);
            }
            self.si_unclosed = found.join(&self.si_unclosed, known);
        }
        end
    }

    /// camxes モードの `su_clause <- (erasable_clause / su_word)* SU_clause`。
    pub(crate) fn su_erased(&mut self, s: &[u8], pos: i32) -> i32 {
        let (memo_idx, memo_key) = memo_lookup_pure!(self, pos, 320);
        let end = self.lookahead(s, pos, |p, s, pos| {
            let mut q = p.erased_run(s, pos, RUN_SU, Self::su_step);
            step!(q = p.r_SU_clause(s, q));
            q
        });
        self.memo_finish(memo_idx, memo_key, end)
    }
    /// `erasable_clause / su_word`
    fn su_step(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_su {
            return -1;
        }
        let q = self.erasable_compound(s, pos);
        if q >= 0 {
            return q;
        }
        if self.stops_su(s, pos) {
            return -1;
        }
        self.word_unit(s, pos)
    }
    /// `NIhO_clause / LU_clause / TUhE_clause / TO_clause / SU_clause / FAhO_clause`
    fn stops_su(&mut self, s: &[u8], pos: i32) -> bool {
        // `NIhO_clause` は、SA で消えた文で始まってよい。
        let restart = self.sa_star(s, pos, Sa::Sentence);
        let word = self.r_pre_clause(s, restart);
        let (sid, end) = self.classify_selmao(s, word);
        if restart == pos || sid == SELMAO_NIhO {
            match sid {
                SELMAO_FAhO => return true,
                SELMAO_LU | SELMAO_TO | SELMAO_SU => return self.r_post_clause(s, end) >= 0,
                // `NIhO spaces? su_clause* post_clause`。`su_clause` の後ろの `post_clause` は必ず成功する
                // ので、`su_clause` は `post_clause` が失敗するときだけ調べる。先に調べると、NIhO の数だけ
                // 再帰する。
                SELMAO_NIhO | SELMAO_TUhE => {
                    let q = optional!(self, s, end, r_spaces);
                    return self.r_post_clause(s, q) >= 0 || self.r_su_clause(s, q) >= 0;
                }
                _ => {}
            }
        }
        false
    }
    /// `sentence_sa* clause`
    pub(crate) fn after_sentence_sa(&mut self, s: &[u8], pos: i32, clause: Rule) -> i32 {
        let mark = self.ast_checkpoint();
        let mut q = self.sa_star(s, pos, Sa::Sentence);
        step!(q = clause(self, s, q));
        restore_if_failed!(self, q, mark);
        q
    }
    /// `NIhO_clause`・`TUhE_clause`：`pre_clause X spaces? su_clause* post_clause`
    #[inline(never)]
    pub(crate) fn clause_before_su(&mut self, s: &[u8], pos: i32, sid: u8, ast_id: u32) -> i32 {
        seq_start!(self, q = pos, mark);
        q = self.r_pre_clause(s, q);
        step!(q = self.eval_selmao(s, q, sid, ast_id));
        step!(q = optional!(self, s, q, r_spaces));
        step!(q = self.repeat(s, q, Self::r_su_clause).0);
        step!(q = self.r_post_clause(s, q));
        restore_if_failed!(self, q, mark);
        q
    }
}
