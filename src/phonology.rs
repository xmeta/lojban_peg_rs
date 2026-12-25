//! 手書き最適化された音韻論・形態素規則・Trie トークン分類器・共通句評価ヘルパ。

#![allow(non_snake_case)]

use crate::tables::{
    at, cf, could_start_indicator, has_2_vowels_in_word, is_fd_pair, is_sibilant_byte,
    is_vy_run_byte, pair_mask, selmao::*, skip_commas, FORBIDDEN_PAIR_MASK, F_CONS, F_H, F_SPACE,
    F_STRESSED, F_SYLLABIC, F_VOWEL, F_VY, INITIAL_PAIR_MASK, TRIE_NODES, TRIE_ROOT, TRIE_SYM,
};
use crate::{LojbanParser, Mode};

impl LojbanParser {
    /// 位置 `pos` の語が 121 selma'o のどれに属するかを一括判定し、直近 1 位置キャッシュに保持する。
    /// 戻り値: `(selmao_id: 0=非該当 / 1..=121, end_pos)`
    #[inline(always)]
    pub(crate) fn classify_selmao(&mut self, s: &[u8], pos: i32) -> (u8, i32) {
        let t = pos as usize & (crate::TOK_SLOTS - 1);
        if let Some(&(g, p, sid, end)) = self.tok.get(t) {
            #[cfg(test)] // no_memo のビット 2：トークンキャッシュを無効にする
            let g = if self.no_memo & 2 != 0 { u32::MAX } else { g };
            if g == self.gen && p == pos {
                return (sid, end);
            }
        }
        self.classify_selmao_slow(s, pos)
    }

    #[inline(never)]
    fn classify_selmao_slow(&mut self, s: &[u8], pos: i32) -> (u8, i32) {
        let p = pos as usize;
        let len = s.len();
        if p >= len {
            self.tok_store(pos, 0, -1);
            return (0, -1);
        }
        // 語の中の文字の前にはコンマを置ける（`comma* [x]`、#81）。
        let p0 = skip_commas(s, p);
        let b0 = at(s, p0);
        let mut node = TRIE_ROOT.get(usize::from(b0)).map_or(0, |&n| n.into());
        let mut res_sid: u8 = 0;
        let mut res_end: i32 = -1;

        if node != 0 {
            let mut cur = if (b0 | 32) == b'y' {
                self.r_y(s, pos)
            } else {
                p0 as i32 + 1
            };
            if cur >= 0 {
                // 同一開始位置の候補を短い順に積み、最長候補から順に post_word + cmavo を検証する
                let mut cands = [(0u8, 0i32); 8];
                let mut ncand = 0usize;
                while let Some(&tn) = TRIE_NODES.get(node) {
                    if tn.selmao != 0 {
                        if let Some(slot) = cands.get_mut(ncand) {
                            *slot = (tn.selmao, cur);
                            ncand += 1;
                        }
                    }
                    if tn.has_child == 0 {
                        break;
                    }
                    let cp = skip_commas(s, cur as usize);
                    if cp >= len {
                        break;
                    }
                    let sym: usize = TRIE_SYM
                        .get(usize::from(at(s, cp)))
                        .map_or(7, |&x| x.into());
                    if sym >= 7 {
                        break;
                    }
                    let nxt = tn.next.get(sym).map_or(0, |&x| usize::from(x));
                    if nxt == 0 {
                        break;
                    }
                    let next_cur = if sym < 5 {
                        cp as i32 + 1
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
                        let Some(&(sid, end)) = cands.get(k) else {
                            continue;
                        };
                        // PEG: &cmavo (long / short) &post_word commits to
                        // the first matching spelling, even if the boundary
                        // subsequently fails. The generator verifies that
                        // same-class strict prefixes occur longest first.
                        // Other classes remain independent candidates.
                        let longer = cands.get(k + 1..ncand).unwrap_or_default();
                        if longer.iter().any(|&(long_sid, _)| long_sid == sid) {
                            continue;
                        }
                        let eu = end as usize;
                        if eu == len || (cf(at(s, eu)) & F_SPACE) != 0 {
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
        } else if self.mode == Mode::Camxes {
            return self.classify_digit(s, pos);
        }

        // GOhA の例外 5 語: &gismu (broda / brode / brodi / brodo / brodu) &post_word
        if res_sid == 0 && (b0 | 32) == b'b' {
            let p1 = skip_commas(s, p0 + 1);
            let p2 = skip_commas(s, p1 + 1);
            let p3 = skip_commas(s, p2 + 1);
            let p4 = skip_commas(s, p3 + 1);
            if (at(s, p1) | 32) == b'r'
                && (at(s, p2) | 32) == b'o'
                && (at(s, p3) | 32) == b'd'
                && (cf(at(s, p4)) & F_VOWEL) != 0
            {
                let end = p4 as i32 + 1;
                let saved_ast = self.ast_mode;
                self.ast_mode = false;
                let ok = self.r_gismu(s, pos) >= 0 && self.r_post_word(s, end) >= 0;
                self.ast_mode = saved_ast;
                if ok {
                    res_sid = SELMAO_GOhA;
                    res_end = end;
                }
            }
        }

        self.tok_store(pos, res_sid, res_end);
        (res_sid, res_end)
    }

    /// camxes モードで、どの綴りの表にも入らない文字から始まる語の分類。
    /// `PA <- &cmavo (… / digit) &post_word`（#80）。
    #[inline(never)]
    fn classify_digit(&mut self, s: &[u8], pos: i32) -> (u8, i32) {
        let saved_ast = self.ast_mode;
        self.ast_mode = false;
        let end = self.r_digit(s, pos);
        // `r_cmavo` は同じ終わりで `&post_word` も確かめる。
        let ok = end >= 0 && self.r_cmavo(s, pos) >= 0;
        self.ast_mode = saved_ast;
        let res = if ok { (SELMAO_PA, end) } else { (0, -1) };
        self.tok_store(pos, res.0, res.1);
        res
    }

    /// トークン分類キャッシュの `pos` のスロットに結果を書く。
    #[inline(always)]
    fn tok_store(&mut self, pos: i32, sid: u8, end: i32) {
        let t = pos as usize & (crate::TOK_SLOTS - 1);
        if let Some(slot) = self.tok.get_mut(t) {
            *slot = (self.gen, pos, sid, end);
        }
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
        if !self.charge_work() {
            return -1;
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
                // 先頭のコンマは could_start_indicator が可能と判定する（#81）。
                let p = cur as usize;
                if p >= s.len() || ((at(s, p) | 32) != b'y' && !could_start_indicator(s, cur)) {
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
        while scan < len && (cf(at(s, scan)) & F_SPACE) == 0 {
            scan += 1;
        }
        // 走査したバイト数を作業量に数える（空白のない長い入力での反復走査を予算で止める）。
        if !self.charge_scan(scan - start) {
            return -1;
        }
        let mut last = scan;
        if scan < len || self.mode == Mode::Camxes {
            while last > start && at(s, last - 1) == b',' {
                last -= 1;
            }
        }
        if last == start || (cf(at(s, last - 1)) & F_CONS) == 0 {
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
        // CLL 3.3: アポストロフィ（h）は母音の間だけに置く。子音の直後には来ない。
        if c >= 0 && self.r_pause(s, c) < 0 && self.r_h(s, c) < 0 {
            return c;
        }
        self.r_digit(s, pos)
    }
    /// camxes モードの `digit <- comma* [0-9] !h !nucleus`（#80）。peg モードでは失敗する。
    #[inline(always)]
    pub(crate) fn r_digit(&mut self, s: &[u8], pos: i32) -> i32 {
        if self.mode == Mode::Peg {
            return -1;
        }
        self.camxes_digit(s, pos)
    }
    #[inline(never)]
    fn camxes_digit(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1;
        }
        let p = skip_commas(s, pos as usize);
        if !at(s, p).is_ascii_digit() {
            return -1;
        }
        let end = p as i32 + 1;
        if self.r_h(s, end) < 0 && self.r_nucleus(s, end) < 0 {
            end
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_cmevla_forbidden(&mut self, s: &[u8], pos: i32) -> i32 {
        // (l a i / l a / d o i) !nucleus。文字の前のコンマは飛ばす。
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p0 = skip_commas(s, pos as usize);
        let p1 = skip_commas(s, p0 + 1);
        let p2 = skip_commas(s, p1 + 1);
        let c0 = at(s, p0) | 32;
        let c1 = at(s, p1) | 32;
        let c2 = at(s, p2) | 32;
        let end = if c0 == b'l' && c1 == b'a' {
            if c2 == b'i' {
                p2 + 1
            } else {
                p1 + 1
            }
        } else if c0 == b'd' && c1 == b'o' && c2 == b'i' {
            p2 + 1
        } else {
            return -1;
        };
        let end = end as i32;
        if self.r_nucleus(s, end) < 0 {
            end
        } else {
            -1
        }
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
        let p = pos as usize;
        let len = s.len();
        if p.saturating_add(5) <= len {
            let b0 = at(s, p);
            let f0 = cf(b0);
            if (f0 & F_CONS) != 0 {
                // 5文字小文字 + 空白/EOF の高速パス（全実在gismuの99%以上を一撃認識）
                if p + 5 == len || (cf(at(s, p + 5)) & F_SPACE) != 0 {
                    let b1 = at(s, p + 1);
                    let b2 = at(s, p + 2);
                    let b3 = at(s, p + 3);
                    let b4 = at(s, p + 4);
                    let f1 = cf(b1);
                    let f2 = cf(b2);
                    let f3 = cf(b3);
                    let f4 = cf(b4);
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
                                && (pair_mask(&INITIAL_PAIR_MASK, b0) & (1u32 << (b1 & 31))) != 0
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
                                && (pair_mask(&FORBIDDEN_PAIR_MASK, b2) & (1u32 << (b3 & 31))) == 0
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
        self.r_h(s, pos)
    }

    #[inline(always)]
    pub(crate) fn r_c_or_v(&mut self, s: &[u8], pos: i32) -> i32 {
        let r = self.r_consonant(s, pos);
        if r >= 0 {
            return r;
        }
        // `a / e / i / o / u`: one vowel letter, without the `!nucleus` of `vowel` (#81).
        if pos < 0 {
            return -1;
        }
        let p = skip_commas(s, pos as usize);
        if (cf(at(s, p)) & F_VOWEL) != 0 {
            p as i32 + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_CMAVO_impl(&mut self, s: &[u8], pos: i32) -> i32 {
        let end = self.r_cmavo_form(s, pos);
        if end < 0 {
            return -1;
        }
        let eu = end as usize;
        if (eu == s.len() || (cf(at(s, eu)) & F_SPACE) != 0) && (end - pos) < 7 {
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
        if !self.charge_work() {
            return -1;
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
                if (cf(at(s, skip_commas(s, cur as usize))) & F_STRESSED) == 0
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
            self.r_digit(s, pos)
        }
    }
    #[inline(always)]
    pub(crate) fn r_onset(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if p >= s.len() {
            return pos; // 空の onset（`!consonant !glide`）
        }
        let pi = p as i32;
        let b = at(s, p);
        if (cf(b) & F_H) != 0 {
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
        let r = self.r_initial(s, pi);
        if r >= 0 {
            return r;
        }
        // 空の onset: `!consonant !glide`（わたり音は上で失敗している）。コンマは消費しない
        if self.r_consonant(s, pi) < 0 {
            pos
        } else {
            -1
        }
    }

    #[inline(always)]
    pub(crate) fn r_initial(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        if (cf(at(s, skip_commas(s, pos as usize))) & F_CONS) == 0 {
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
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if p.saturating_add(2) >= s.len() || !is_sibilant_byte(at(s, p)) {
            return -1;
        }
        let p1 = self.r_consonant(s, pos);
        if p1 < 0 {
            return -1;
        }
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
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p0 = skip_commas(s, pos as usize);
        let mut p1 = p0 + 1;
        if at(s, p1) == b',' {
            p1 = skip_commas(s, p1);
        }
        let b0 = at(s, p0);
        let b1 = at(s, p1);
        if (cf(b0) & F_CONS) == 0 || (cf(b1) & F_CONS) == 0 {
            return -1;
        }
        if (pair_mask(&INITIAL_PAIR_MASK, b0) & (1u32 << (b1 & 31))) == 0 {
            return -1;
        }
        let end = p1 as i32 + 1;
        if self.r_consonant(s, end) < 0 {
            end
        } else {
            -1
        }
    }

    #[inline(always)]
    pub(crate) fn r_nucleus(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        let len = s.len();
        if p >= len || (cf(at(s, p)) & F_VY) == 0 {
            return -1;
        }
        let b1 = at(s, p + 1);
        if !is_vy_run_byte(b1) {
            return p as i32 + 1;
        }
        if b1 != b',' && !is_vy_run_byte(at(s, p + 2)) {
            return if is_fd_pair(at(s, p), b1) {
                p as i32 + 2
            } else {
                -1
            };
        }
        match self.vy_cache.eval(s, p).4 {
            1 => p as i32 + 1,
            2 => skip_commas(s, p + 1) as i32 + 1,
            _ => -1,
        }
    }

    #[inline(always)]
    pub(crate) fn r_glide(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        let c0 = at(s, p) | 32;
        if c0 != b'i' && c0 != b'u' {
            return -1;
        }
        let b1 = at(s, p + 1);
        if !is_vy_run_byte(b1) {
            return -1;
        }
        if b1 != b',' && !is_vy_run_byte(at(s, p + 2)) {
            return p as i32 + 1;
        }
        if self.vy_cache.eval(s, p).5 {
            p as i32 + 1
        } else {
            -1
        }
    }

    /// camxes モードで、子音の直後（`pos`）を調べる。呼び出しごとに展開すると大きくなるので、1 つにまとめる。
    #[inline(never)]
    fn glide_follows(&mut self, s: &[u8], pos: i32) -> bool {
        self.r_glide(s, pos) >= 0
    }

    #[inline(always)]
    pub(crate) fn r_falling_diphthong(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        let q = skip_commas(s, p + 1);
        if !is_fd_pair(at(s, p), at(s, q)) {
            return -1;
        }
        let end = q as i32 + 1;
        if !is_vy_run_byte(at(s, q + 1)) {
            return end;
        }
        if self.vy_cache.eval(s, p).2 {
            end
        } else {
            -1
        }
    }

    #[inline(always)]
    pub(crate) fn r_vowel(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if (cf(at(s, p)) & F_VOWEL) == 0 {
            return -1;
        }
        let b1 = at(s, p + 1);
        if !is_vy_run_byte(b1) {
            return p as i32 + 1;
        }
        if b1 != b',' && !is_vy_run_byte(at(s, p + 2)) {
            return -1;
        }
        if self.vy_cache.eval(s, p).0 {
            p as i32 + 1
        } else {
            -1
        }
    }

    #[inline(always)]
    pub(crate) fn r_y(&mut self, s: &[u8], pos: i32) -> i32 {
        self.vy_cache.count(1);
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if (at(s, p) | 32) != b'y' {
            return -1;
        }
        let b1 = at(s, p + 1);
        if !is_vy_run_byte(b1) {
            return p as i32 + 1;
        }
        // A following y always satisfies !(!y nucleus): if that y
        // fails, its nucleus must fail too. No suffix DP is needed.
        if (b1 | 32) == b'y' {
            return p as i32 + 1;
        }
        if b1 != b',' && !is_vy_run_byte(at(s, p + 2)) {
            return -1;
        }
        if self.vy_cache.eval(s, p).1 {
            p as i32 + 1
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
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        let b0 = at(s, p);
        if (cf(b0) & F_CONS) == 0 {
            return -1;
        }
        // !forbidden_triple !forbidden_pair: 次の文字（コンマを飛ばす）との対と三つ組。
        let p1 = skip_commas(s, p + 1);
        let b1 = at(s, p1);
        if (cf(b1) & F_CONS) != 0 {
            if (pair_mask(&FORBIDDEN_PAIR_MASK, b0) & (1u32 << (b1 & 31))) != 0 {
                return -1;
            }
            if (b0 | 32) == b'n' {
                let c1 = b1 | 32;
                let c2 = at(s, skip_commas(s, p1 + 1)) | 32;
                if (c1 == b'd' && (c2 == b'j' || c2 == b'z'))
                    || (c1 == b't' && (c2 == b'c' || c2 == b's'))
                {
                    return -1;
                }
            }
        } else if self.mode == Mode::Camxes && self.glide_follows(s, p as i32 + 1) {
            // camxes モード：子音の直後にわたり音は来ない（上流の各子音の `!glide`、#79）。
            return -1;
        }
        p as i32 + 1
    }

    #[inline(always)]
    pub(crate) fn r_syllabic(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if (cf(at(s, p)) & F_SYLLABIC) != 0 {
            p as i32 + 1
        } else {
            -1
        }
    }

    #[inline(always)]
    pub(crate) fn r_h(&mut self, s: &[u8], pos: i32) -> i32 {
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if (cf(at(s, p)) & F_H) == 0 {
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
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if (cf(at(s, p)) & F_STRESSED) != 0 {
            p as i32 + 1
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
        if (cf(at(s, p)) & F_SPACE) != 0 {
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
        let b0 = at(s, p);
        let f0 = cf(b0);
        if (f0 & F_CONS) != 0 && p + 1 < len {
            let b1 = at(s, p + 1);
            if (cf(b1) & F_CONS) != 0
                && (pair_mask(&FORBIDDEN_PAIR_MASK, b0) & (1u32 << (b1 & 31))) == 0
            {
                let mut scan = p + 2;
                let mut v = 0u32;
                while scan < len {
                    let fs = cf(at(s, scan));
                    if (fs & F_SPACE) != 0 {
                        break;
                    }
                    if (fs & F_VOWEL) != 0 {
                        v += 1;
                    }
                    scan += 1;
                }
                if !self.charge_scan(scan - p) {
                    return -1;
                }
                if v < 2 {
                    let mut last = scan;
                    if scan < len || self.mode == Mode::Camxes {
                        while last > p && at(s, last - 1) == b',' {
                            last -= 1;
                        }
                    }
                    if last == p || (cf(at(s, last - 1)) & F_CONS) == 0 {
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
        if !self.charge_work() {
            return -1;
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
        while p < len && at(s, p) == b',' {
            p += 1;
        }
        if p < len && (cf(at(s, p)) & F_SPACE) != 0 {
            p += 1;
            while p < len && (cf(at(s, p)) & F_SPACE) != 0 {
                p += 1;
            }
            return p as i32;
        }
        // camxes モード：`EOF <- comma* !.`。入力の終わりの前のコンマを読み飛ばす。
        if p >= len && self.mode == Mode::Camxes {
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
            while p < len && at(s, p) == b',' {
                p += 1;
            }
            if p < len && (cf(at(s, p)) & F_SPACE) != 0 {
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
        // y（その前にはコンマを置ける、#81）が続くときだけ Y_clause を試す。
        fn y_follows(s: &[u8], p: usize) -> bool {
            match at(s, p) | 32 {
                b'y' => true,
                b',' => (at(s, skip_commas(s, p)) | 32) == b'y',
                _ => false,
            }
        }
        let n = self.r_initial_spaces(s, pos);
        if n > pos {
            if !y_follows(s, n as usize) {
                return n;
            }
        } else if self.mode == Mode::Camxes || !y_follows(s, pos as usize) {
            // camxes モードの空白は `y` で始まらない（上流の `spaces <- !Y initial_spaces`）。
            return -1;
        }
        self.r_spaces_slow(s, pos)
    }
    #[inline(always)]
    pub(crate) fn r_space_char(&mut self, s: &[u8], pos: i32) -> i32 {
        let p = pos as usize;
        if p < s.len() && (cf(at(s, p)) & F_SPACE) != 0 {
            pos + 1
        } else {
            -1
        }
    }
    #[inline(always)]
    pub(crate) fn r_EOF(&mut self, s: &[u8], pos: i32) -> i32 {
        if (pos as usize) >= s.len() {
            return pos;
        }
        if self.mode == Mode::Camxes && skip_commas(s, pos as usize) >= s.len() {
            return s.len() as i32;
        }
        -1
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
        if pos < 0 {
            return -1; // 負の位置は失敗（INV-15）。usize への変換後の +1 を溢れさせない
        }
        let p = skip_commas(s, pos as usize);
        if p >= s.len() || (at(s, p) | 32) != b'y' {
            return -1;
        }
        self.r_Y_clause_slow(s, pos)
    }
}
