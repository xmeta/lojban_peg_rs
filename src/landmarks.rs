//! 走査で通った語の位置を固定長で覚え、同じ範囲を走査し直さないための表（#122、#123）。

/// 一度に覚える語の数。
pub(crate) const MARKS: usize = 64;

/// 覚えた語の位置（昇順）。
#[derive(Clone, Copy)]
pub(crate) struct Marks {
    at: [i32; MARKS],
    len: usize,
}

impl Marks {
    pub(crate) const EMPTY: Self = Self {
        at: [0; MARKS],
        len: 0,
    };
    pub(crate) fn clear(&mut self) {
        self.len = 0;
    }
    fn known(&self) -> &[i32] {
        self.at.get(..self.len).unwrap_or(&[])
    }
    pub(crate) fn find(&self, pos: i32) -> Option<usize> {
        self.known().binary_search(&pos).ok()
    }
    /// `pos` より後ろで覚えている語の数。
    pub(crate) fn after(&self, pos: i32) -> usize {
        self.known().iter().filter(|&&q| q > pos).count()
    }
}

/// `sa_word`・`LOhU` の中の語が続く範囲。覚えた語のどこから始めても `end` で終わる。
#[derive(Clone, Copy)]
pub(crate) struct WordRun {
    pub(crate) marks: Marks,
    pub(crate) end: i32,
}

impl WordRun {
    pub(crate) const EMPTY: Self = Self {
        marks: Marks::EMPTY,
        end: 0,
    };
}

/// `WordRun` の種類。
pub(crate) const RUN_SA: usize = 0;
pub(crate) const RUN_LOHU: usize = 1;
/// 最後の SA より後ろから始めた `sa_word` の並び。SA の前の並びと交互に走査するので、枠を分ける。
pub(crate) const RUN_AFTER_SA: usize = 2;
/// `pre_clause` の `BAhE_clause*` の並び（#126）。
pub(crate) const RUN_BAHE: usize = 3;
/// `number`・`lerfu_string` の 2 語目以降（`(PA_clause / lerfu_word)*`）の並び（#127）。
pub(crate) const RUN_LERFU: usize = 4;
pub(crate) const RUNS: usize = 5;

/// 走査中に、通った（SI の走査では、開いたままの）語を外側から順に覚える。
///
/// 枠が足りなくなったら、外側の半分は全部、残りは等間隔に間引いて覚える。間引いた語の間は
/// 後で走査し直すが、次に覚えている語で止まるので、終わりまで走査し直すことはない。
pub(crate) struct Landmarks {
    marks: Marks,
    room: usize,
    stride: usize,
}

impl Landmarks {
    /// 前の走査の `behind` 語を残し、空いた枠を使う。
    pub(crate) fn new(behind: usize) -> Self {
        Self {
            marks: Marks::EMPTY,
            room: MARKS.saturating_sub(behind).max(8),
            stride: 1,
        }
    }
    /// `index` 番目の枠に入る語の深さ。
    fn depth(&self, index: usize) -> usize {
        let dense = self.room / 2;
        index.min(dense) + index.saturating_sub(dense) * self.stride
    }
    /// 深さ `depth` の語が `pos` で始まる。
    pub(crate) fn push(&mut self, depth: usize, pos: i32) {
        if self.marks.len >= self.room && depth == self.depth(self.marks.len) {
            let dense = self.room / 2;
            let marks = &mut self.marks;
            let mut len = dense;
            for from in (dense..marks.len).step_by(2) {
                if let Some(&q) = marks.at.get(from) {
                    if let Some(slot) = marks.at.get_mut(len) {
                        *slot = q;
                        len += 1;
                    }
                }
            }
            marks.len = len;
            self.stride = self.stride.saturating_mul(2);
        }
        if depth == self.depth(self.marks.len) {
            if let Some(slot) = self.marks.at.get_mut(self.marks.len) {
                *slot = pos;
                self.marks.len += 1;
            }
        }
    }
    /// 深さ `depth` 以上の語を取り除く（SI で閉じた語）。
    pub(crate) fn close(&mut self, depth: usize) {
        while self.marks.len > 0 && self.depth(self.marks.len - 1) >= depth {
            self.marks.len -= 1;
        }
    }
    /// 見つけた語の後ろに、前から分かっている `old` の `known` 番目以降を続ける。
    pub(crate) fn join(self, old: &Marks, known: Option<usize>) -> Marks {
        let mut marks = self.marks;
        let rest = known.and_then(|from| old.known().get(from..));
        for (slot, &q) in marks.at.iter_mut().skip(marks.len).zip(rest.unwrap_or(&[])) {
            *slot = q;
            marks.len += 1;
        }
        marks
    }
}
