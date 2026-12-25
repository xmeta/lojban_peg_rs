//! Shared conformance corpus (#46): reader for tests/conformance/cases.txt and
//! the expected-results table. The format is described in docs/CONFORMANCE.md;
//! scripts/test_conformance_wasm.mjs implements the same reader for the Wasm ABI.
#![allow(dead_code)]
use std::fmt::Write as _;
use std::path::Path;

use lojban_peg_rs::{ParseLimit, StartRule};

pub const RULE_NAMES: [&str; 7] = [
    "lojban_text",
    "lujvo",
    "fuhivla",
    "gismu",
    "BRIVLA",
    "CMEVLA",
    "CMAVO",
];
/// Bytes of the Wasm input buffer (`INPUT_CAP` in src/wasm.rs).
pub const WASM_INPUT_CAP: usize = 256 * 1024;

pub struct Case {
    /// 1-based line of cases.txt the case comes from.
    pub line: usize,
    pub rule: StartRule,
    pub rule_name: &'static str,
    pub input: Vec<u8>,
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn rule_by_name(name: &str) -> Option<(StartRule, &'static str)> {
    let index = RULE_NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(name))?;
    Some((StartRule::from_id(index as i32)?, RULE_NAMES[index]))
}

fn unescape(text: &str, line: usize) -> Vec<u8> {
    let bytes = text.as_bytes();
    let (mut out, mut group, mut i) = (Vec::new(), None::<usize>, 0);
    while i < bytes.len() {
        if bytes[i] != b'\\' {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        let next = *bytes
            .get(i + 1)
            .unwrap_or_else(|| panic!("line {line}: trailing \\"));
        i += 2;
        match next {
            b'\\' => out.push(b'\\'),
            b't' => out.push(b'\t'),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b'x' => {
                let hex = std::str::from_utf8(&bytes[i..i + 2]).unwrap();
                out.push(
                    u8::from_str_radix(hex, 16).unwrap_or_else(|_| panic!("line {line}: \\x")),
                );
                i += 2;
            }
            b'(' => {
                assert!(group.is_none(), "line {line}: nested \\(");
                group = Some(out.len());
            }
            b')' => {
                let start = group
                    .take()
                    .unwrap_or_else(|| panic!("line {line}: \\) without \\("));
                assert_eq!(
                    bytes.get(i),
                    Some(&b'*'),
                    "line {line}: \\) must be followed by *N"
                );
                let digits = bytes[i + 1..]
                    .iter()
                    .take_while(|b| b.is_ascii_digit())
                    .count();
                let count: usize = std::str::from_utf8(&bytes[i + 1..i + 1 + digits])
                    .unwrap()
                    .parse()
                    .unwrap_or_else(|_| panic!("line {line}: missing count"));
                i += 1 + digits;
                let unit = out.split_off(start);
                for _ in 0..count {
                    out.extend_from_slice(&unit);
                }
            }
            other => panic!("line {line}: unknown escape \\{}", other as char),
        }
    }
    assert!(group.is_none(), "line {line}: unclosed \\(");
    out
}

/// All cases in file order; a line with several rules yields one case per rule.
pub fn cases() -> Vec<Case> {
    let text = std::fs::read_to_string(root().join("tests/conformance/cases.txt")).unwrap();
    let mut cases = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        if raw.is_empty() || raw.starts_with('#') {
            continue;
        }
        let (rules, input) = raw
            .split_once('\t')
            .unwrap_or_else(|| panic!("line {line}: expected RULES<TAB>INPUT"));
        let rules: Vec<_> = if rules == "*" {
            RULE_NAMES
                .iter()
                .map(|n| rule_by_name(n).unwrap())
                .collect()
        } else {
            rules
                .split(',')
                .map(|n| rule_by_name(n).unwrap_or_else(|| panic!("line {line}: rule {n}")))
                .collect()
        };
        let inputs = match input.strip_prefix("@file:") {
            Some(path) => std::fs::read(root().join(path))
                .unwrap_or_else(|e| panic!("line {line}: {path}: {e}"))
                .split(|&b| b == 0x1e)
                .map(<[u8]>::to_vec)
                .collect(),
            None => vec![unescape(input, line)],
        };
        for input in inputs {
            for &(rule, rule_name) in &rules {
                cases.push(Case {
                    line,
                    rule,
                    rule_name,
                    input: input.clone(),
                });
            }
        }
    }
    cases
}

/// Native results of one case, one row of expected.tsv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expected {
    pub end: i32,
    pub max_pos: i32,
    pub limit: Option<ParseLimit>,
    pub ast_end: i32,
    pub ast_max_pos: i32,
    pub ast_limit: Option<ParseLimit>,
    pub ast_truncated: bool,
    /// Number of `u32` entries in the AST buffer.
    pub ast_len: usize,
    /// FNV-1a 64 over the AST buffer as little-endian `u32`s.
    pub ast_hash: u64,
    /// `work_used()` after the plain parse.
    pub work: u64,
    /// `work_used()` after the AST parse.
    pub ast_work: u64,
}

pub fn fnv1a64(words: &[u32]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for word in words {
        for byte in word.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

fn limit_name(limit: Option<ParseLimit>) -> &'static str {
    match limit {
        None => "-",
        Some(ParseLimit::InputTooLong) => "InputTooLong",
        Some(ParseLimit::RecursionLimit) => "RecursionLimit",
        Some(ParseLimit::WorkBudget) => "WorkBudget",
        Some(other) => panic!("no name for {other:?}"),
    }
}

fn parse_limit(name: &str) -> Option<ParseLimit> {
    match name {
        "-" => None,
        "InputTooLong" => Some(ParseLimit::InputTooLong),
        "RecursionLimit" => Some(ParseLimit::RecursionLimit),
        "WorkBudget" => Some(ParseLimit::WorkBudget),
        _ => panic!("unknown limit {name}"),
    }
}

pub const HEADER: &str = "line\trule\tinput_len\tend\tmax_pos\tlimit\tast_end\tast_max_pos\tast_limit\tast_truncated\tast_len\tast_hash\twork\tast_work";

pub fn render(cases: &[Case], expected: &[Expected]) -> String {
    let mut out =
        String::from("# Generated from the Native library; see tests/conformance/cases.txt.\n");
    out.push_str(HEADER);
    out.push('\n');
    for (case, e) in cases.iter().zip(expected) {
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:016x}\t{}\t{}",
            case.line,
            case.rule_name,
            case.input.len(),
            e.end,
            e.max_pos,
            limit_name(e.limit),
            e.ast_end,
            e.ast_max_pos,
            limit_name(e.ast_limit),
            u8::from(e.ast_truncated),
            e.ast_len,
            e.ast_hash,
            e.work,
            e.ast_work
        )
        .unwrap();
    }
    out
}

pub fn expected_path() -> std::path::PathBuf {
    root().join("tests/conformance/expected.tsv")
}

/// Rows of expected.tsv, checked against the case list (line, rule, length).
pub fn expected(cases: &[Case]) -> Vec<Expected> {
    let text = std::fs::read_to_string(expected_path()).unwrap();
    let rows: Vec<_> = text
        .lines()
        .filter(|l| !l.starts_with('#') && *l != HEADER)
        .collect();
    assert_eq!(
        rows.len(),
        cases.len(),
        "expected.tsv is out of date; regenerate it"
    );
    rows.iter()
        .zip(cases)
        .map(|(row, case)| {
            let f: Vec<_> = row.split('\t').collect();
            assert_eq!(f.len(), 14, "malformed row {row}");
            let key = format!("{}\t{}\t{}", case.line, case.rule_name, case.input.len());
            assert_eq!(
                f[..3].join("\t"),
                key,
                "expected.tsv is out of date; regenerate it"
            );
            Expected {
                end: f[3].parse().unwrap(),
                max_pos: f[4].parse().unwrap(),
                limit: parse_limit(f[5]),
                ast_end: f[6].parse().unwrap(),
                ast_max_pos: f[7].parse().unwrap(),
                ast_limit: parse_limit(f[8]),
                ast_truncated: f[9] == "1",
                ast_len: f[10].parse().unwrap(),
                ast_hash: u64::from_str_radix(f[11], 16).unwrap(),
                work: f[12].parse().unwrap(),
                ast_work: f[13].parse().unwrap(),
            }
        })
        .collect()
}
