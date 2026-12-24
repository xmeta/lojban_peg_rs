//! Parser invariants shared by the robustness tests and the fuzz target (#44).
//!
//! Every check compares a long-lived parser, which keeps whatever state earlier
//! inputs and resource-limit hits left behind, with a fresh parser.
#![allow(dead_code)]
use lojban_peg_rs::{ast_rule_name, LojbanParser, Mode, ParseLimit, StartRule};

/// The grammar modes (#96); every sequence is checked in each of them.
pub const MODES: [Mode; 2] = [Mode::Peg, Mode::Camxes];

pub fn parser_in(mode: Mode) -> Box<LojbanParser> {
    let mut parser = Box::new(LojbanParser::new());
    parser.set_mode(mode);
    parser
}

pub const RULES: [StartRule; 7] = [
    StartRule::LojbanText,
    StartRule::Lujvo,
    StartRule::Fuhivla,
    StartRule::Gismu,
    StartRule::Brivla,
    StartRule::Cmevla,
    StartRule::Cmavo,
];

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub end: i32,
    pub max_pos: i32,
    pub limit: Option<ParseLimit>,
    pub ast_end: i32,
    pub ast_limit: Option<ParseLimit>,
    pub ast_truncated: bool,
    pub ast: Vec<u32>,
}

pub fn run(parser: &mut LojbanParser, input: &[u8], rule: StartRule) -> Outcome {
    let end = parser.parse_bytes(input, rule);
    let max_pos = parser.max_pos();
    let limit = parser.limit_error();
    let ast_end = parser.parse_bytes_ast(input, rule);
    Outcome {
        end,
        max_pos,
        limit,
        ast_end,
        ast_limit: parser.limit_error(),
        ast_truncated: parser.ast_truncated(),
        ast: parser.ast_slice().to_vec(),
    }
}

/// Structural check of a `(rule_id << 1 | exit, pos)` event tape for a match of `0..end`.
pub fn check_ast(events: &[u32], end: u32) -> Result<(), String> {
    if !events.len().is_multiple_of(2) {
        return Err(format!("odd tape length {}", events.len()));
    }
    let mut stack: Vec<(u32, u32)> = Vec::new();
    let mut last = 0u32;
    for (i, &[tag, pos]) in events.as_chunks::<2>().0.iter().enumerate() {
        let id = tag >> 1;
        if ast_rule_name(id).is_none() {
            return Err(format!("event {i}: unknown rule id {id}"));
        }
        if pos < last || pos > end {
            return Err(format!("event {i}: position {pos} outside {last}..={end}"));
        }
        last = pos;
        if tag & 1 == 0 {
            stack.push((id, pos));
        } else {
            match stack.pop() {
                Some((open, _)) if open == id => {}
                Some((open, _)) => return Err(format!("event {i}: exit of {id} closes {open}")),
                None => return Err(format!("event {i}: exit of {id} without enter")),
            }
        }
    }
    if !stack.is_empty() {
        return Err(format!("{} unclosed rules", stack.len()));
    }
    Ok(())
}

pub fn check_outcome(
    input: &[u8],
    rule: StartRule,
    got: &Outcome,
    fresh: &Outcome,
) -> Result<(), String> {
    let len = input.len() as i32;
    for (name, end) in [("end", got.end), ("ast_end", got.ast_end)] {
        if end != -1 && !(0..=len).contains(&end) {
            return Err(format!("{name} {end} outside -1 or 0..={len}"));
        }
    }
    if got.max_pos > len {
        return Err(format!("max_pos {} > len {len}", got.max_pos));
    }
    if got != fresh {
        return Err(format!(
            "reused parser differs from fresh parser: {got:?} vs {fresh:?}"
        ));
    }
    if got.limit.is_none() && got.ast_limit.is_none() && got.end != got.ast_end {
        return Err(format!("plain end {} != AST end {}", got.end, got.ast_end));
    }
    if got.ast_end < 0 || got.ast_truncated || got.ast_limit.is_some() {
        if !got.ast.is_empty() {
            return Err(format!(
                "{} AST events after failure/limit/truncation",
                got.ast.len()
            ));
        }
        return Ok(());
    }
    check_ast(&got.ast, got.ast_end as u32).map_err(|e| format!("{rule:?} AST: {e}"))
}

/// What went wrong, independent of the exact values in the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    OutOfRange,
    NotDeterministic,
    ReuseMismatch,
    PlainAstMismatch,
    AstAfterFailure,
    MalformedAst,
    /// The parser panicked; the message carries the panic payload.
    Panic,
}

/// A failure is identified by its start rule and kind; shrinking must keep both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub rule: StartRule,
    pub kind: Kind,
}

fn classify(message: &str) -> Kind {
    if message.starts_with("reused parser differs") {
        Kind::ReuseMismatch
    } else if message.starts_with("plain end") {
        Kind::PlainAstMismatch
    } else if message.contains("AST events after") {
        Kind::AstAfterFailure
    } else if message.contains("AST:") {
        Kind::MalformedAst
    } else {
        Kind::OutOfRange
    }
}

pub fn failure(
    reused: &mut LojbanParser,
    fresh: &mut LojbanParser,
    input: &[u8],
) -> Option<(Key, String)> {
    failure_with(&mut run, reused, fresh, input)
}

/// Runs one parse and returns its outcome; replaceable so tests can inject faults.
pub type Runner<'a> = dyn FnMut(&mut LojbanParser, &[u8], StartRule) -> Outcome + 'a;

/// The text of a panic payload.
pub fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_string())
}

/// Run `runner`, turning a panic into an error with its message, so a parser
/// panic is reported with the start rule and the input like any other failure.
fn guarded(
    runner: &mut Runner,
    parser: &mut LojbanParser,
    input: &[u8],
    rule: StartRule,
) -> Result<Outcome, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| runner(parser, input, rule)))
        .map_err(panic_message)
}

/// [`failure`] with a custom runner. `fresh` takes the mode of `reused`.
pub fn failure_with(
    runner: &mut Runner,
    reused: &mut LojbanParser,
    fresh: &mut LojbanParser,
    input: &[u8],
) -> Option<(Key, String)> {
    fresh.set_mode(reused.mode());
    for rule in RULES {
        let panicked = |message: String| {
            let key = Key {
                rule,
                kind: Kind::Panic,
            };
            Some((key, format!("{rule:?}: parser panicked: {message}")))
        };
        let got = match guarded(runner, reused, input, rule) {
            Ok(outcome) => outcome,
            Err(message) => return panicked(message),
        };
        let again = match guarded(runner, reused, input, rule) {
            Ok(outcome) => outcome,
            Err(message) => return panicked(message),
        };
        if got != again {
            let key = Key {
                rule,
                kind: Kind::NotDeterministic,
            };
            return Some((
                key,
                format!("{rule:?}: not deterministic: {got:?} vs {again:?}"),
            ));
        }
        let baseline = match guarded(runner, fresh, input, rule) {
            Ok(outcome) => outcome,
            Err(message) => return panicked(message),
        };
        if let Err(e) = check_outcome(input, rule, &got, &baseline) {
            let key = Key {
                rule,
                kind: classify(&e),
            };
            return Some((key, format!("{rule:?}: {e}")));
        }
    }
    None
}

/// Separator between the cases of one sequence (ASCII record separator).
/// A fuzz input or a regression-corpus file is a sequence of cases that one
/// long-lived parser checks in order, so a history-dependent failure is
/// reproduced by the file alone.
pub const CASE_SEPARATOR: u8 = 0x1e;

/// One long-lived parser per mode checking cases in order, each against a fresh parser.
pub struct Sequence {
    reused: [Box<LojbanParser>; 2],
}

impl Default for Sequence {
    fn default() -> Self {
        Sequence {
            reused: MODES.map(parser_in),
        }
    }
}

impl Sequence {
    pub fn check(&mut self, case: &[u8]) -> Option<(Key, String)> {
        self.reused.iter_mut().find_map(|reused| {
            let mut fresh = Box::new(LojbanParser::new());
            failure(reused, &mut fresh, case)
                .map(|(key, message)| (key, format!("{:?} mode: {message}", reused.mode())))
        })
    }
}

/// The cases of a sequence: `data` split at [`CASE_SEPARATOR`].
pub fn cases(data: &[u8]) -> impl Iterator<Item = &[u8]> {
    data.split(|&b| b == CASE_SEPARATOR)
}

/// Check every case of a sequence with one long-lived parser, in order.
/// Returns the number of cases, or the index of the first failing case with
/// its key and message.
pub fn check_sequence(data: &[u8]) -> Result<usize, (usize, Key, String)> {
    let mut sequence = Sequence::default();
    let mut count = 0;
    for (index, case) in cases(data).enumerate() {
        if let Some((key, message)) = sequence.check(case) {
            return Err((index, key, message));
        }
        count += 1;
    }
    Ok(count)
}
