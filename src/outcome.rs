//! 解析の結果を型で区別する API（#48）。
//!
//! 消費位置・[`LojbanParser::limit_error`]・[`LojbanParser::ast_truncated`] を別々に確かめる
//! 既存の API に、1 つの値で受け取る入り口を加える。判定は既存の API と同じで、ヒープは使わない。

use crate::{AstEvent, LojbanParser, ParseLimit, StartRule};

/// 1 回の解析の結果。`A` は構文木の型で、記録しない解析では `()`。
///
/// ```
/// use lojban_peg_rs::{LojbanParser, Outcome, StartRule};
///
/// let mut parser = Box::new(LojbanParser::new());
/// match parser.parse_outcome("klama mi", StartRule::Gismu) {
///     Outcome::Accepted { .. } => println!("全体が gismu"),
///     Outcome::Partial { end, .. } => println!("先頭の {end} バイトだけが gismu"),
///     Outcome::Rejected => println!("文法上受理されない"),
///     Outcome::ResourceLimit(limit) => println!("判定できない: {limit:?}"),
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Outcome<A = ()> {
    /// 入力全体が受理された。
    Accepted { ast: A },
    /// 先頭の `end` バイトだけが受理された（`end` は入力長より小さい）。
    Partial { end: usize, ast: A },
    /// 文法によって拒否された。
    Rejected,
    /// 資源の上限で解析を打ち切った。文法上の受理・拒否は分からない。
    ResourceLimit(ParseLimit),
}

impl<A> Outcome<A> {
    /// 入力全体が受理されたか。部分一致と資源の上限も `false` なので、`false` は拒否とは限らない。
    #[inline]
    pub const fn is_accepted(&self) -> bool {
        matches!(self, Self::Accepted { .. })
    }
}

/// 受理された範囲の構文木。
#[derive(Clone, Debug)]
pub enum Ast<'a> {
    /// すべてのイベント。開始規則によっては、受理しても空のことがある（`CMAVO` など）。
    Events(AstEvents<'a>),
    /// 受理されたが、イベントが固定容量 [`AST_CAP`](crate::AST_CAP) に収まらなかった。
    Truncated,
}

/// 構文木の開始・終了イベントの列。
#[derive(Clone, Debug)]
pub struct AstEvents<'a>(core::slice::Iter<'a, [u32; 2]>);

impl Iterator for AstEvents<'_> {
    type Item = AstEvent;

    #[inline]
    fn next(&mut self) -> Option<AstEvent> {
        self.0.next().map(|&[tag, pos]| AstEvent::decode(tag, pos))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl ExactSizeIterator for AstEvents<'_> {}
impl core::iter::FusedIterator for AstEvents<'_> {}

impl LojbanParser {
    /// 解析の終了位置と停止の理由を [`Outcome`] にまとめる。
    fn outcome(&self, end: i32, len: usize) -> Outcome {
        if let Some(limit) = self.limit_error() {
            return Outcome::ResourceLimit(limit);
        }
        match usize::try_from(end) {
            Err(_) => Outcome::Rejected,
            Ok(end) if end == len => Outcome::Accepted { ast: () },
            Ok(end) => Outcome::Partial { end, ast: () },
        }
    }

    /// 文字列またはバイト列を解析し、結果を [`Outcome`] で返す（構文木は記録しない）。
    pub fn parse_outcome(&mut self, input: impl AsRef<[u8]>, rule: StartRule) -> Outcome {
        let input = input.as_ref();
        let end = self.parse_bytes(input, rule);
        self.outcome(end, input.len())
    }

    /// 文字列またはバイト列を解析し、結果を構文木つきの [`Outcome`] で返す。
    ///
    /// 構文木が容量を超えても、受理は受理のまま [`Ast::Truncated`] になる。
    ///
    /// ```
    /// use lojban_peg_rs::{Ast, LojbanParser, Outcome, StartRule};
    ///
    /// let mut parser = Box::new(LojbanParser::new());
    /// match parser.parse_ast_outcome("mi klama", StartRule::LojbanText) {
    ///     Outcome::Accepted { ast: Ast::Events(mut events) } => {
    ///         assert_eq!(events.next().and_then(|e| e.rule_name()), Some("text"));
    ///     }
    ///     Outcome::Accepted { ast: Ast::Truncated } => println!("受理。構文木は容量を超えた"),
    ///     other => panic!("{other:?}"),
    /// }
    /// ```
    pub fn parse_ast_outcome(
        &mut self,
        input: impl AsRef<[u8]>,
        rule: StartRule,
    ) -> Outcome<Ast<'_>> {
        let input = input.as_ref();
        let end = self.parse_bytes_ast(input, rule);
        let ast = if self.ast_truncated() {
            Ast::Truncated
        } else {
            Ast::Events(AstEvents(self.ast_slice().as_chunks::<2>().0.iter()))
        };
        match self.outcome(end, input.len()) {
            Outcome::Accepted { .. } => Outcome::Accepted { ast },
            Outcome::Partial { end, .. } => Outcome::Partial { end, ast },
            Outcome::Rejected => Outcome::Rejected,
            Outcome::ResourceLimit(limit) => Outcome::ResourceLimit(limit),
        }
    }
}
