//! 拒否された文の診断（#50）。形式と意味は `docs/DIAGNOSTICS.md`。
//!
//! 通常の解析には何も足さない。拒否された入力を `diagnose` に渡したときだけ、解析し直して調べる。

use crate::tables::{at, cf, F_SPACE};
use crate::{LojbanParser, ParseLimit, StartRule};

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
    /// 原因の部分の終わり（後ろの空白を含まない）。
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
            self.locate(input)
        };
        match self.limit_error() {
            Some(limit) => Err(limit),
            None => Ok(found),
        }
    }

    /// 直前に拒否した入力について、読めた範囲の後ろから、最初の原因を探す。
    fn locate(&mut self, s: &[u8]) -> Option<Diagnosis> {
        // `text` は、文として読めるところまで読んで成功する。後ろの EOF だけが失敗している。
        let read_to = self.r_text(s, 0).max(0);
        let mut first = None;
        let mut pos = read_to;
        let (cause, start, end) = loop {
            pos = self.r_spaces(s, pos).max(pos);
            if pos as usize >= s.len() {
                // 語はすべて読める。最初の語から先が、文の続きにならない。
                let (start, end) = first?;
                break (Cause::Unexpected, start, end);
            }
            let quote = self.r_quote_word(s, pos);
            let word = if quote > pos {
                quote
            } else {
                self.r_any_word(s, pos)
            };
            if word <= pos {
                break (Cause::NotAWord, pos, chunk_end(s, pos));
            }
            if quote <= pos {
                let opener = self
                    .r_ZO(s, pos)
                    .max(self.r_ZOI(s, pos))
                    .max(self.r_LOhU(s, pos));
                if opener > pos {
                    break (Cause::OpenQuote, pos, opener);
                }
            }
            first.get_or_insert((pos, word));
            pos = word;
        };
        let bytes = s.get(start as usize..end as usize)?;
        let blank = bytes.iter().rev().take_while(|&&b| cf(b) & F_SPACE != 0);
        Some(Diagnosis {
            cause,
            start: start as usize,
            end: end as usize - blank.count(),
            read_to: read_to as usize,
        })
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
