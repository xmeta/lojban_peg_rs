//! 手書き最適化された音韻論・形態素規則・Trie トークン分類器・共通句評価ヘルパ。

#![allow(non_snake_case)]

use crate::tables::{
    could_start_indicator, has_2_vowels_in_word, is_d_pair, is_fd_pair, is_sibilant_byte,
    selmao::*, CHAR_FLAGS, FORBIDDEN_PAIR_MASK, F_CONS, F_H, F_SPACE, F_STRESSED, F_SYLLABIC,
    F_VOWEL, F_VY, INITIAL_PAIR_MASK, TRIE_NODES, TRIE_ROOT, TRIE_SYM,
};
use crate::LojbanParser;

impl LojbanParser {
    /// 位置 `pos` の語が 121 selma'o のどれに属するかを一括判定し、直近 1 位置キャッシュに保持する。
    /// 戻り値: `(selmao_id: 0=非該当 / 1..=121, end_pos)`
    #[inline(always)]
    pub(crate) fn classify_selmao(&mut self, s: &[u8], pos: i32) -> (u8, i32) {
        let t = pos as usize & (crate::TOK_SLOTS - 1);
        if self.tok_gen[t] == self.gen && self.tok_pos[t] == pos {
            return (self.tok_selmao[t], self.tok_end[t]);
        }
        self.classify_selmao_slow(s, pos)
    }

    #[inline(never)]
    fn classify_selmao_slow(&mut self, s: &[u8], pos: i32) -> (u8, i32) {
        let p = pos as usize;
        let len = s.len();
        if p >= len {
            let t = p & (crate::TOK_SLOTS - 1);
            self.tok_gen[t] = self.gen;
            self.tok_pos[t] = pos;
            self.tok_selmao[t] = 0;
            self.tok_end[t] = -1;
            return (0, -1);
        }
        let b0 = s[p];
        let mut node = TRIE_ROOT[b0 as usize] as usize;
        let mut res_sid: u8 = 0;
        let mut res_end: i32 = -1;

        if node != 0 {
            let mut cur = if (b0 | 32) == b'y' {
                self.r_y(s, pos)
            } else {
                pos + 1
            };
            if cur >= 0 {
                // 同一開始位置の候補を短い順に積み、最長候補から順に post_word + cmavo を検証する
                let mut cands = [(0u8, 0i32); 8];
                let mut ncand = 0usize;
                loop {
                    let tn = TRIE_NODES[node];
                    if tn.selmao != 0 {
                        cands[ncand] = (tn.selmao, cur);
                        ncand += 1;
                    }
                    if tn.has_child == 0 {
                        break;
                    }
                    let cp = cur as usize;
                    if cp >= len {
                        break;
                    }
                    let sym = TRIE_SYM[s[cp] as usize] as usize;
                    if sym >= 7 {
                        break;
                    }
                    let nxt = tn.next[sym] as usize;
                    if nxt == 0 {
                        break;
                    }
                    let next_cur = if sym < 5 {
                        cur + 1
                    } else if sym == 5 {
                        self.r_y(s, cur)
                    } else {
                        self.r_h(s, cur)
                    };
                    if next_cur < 0 {
                        break;
                    }
                    cur = next_cur;
                    node = nxt;
                }
                if ncand > 0 {
                    let saved_ast = self.ast_mode;
                    self.ast_mode = false;
                    // 最長候補から確認。全597語は長さ4以下の正規cmavo構造であるため、
                    // 直後が空白文字またはEOFなら post_word / !cmevla / !CVCy_lujvo / cmavo_form すべて即確定。
                    let mut cmavo_checked = false;
                    let mut is_cmavo = false;
                    let mut k = ncand;
                    while k > 0 {
                        k -= 1;
                        let (sid, end) = cands[k];
                        // PEG: &cmavo (long / short) &post_word commits to
                        // the first matching spelling, even if the boundary
                        // subsequently fails. The generator verifies that
                        // same-class strict prefixes occur longest first.
                        // Other classes remain independent candidates.
                        if cands[k + 1..ncand]
                            .iter()
                            .any(|&(long_sid, _)| long_sid == sid)
                        {
                            continue;
                        }
                        let eu = end as usize;
                        if eu == len || (CHAR_FLAGS[s[eu] as usize] & F_SPACE) != 0 {
                            res_sid = sid;
                            res_end = end;
                            break;
                        }
                        if self.r_post_word(s, end) >= 0 {
                            if !cmavo_checked {
                                is_cmavo = self.r_cmavo(s, pos) >= 0;
                                cmavo_checked = true;
                            }
                            if is_cmavo {
                                res_sid = sid;
                                res_end = end;
                                break;
                            }
                        }
                    }
                    self.ast_mode = saved_ast;
                }
            }
        }

        // GOhA の例外 5 語: &gismu (broda / brode / brodi / brodo / brodu) &post_word
        if res_sid == 0
            && (b0 | 32) == b'b'
            && p + 4 < len
            && (s[p + 1] | 32) == b'r'
            && (s[p + 2] | 32) == b'o'
            && (s[p + 3] | 32) == b'd'
            && (CHAR_FLAGS[s[p + 4] as usize] & F_VOWEL) != 0
        {
            let end = pos + 5;
            let saved_ast = self.ast_mode;
            self.ast_mode = false;
            let ok = self.r_gismu(s, pos) >= 0 && self.r_post_word(s, end) >= 0;
            self.ast_mode = saved_ast;
            if ok {
                res_sid = SELMAO_GOhA;
                res_end = end;
            }
        }

        let t = p & (crate::TOK_SLOTS - 1);
        self.tok_gen[t] = self.gen;
        self.tok_pos[t] = pos;
        self.tok_selmao[t] = res_sid;
        self.tok_end[t] = res_end;
        (res_sid, res_end)
    }

    #[inline(always)]
    pub(crate) fn finish_selmao_clause(
        &mut self,
        s: &[u8],
        pos: i32,
        end: i32,
        ast_id: u32,
    ) -> i32 {
        if !self.ast_mode {
            return self.r_post_clause(s, end);
        }
        let mark = self.ast_checkpoint();
        self.ast_push_leaf(ast_id, pos, end);
        let res = self.r_post_clause(s, end);
        if res < 0 {
            self.ast_restore(mark);
        }
        res
    }

    /// 121 selma'o の共通認識＋ASTリーフ出力ヘルパ。
    #[inline(always)]
    pub(crate) fn eval_selmao(&mut self, s: &[u8], pos: i32, selmao_id: u8, ast_id: u32) -> i32 {
        let (sid, end) = self.classify_selmao(s, pos);
        if sid != selmao_id {
            return -1;
        }
        if self.ast_mode {
            self.ast_push_leaf(ast_id, pos, end);
        }
        end
    }

    /// `pre_clause X post_clause` 型句の共通高速評価ヘルパ（113 句を集約）。
    #[inline(always)]
    pub(crate) fn eval_selmao_clause(
        &mut self,
        s: &[u8],
        pos: i32,
        selmao_id: u8,
        ast_id: u32,
        memo_rid: u32,
    ) -> i32 {
        if pos > self.last_pre {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != selmao_id {
                return -1;
            }
            return self.finish_selmao_clause(s, pos, end, ast_id);
        }
        self.eval_selmao_clause_slow(s, pos, selmao_id, ast_id, memo_rid)
    }

    #[inline(never)]
    fn eval_selmao_clause_slow(
        &mut self,
        s: &[u8],
        pos: i32,
        selmao_id: u8,
        ast_id: u32,
        memo_rid: u32,
    ) -> i32 {
        let memo_idx = Self::memo_idx(pos, memo_rid);
        let memo_key = self.memo_key(pos, memo_rid);
        if let Some(v) = self.memo_get(memo_idx, memo_key) {
            return v;
        }
        let sv = self.ast_checkpoint();
        let mut q = self.r_pre_clause(s, pos);
        if q >= 0 {
            q = self.eval_selmao(s, q, selmao_id, ast_id);
        }
        if q >= 0 {
            q = self.r_post_clause(s, q);
        }
        if q < 0 {
            self.ast_restore(sv);
        }
        if q > self.max_pos {
            self.max_pos = q;
        }
        self.memo_set(memo_idx, memo_key, q);
        q
    }

    #[inline(always)]
    pub(crate) fn r_indicators(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            let (sid, _) = self.classify_selmao(s, pos);
            if sid != SELMAO_UI
                && sid != SELMAO_CAI
                && sid != SELMAO_FUhE
                && sid != SELMAO_DAhO
                && sid != SELMAO_FUhO
            {
                return -1;
            }
        }
        self.r_indicators_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_pre_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre {
            return pos;
        }
        self.r_pre_clause_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_post_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if self.limit_error.is_none() {
            let n = self.r_initial_spaces(s, pos);
            let cur = if n > pos { n } else { pos };
            if cur > self.last_pre && cur > self.last_zei && cur > self.last_bu {
                let p = cur as usize;
                if p >= s.len() || ((s[p] | 32) != b'y' && !could_start_indicator(s, cur)) {
                    if cur > self.max_pos {
                        self.max_pos = cur;
                    }
                    return cur;
                }
            }
        }
        if !self.enter_recursive_rule() {
            return -1;
        }
        let res = self.r_post_clause_impl(s, pos);
        self.recursion_depth -= 1;
        res
    }
    pub(crate) fn r_cmevla(&mut self, s: &[u8], pos: i32) -> i32 {
        // 高速プリチェック: cmevla は必ず「子音 + pause」で終わる。
        // 次の空白文字(またはEOF)の直前(空白前のカンマを除外)が子音でなければ絶対に不成立。
        let start = pos as usize;
        let len = s.len();
        if start >= len {
            return -1;
        }
        let mut scan = start;
        while scan < len && (CHAR_FLAGS[s[scan] as usize] & F_SPACE) == 0 {
            scan += 1;
        }
        let mut last = scan;
        if scan < len {
            while last > start && s[last - 1] == b',' {
                last -= 1;
            }
        }
        if last == start || (CHAR_FLAGS[s[last - 1] as usize] & F_CONS) == 0 {
            return -1;
        }
        if self.r_h(s, pos) >= 0 {
            return -1;
        }
        if self.r_cmevla_forbidden(s, pos) >= 0 {
            return -1;
        }
        let mut cur = pos;
        loop {
            let n = self.r_cmevla_char(s, cur);
            if n <= cur {
                break;
            }
            cur = n;
        }
        let c = self.r_consonant(s, cur);
        if c >= 0 && self.r_pause(s, c) >= 0 {
            if c > self.max_pos {
                self.max_pos = c;
            }
            c
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_cmevla_char(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let n = self.r_nucleus(s, pos);
        let a = if n >= 0 { n } else { self.r_h(s, pos) };
        if a >= 0 && self.r_cmevla_forbidden(s, a) < 0 {
            return a;
        }
        let g = self.r_glide(s, pos);
        if g >= 0 {
            return g;
        }
        let c = self.r_consonant(s, pos);
        if c >= 0 && self.r_pause(s, c) < 0 {
            return c;
        }
        -1
    }
    #[inline(always)]
    pub(crate) fn r_cmevla_forbidden(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let p = pos as usize;
        let len = s.len();
        if p + 1 >= len {
            return -1;
        }
        let c0 = s[p] | 32;
        if c0 == b'l' && (s[p + 1] | 32) == b'a' {
            let end = if p + 2 < len && (s[p + 2] | 32) == b'i' {
                pos + 3
            } else {
                pos + 2
            };
            return if self.r_nucleus(s, end) < 0 { end } else { -1 };
        }
        if c0 == b'd' && p + 2 < len && (s[p + 1] | 32) == b'o' && (s[p + 2] | 32) == b'i' {
            return if self.r_nucleus(s, pos + 3) < 0 {
                pos + 3
            } else {
                -1
            };
        }
        -1
    }
    #[inline(always)]
    pub(crate) fn r_zei_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_zei {
            return -1;
        }
        self.r_zei_clause_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_gismu_impl_recognize(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let p = pos as usize;
        let len = s.len();
        if p + 5 <= len {
            let b0 = s[p];
            let f0 = CHAR_FLAGS[b0 as usize];
            if (f0 & F_CONS) != 0 {
                // 5文字小文字 + 空白/EOF の高速パス（全実在gismuの99%以上を一撃認識）
                if p + 5 == len || (CHAR_FLAGS[s[p + 5] as usize] & F_SPACE) != 0 {
                    let b1 = s[p + 1];
                    let b2 = s[p + 2];
                    let b3 = s[p + 3];
                    let b4 = s[p + 4];
                    let f1 = CHAR_FLAGS[b1 as usize];
                    let f2 = CHAR_FLAGS[b2 as usize];
                    let f3 = CHAR_FLAGS[b3 as usize];
                    let f4 = CHAR_FLAGS[b4 as usize];
                    // 大文字・カンマが無い純粋5文字小文字の場合に完全厳密判定
                    if ((f0 | f1 | f2 | f3 | f4) & F_STRESSED) == 0
                        && b1 != b','
                        && b2 != b','
                        && b3 != b','
                        && b4 != b','
                    {
                        if (f4 & F_VOWEL) != 0 && (f3 & F_CONS) != 0 {
                            // CCVCV
                            if (f1 & F_CONS) != 0
                                && (f2 & F_VOWEL) != 0
                                && (INITIAL_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31)))
                                    != 0
                            {
                                let end = pos + 5;
                                if end > self.max_pos {
                                    self.max_pos = end;
                                }
                                return end;
                            }
                            // CVCCV
                            if (f1 & F_VOWEL) != 0
                                && (f2 & F_CONS) != 0
                                && (FORBIDDEN_PAIR_MASK[(b2 & 31) as usize] & (1u32 << (b3 & 31)))
                                    == 0
                            {
                                let end = pos + 5;
                                if end > self.max_pos {
                                    self.max_pos = end;
                                }
                                return end;
                            }
                        }
                        return -1;
                    }
                }
            } else if b0 != b',' {
                return -1;
            }
        } else {
            return -1;
        }
        if !has_2_vowels_in_word(s, pos) {
            return -1;
        }
        self.r_gismu_impl_recognize_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_has_cluster_in_5(&mut self, s: &[u8], pos: i32) -> i32 {
        let mut cur = pos;
        for step in 0..4 {
            loop {
                let n = self.r_y_or_h(s, cur);
                if n <= cur {
                    break;
                }
                cur = n;
            }
            let cl = self.r_cluster(s, cur);
            if cl >= 0 {
                return cl;
            }
            if step == 3 {
                return -1;
            }
            let cv = self.r_c_or_v(s, cur);
            if cv < 0 {
                return -1;
            }
            cur = cv;
        }
        -1
    }
    #[inline(always)]
    pub(crate) fn r_y_or_h(&mut self, s: &[u8], pos: i32) -> i32 {
        let r = self.r_y(s, pos);
        if r >= 0 {
            return r;
        }
        let r = self.r_h(s, pos);
        if r >= 0 {
            return r;
        }
        let p = pos as usize;
        if p < s.len() && s[p] == b',' {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_c_or_v(&mut self, s: &[u8], pos: i32) -> i32 {
        let r = self.r_consonant(s, pos);
        if r >= 0 {
            r
        } else {
            self.r_vowel(s, pos)
        }
    }
    #[inline(always)]
    pub(crate) fn r_CMAVO_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let end = self.r_cmavo_form(s, pos);
        if end < 0 {
            return -1;
        }
        let eu = end as usize;
        if (eu == s.len() || (CHAR_FLAGS[s[eu] as usize] & F_SPACE) != 0) && (end - pos) < 7 {
            if end > self.max_pos {
                self.max_pos = end;
            }
            return end;
        }
        self.r_CMAVO_impl_slow(s, pos, end)
    }
    #[inline(never)]
    pub(crate) fn r_CMAVO_impl_slow(&mut self, s: &[u8], pos: i32, end: i32) -> i32 {
        let memo_idx = Self::memo_idx(pos, 20);
        let memo_key = self.memo_key(pos, 20);
        if let Some(v) = self.memo_get_pure(memo_idx, memo_key) {
            return v;
        }
        let saved_ast = self.ast_mode;
        self.ast_mode = false;
        let ok = self.r_cmevla(s, pos) < 0
            && self.r_CVCy_lujvo(s, pos) < 0
            && self.r_post_word(s, end) >= 0;
        self.ast_mode = saved_ast;
        let res = if ok { end } else { -1 };
        if res > self.max_pos {
            self.max_pos = res;
        }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_cmavo_form(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let p = pos as usize;
        if p >= len {
            return -1;
        }
        // 第1代替: !h !cluster onset? (nucleus h)* (!stressed nucleus / nucleus !cluster)
        if self.r_h(s, pos) < 0 && self.r_cluster(s, pos) < 0 {
            let mut cur = pos;
            let o = self.r_onset(s, cur);
            if o >= 0 {
                cur = o;
            }
            loop {
                let n = self.r_nucleus(s, cur);
                if n < 0 {
                    break;
                }
                let h = self.r_h(s, n);
                if h >= 0 {
                    cur = h;
                    continue;
                }
                // !stressed nucleus / nucleus !cluster
                if (CHAR_FLAGS[s[cur as usize] as usize] & F_STRESSED) == 0
                    || self.r_cluster(s, n) < 0
                {
                    return n;
                }
                break;
            }
        }
        // 第2代替: y+
        let mut cur = pos;
        let mut cnt = 0i32;
        loop {
            let n = self.r_y(s, cur);
            if n <= cur {
                break;
            }
            cur = n;
            cnt += 1;
        }
        if cnt >= 1 {
            cur
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_onset(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len {
            return -1;
        }
        if s[p] == b',' {
            p += 1;
            if p >= len {
                return -1;
            }
        }
        let pi = p as i32;
        let b = s[p];
        if b == b',' || (CHAR_FLAGS[b as usize] & F_H) != 0 {
            let r = self.r_h(s, pi);
            if r >= 0 {
                return r;
            }
        }
        let c = b | 32;
        if c == b'i' || c == b'u' {
            let r = self.r_glide(s, pi);
            if r >= 0 {
                return r;
            }
        }
        self.r_initial(s, pi)
    }
    #[inline(always)]
    pub(crate) fn r_initial(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p >= s.len() {
            return -1;
        }
        let b = s[p];
        if b != b',' && (CHAR_FLAGS[b as usize] & F_CONS) == 0 {
            return -1;
        }
        let mut r = self.r_initial_triple(s, pos);
        if r < 0 {
            r = self.r_initial_pair(s, pos);
        }
        if r < 0 {
            r = self.r_consonant(s, pos);
        }
        if r >= 0 && self.r_consonant(s, r) < 0 && self.r_glide(s, r) < 0 {
            r
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_initial_triple(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let p = pos as usize;
        if p + 2 >= s.len() || !is_sibilant_byte(s[p]) {
            return -1;
        }
        if self.r_consonant(s, pos) < 0 {
            return -1;
        }
        let p1 = pos + 1;
        if self.r_initial_pair(s, p1) < 0 {
            return -1;
        }
        let p2 = self.r_consonant(s, p1);
        if p2 < 0 {
            return -1;
        }
        self.r_consonant(s, p2)
    }
    #[inline(always)]
    pub(crate) fn r_initial_pair(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let p = pos as usize;
        if p + 1 >= s.len() {
            return -1;
        }
        let b0 = s[p];
        let b1 = s[p + 1];
        if (CHAR_FLAGS[b0 as usize] & F_CONS) == 0 || (CHAR_FLAGS[b1 as usize] & F_CONS) == 0 {
            return -1;
        }
        if (INITIAL_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) == 0 {
            return -1;
        }
        if self.r_consonant(s, pos + 2) < 0 {
            pos + 2
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_nucleus(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p >= len || (CHAR_FLAGS[s[p] as usize] & F_VY) == 0 {
            return -1;
        }
        if p + 1 >= len || (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 {
            return pos + 1;
        }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 {
            return if is_d_pair(s[p], s[p + 1]) {
                pos + 2
            } else {
                -1
            };
        }
        let n = self.vy_cache.eval(s, p).4;
        if n != 0 {
            pos + n
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_glide(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let p = pos as usize;
        let len = s.len();
        if p + 1 >= len {
            return -1;
        }
        let c0 = s[p] | 32;
        if c0 != b'i' && c0 != b'u' {
            return -1;
        }
        if (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 {
            return -1;
        }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 {
            return pos + 1;
        }
        if self.vy_cache.eval(s, p).5 {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_falling_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let p = pos as usize;
        let len = s.len();
        if p + 1 >= len || !is_fd_pair(s[p], s[p + 1]) {
            return -1;
        }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 {
            return pos + 2;
        }
        if self.vy_cache.eval(s, p).2 {
            pos + 2
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p >= len || (CHAR_FLAGS[s[p] as usize] & F_VOWEL) == 0 {
            return -1;
        }
        if p + 1 >= len || (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 {
            return pos + 1;
        }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 {
            return -1;
        }
        if self.vy_cache.eval(s, p).0 {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_y(&mut self, s: &[u8], pos: i32) -> i32 {
        self.vy_cache.count(1);
        let p = pos as usize;
        let len = s.len();
        if p >= len || (s[p] | 32) != b'y' {
            return -1;
        }
        if p + 1 >= len || (CHAR_FLAGS[s[p + 1] as usize] & F_VY) == 0 {
            return pos + 1;
        }
        // A following y always satisfies !(!y nucleus): if that y
        // fails, its nucleus must fail too. No suffix DP is needed.
        if (s[p + 1] | 32) == b'y' {
            return pos + 1;
        }
        if p + 2 >= len || (CHAR_FLAGS[s[p + 2] as usize] & F_VY) == 0 {
            return -1;
        }
        if self.vy_cache.eval(s, p).1 {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_cluster(&mut self, s: &[u8], pos: i32) -> i32 {
        let c1 = self.r_consonant(s, pos);
        if c1 < 0 {
            return -1;
        }
        let mut cur = self.r_consonant(s, c1);
        if cur < 0 {
            return -1;
        }
        loop {
            let n = self.r_consonant(s, cur);
            if n < 0 {
                return cur;
            }
            cur = n;
        }
    }
    #[inline(always)]
    pub(crate) fn r_consonant(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len {
            return -1;
        }
        if s[p] == b',' {
            p += 1;
            if p >= len {
                return -1;
            }
        }
        let b0 = s[p];
        if (CHAR_FLAGS[b0 as usize] & F_CONS) == 0 {
            return -1;
        }
        if p + 1 < len {
            let b1 = s[p + 1];
            if (CHAR_FLAGS[b1 as usize] & F_CONS) != 0 {
                if (FORBIDDEN_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) != 0 {
                    return -1;
                }
                if (b0 | 32) == b'n' && p + 2 < len {
                    let c1 = b1 | 32;
                    let c2 = s[p + 2] | 32;
                    if (c1 == b'd' && (c2 == b'j' || c2 == b'z'))
                        || (c1 == b't' && (c2 == b'c' || c2 == b's'))
                    {
                        return -1;
                    }
                }
            }
        }
        (p + 1) as i32
    }
    #[inline(always)]
    pub(crate) fn r_syllabic(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && (CHAR_FLAGS[s[p] as usize] & F_SYLLABIC) != 0 {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_h(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len {
            return -1;
        }
        if s[p] == b',' {
            p += 1;
            if p >= len {
                return -1;
            }
        }
        if (CHAR_FLAGS[s[p] as usize] & F_H) == 0 {
            return -1;
        }
        let next = (p + 1) as i32;
        if self.r_nucleus(s, next) >= 0 {
            next
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_stressed(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && (CHAR_FLAGS[s[p] as usize] & F_STRESSED) != 0 {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_post_word(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p >= s.len() {
            return pos;
        }
        if (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
            return self.r_pause(s, pos);
        }
        self.r_post_word_slow(s, pos)
    }
    #[inline(never)]
    pub(crate) fn r_post_word_slow(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        let len = s.len();
        if p >= len {
            // r_post_word と同じ結果（負の位置は巨大な usize になり -1 を返す）。
            return pos;
        }
        let b0 = s[p];
        let f0 = CHAR_FLAGS[b0 as usize];
        if (f0 & F_CONS) != 0 && p + 1 < len {
            let b1 = s[p + 1];
            if (CHAR_FLAGS[b1 as usize] & F_CONS) != 0
                && (FORBIDDEN_PAIR_MASK[(b0 & 31) as usize] & (1u32 << (b1 & 31))) == 0
            {
                let mut scan = p + 2;
                let mut v = 0u32;
                while scan < len {
                    let fs = CHAR_FLAGS[s[scan] as usize];
                    if (fs & F_SPACE) != 0 {
                        break;
                    }
                    if (fs & F_VOWEL) != 0 {
                        v += 1;
                    }
                    scan += 1;
                }
                if v < 2 {
                    let mut last = scan;
                    if scan < len {
                        while last > p && s[last - 1] == b',' {
                            last -= 1;
                        }
                    }
                    if last == p || (CHAR_FLAGS[s[last - 1] as usize] & F_CONS) == 0 {
                        return -1;
                    }
                }
            }
        }
        let memo_idx = Self::memo_idx(pos, 215);
        let memo_key = self.memo_key(pos, 215);
        if let Some(v) = self.memo_get(memo_idx, memo_key) {
            return v;
        }
        let mut res = self.r_pause(s, pos);
        if res < 0 && self.r_nucleus(s, pos) < 0 {
            let mark = self.ast_checkpoint();
            res = self.r_lojban_word(s, pos);
            if res < 0 {
                self.ast_restore(mark);
            }
        }
        if res > self.max_pos {
            self.max_pos = res;
        }
        self.memo_set(memo_idx, memo_key, res);
        res
    }
    #[inline(always)]
    pub(crate) fn r_pause(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        if p >= len {
            return pos;
        }
        while p < len && s[p] == b',' {
            p += 1;
        }
        if p < len && (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
            p += 1;
            while p < len && (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
                p += 1;
            }
            return p as i32;
        }
        -1
    }
    #[inline(always)]
    pub(crate) fn r_initial_spaces(&mut self, s: &[u8], pos: i32) -> i32 {
        let len = s.len();
        let mut p = pos as usize;
        let mut last_ok = -1i32;
        loop {
            while p < len && s[p] == b',' {
                p += 1;
            }
            if p < len && (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
                p += 1;
                last_ok = p as i32;
            } else {
                break;
            }
        }
        last_ok
    }
    #[inline(always)]
    pub(crate) fn r_spaces(&mut self, s: &[u8], pos: i32) -> i32 {
        let n = self.r_initial_spaces(s, pos);
        if n > pos {
            let p = n as usize;
            if p >= s.len() || (s[p] | 32) != b'y' {
                return n;
            }
        } else {
            let p = pos as usize;
            if p >= s.len() || (s[p] | 32) != b'y' {
                return -1;
            }
        }
        self.r_spaces_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_space_char(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && (CHAR_FLAGS[s[p] as usize] & F_SPACE) != 0 {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_EOF(&mut self, s: &[u8], pos: i32) -> i32 {
        if (pos as usize) >= s.len() {
            pos
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_BAhE_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bahe {
            return -1;
        }
        self.r_BAhE_clause_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_BY_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_pre && pos > self.last_bu {
            let (sid, end) = self.classify_selmao(s, pos);
            if sid != SELMAO_BY {
                return -1;
            }
            return self.finish_selmao_clause(s, pos, end, 11);
        }
        self.r_BY_clause_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_bu_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos > self.last_bu {
            return -1;
        }
        self.r_bu_clause_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_Y_clause(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p >= s.len() || (s[p] | 32) != b'y' {
            return -1;
        }
        self.r_Y_clause_slow(s, pos)
    }
}
