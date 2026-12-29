//! 拒否された文の診断（#50）。形式と意味は `docs/DIAGNOSTICS.md`。
//!
//! 通常の解析には何も足さない。拒否された入力を `diagnose` に渡したときだけ、解析し直して調べる。

use crate::tables::selmao::SELMAO_FAhO;
use crate::tables::{at, cf, skip_commas, F_SPACE};
use crate::{LojbanParser, Mode, ParseLimit, StartRule};

/// 文が拒否された原因。どれも、文法の規則で確かめた事実で、直し方の推測ではない。
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// 範囲の部分は、ロジバンの語の並びとして読めない。
    NotAWord,
    /// 範囲の語（`zo`・`zoi`・`lo'u` など）が始める引用が、入力の終わりまでに完成しない。
    OpenQuote,
    /// 範囲の語から先を、`read_to` までの文の続きとして読めない。
    Unexpected,
}

impl Cause {
    /// JSON などで使う名前。
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotAWord => "not_a_word",
            Self::OpenQuote => "open_quote",
            Self::Unexpected => "unexpected",
        }
    }
}

/// 拒否された文の診断。位置はすべてバイト単位。
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Diagnosis {
    /// 原因。
    pub cause: Cause,
    /// 原因の部分の始まり。
    pub start: usize,
    /// 原因の部分の終わり（後ろの空白・コンマ・ためらいの `y` を含まない）。
    pub end: usize,
    /// 入力の先頭から、文（規則 `text`）として読めた範囲の終わり。`start` より後ろにはならない。
    pub read_to: usize,
}

impl LojbanParser {
    /// 文を `lojban_text` として解析し、拒否されたときに原因と位置を調べる。
    ///
    /// 受理なら `Ok(None)`、資源の上限で調べきれなければ `Err` を返す。
    /// 解析を 1 回と、読めなかった部分の語の走査を行う。構文木は残らない。
    ///
    /// ```
    /// use lojban_peg_rs::{Cause, LojbanParser};
    ///
    /// let mut parser = Box::new(LojbanParser::new());
    /// let found = parser.diagnose("mi klama le bantcu").unwrap().unwrap();
    /// assert_eq!(found.cause, Cause::NotAWord);
    /// assert_eq!((found.read_to, found.start, found.end), (9, 12, 18));
    /// assert_eq!(parser.diagnose("mi klama"), Ok(None));
    /// ```
    pub fn diagnose(&mut self, input: impl AsRef<[u8]>) -> Result<Option<Diagnosis>, ParseLimit> {
        let input = input.as_ref();
        let end = self.parse_bytes(input, StartRule::LojbanText);
        let found = if end >= 0 || self.limit_error().is_some() {
            None
        } else {
            Some(self.locate(input))
        };
        match self.limit_error() {
            Some(limit) => Err(limit),
            None => Ok(found),
        }
    }

    /// 直前に拒否した入力について、読めた範囲の後ろから、最初の原因を探す。
    fn locate(&mut self, s: &[u8]) -> Diagnosis {
        // `text` は、文として読めるところまで読んで成功する。後ろの EOF だけが失敗している。
        let read_to = self.r_text(s, 0).max(0);
        // 走査で最初に読めた語。
        let mut first = None;
        let mut pos = read_to;
        let (cause, start, end) = loop {
            pos = self.r_spaces(s, pos).max(pos);
            // 引用と、`zei`・`bu` でつないだ語は、中を調べずに飛ばす。
            let mut unit = self
                .r_zei_clause(s, pos)
                .max(self.r_bu_clause(s, pos))
                .max(self.r_quote_word(s, pos));
            let mut stop = self.r_EOF(s, pos) >= 0;
            // 消去の範囲を調べるのは `fa'o` の位置だけにする（語ごとに調べると 2 乗の時間がかかる）。
            if unit <= pos && self.classify_selmao(s, pos).0 == SELMAO_FAhO {
                // 消された `fa'o` は、一緒に消された語（どれも読める）ごと飛ばす（camxes モードでは消えない）。
                // 文を終える `fa'o` の後ろには何を書いてもよいので、調べない。
                // peg モードでは、直後に ZEI や BU が続く `fa'o` は、複合語が完成しなくても文を終えない。
                if self.mode == Mode::Peg {
                    unit = self.r_sa_clause(s, pos).max(self.r_si_clause(s, pos));
                }
                stop |= unit <= pos && self.r_FAhO_clause(s, pos) > pos;
            }
            if stop {
                // ここまでの語はすべて読める。最初の語から先が、文の続きにならない。
                let start = first.unwrap_or(pos);
                break (Cause::Unexpected, start, self.word_end(s, start));
            }
            let next = if unit > pos {
                unit
            } else {
                let opener = self
                    .r_ZO(s, pos)
                    .max(self.r_ZOI(s, pos))
                    .max(self.r_LOhU(s, pos));
                let word = self.r_any_word(s, pos);
                if word <= pos {
                    break (Cause::NotAWord, pos, chunk_end(s, pos));
                }
                if opener > pos {
                    break (Cause::OpenQuote, pos, opener);
                }
                word
            };
            first.get_or_insert(pos);
            pos = next;
        };
        // 語の前のコンマは語に含めない。
        let end = end as usize;
        let word = skip_commas(s, start as usize);
        Diagnosis {
            cause,
            start: if word < end { word } else { start as usize },
            end,
            read_to: read_to as usize,
        }
    }

    /// `pos` で始まる 1 語の終わり。後ろの空白・コンマ・ためらいの `y` を含まない。
    fn word_end(&mut self, s: &[u8], pos: i32) -> i32 {
        // `y` だけの語（`yy bu` など）は、`lojban_word` では最初の `y` までしか読めない。
        let word = self
            .r_lojban_word(s, pos)
            .max(self.repeat(s, pos, Self::r_y).0);
        if word > pos {
            word
        } else {
            chunk_end(s, pos)
        }
    }
}

/// `pos` から次の空白（なければ入力の終わり）まで。
fn chunk_end(s: &[u8], pos: i32) -> i32 {
    let mut end = pos as usize;
    while end < s.len() && cf(at(s, end)) & F_SPACE == 0 {
        end += 1;
    }
    end as i32
}
