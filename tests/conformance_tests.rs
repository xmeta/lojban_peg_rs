//! Native and CLI conformance on the shared corpus (#46).
//!
//! `tests/conformance/expected.tsv` holds the Native library's results for
//! every case of `tests/conformance/cases.txt`; the Wasm ABI is checked
//! against the same table by scripts/test_conformance_wasm.mjs. Regenerate with
//! `CONFORMANCE_BLESS=1 cargo test --release --test conformance_tests native_`
//! (only the Native test writes the table; the CLI tests read it).
#[path = "support/conformance.rs"]
mod conformance;

use conformance::{cases, expected, fnv1a64, Case, Expected};
use lojban_peg_rs::LojbanParser;
use std::io::Write;
use std::process::{Command, Stdio};

fn observe(parser: &mut LojbanParser, case: &Case) -> Expected {
    let end = parser.parse_bytes(&case.input, case.rule);
    let (max_pos, limit, work) = (parser.max_pos(), parser.limit_error(), parser.work_used());
    // Without AST recording the event tape stays empty (as the Wasm test checks).
    assert!(
        parser.ast_slice().is_empty() && !parser.ast_truncated(),
        "{}: plain parse left AST state",
        label(case)
    );
    let ast_end = parser.parse_bytes_ast(&case.input, case.rule);
    Expected {
        end,
        max_pos,
        limit,
        ast_end,
        ast_max_pos: parser.max_pos(),
        ast_limit: parser.limit_error(),
        ast_truncated: parser.ast_truncated(),
        ast_len: parser.ast_slice().len(),
        ast_hash: fnv1a64(parser.ast_slice()),
        work,
        ast_work: parser.work_used(),
    }
}

fn label(case: &Case) -> String {
    let shown = String::from_utf8_lossy(&case.input[..case.input.len().min(40)]).into_owned();
    format!(
        "cases.txt:{} {} {:?} ({} bytes)",
        case.line,
        case.rule_name,
        shown,
        case.input.len()
    )
}

#[test]
fn native_matches_expected_with_fresh_and_reused_parsers() {
    let cases = cases();
    let mut fresh = Vec::with_capacity(cases.len());
    for case in &cases {
        fresh.push(observe(&mut Box::new(LojbanParser::new()), case));
    }
    if std::env::var_os("CONFORMANCE_BLESS").is_some() {
        std::fs::write(
            conformance::expected_path(),
            conformance::render(&cases, &fresh),
        )
        .unwrap();
    }
    let want = expected(&cases);
    let mut reused = Box::new(LojbanParser::new());
    let mut failures = Vec::new();
    for ((case, want), fresh) in cases.iter().zip(&want).zip(&fresh) {
        if fresh != want {
            failures.push(format!(
                "{}: fresh parser {fresh:?}, expected {want:?}",
                label(case)
            ));
        }
        let got = observe(&mut reused, case);
        if &got != want {
            failures.push(format!(
                "{}: reused parser {got:?}, expected {want:?}",
                label(case)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The CLI takes the text as one argument: it must be UTF-8 without NUL, fit
/// in one argument, and not be one of the CLI's own flags.
fn argv_text(case: &Case) -> Option<&str> {
    let text = std::str::from_utf8(&case.input).ok()?;
    let flag = matches!(text, "--ast" | "--json" | "--stdin" | "--bench");
    (!flag && !text.contains('\0') && text.len() <= 100_000).then_some(text)
}

fn cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn cli_arguments_match_expected() {
    let cases = cases();
    let want = expected(&cases);
    let mut failures = Vec::new();
    let mut checked = 0;
    for (case, e) in cases.iter().zip(&want) {
        let Some(text) = argv_text(case) else {
            continue;
        };
        checked += 1;
        let len = case.input.len();
        // Plain mode.
        let out = cli(&[text, case.rule_name]);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let (code, line) = if e.limit.is_some() {
            (2, String::new())
        } else if e.end >= 0 && e.end as usize == len {
            (0, format!("VALID ({}/{len})\n", e.end))
        } else {
            (1, format!("INVALID (max_pos={}/{len})\n", e.max_pos))
        };
        if out.status.code() != Some(code) || stdout != line {
            failures.push(format!(
                "{}: plain {:?} {stdout:?}, expected {code} {line:?}",
                label(case),
                out.status.code()
            ));
        }
        // AST mode: one tree line per node after the verdict.
        let out = cli(&["--ast", text, case.rule_name]);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let lines = stdout.lines().count();
        let accepted = e.ast_limit.is_none() && e.ast_end >= 0 && e.ast_end as usize == len;
        let (code, first, count) = if e.ast_limit.is_some() {
            (2, None, 0)
        } else if accepted && e.ast_truncated {
            (2, Some(format!("VALID ({}/{len})", e.ast_end)), 1)
        } else if accepted {
            (
                0,
                Some(format!("VALID ({}/{len})", e.ast_end)),
                1 + e.ast_len / 4,
            )
        } else {
            (
                1,
                Some(format!("INVALID (max_pos={}/{len})", e.ast_max_pos)),
                1,
            )
        };
        if out.status.code() != Some(code)
            || stdout.lines().next().map(str::to_owned) != first
            || lines != count
        {
            failures.push(format!(
                "{}: --ast {:?} first {:?} lines {lines}, expected {code} {first:?} lines {count}",
                label(case),
                out.status.code(),
                stdout.lines().next()
            ));
        }
    }
    assert!(checked > cases.len() / 2, "too few CLI cases: {checked}");
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn cli_stdin_matches_expected() {
    let cases = cases();
    let want = expected(&cases);
    let mut failures = Vec::new();
    for rule in conformance::RULE_NAMES {
        // One process per rule: the parser is reused across lines. A line
        // cannot contain a newline, and a trailing CR is removed with it.
        let selected: Vec<_> = cases
            .iter()
            .zip(&want)
            .filter(|(c, _)| {
                c.rule_name == rule && !c.input.contains(&b'\n') && c.input.last() != Some(&b'\r')
            })
            .collect();
        let mut child = Command::new(env!("CARGO_BIN_EXE_lojban-parse"))
            .args(["--stdin", rule])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let payload: Vec<u8> = selected
            .iter()
            .flat_map(|(c, _)| c.input.iter().copied().chain(*b"\n"))
            .collect();
        let writer = std::thread::spawn(move || stdin.write_all(&payload).unwrap());
        let output = child.wait_with_output().unwrap();
        writer.join().unwrap();
        assert!(output.status.success(), "{rule}: --stdin failed");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let lines: Vec<_> = stdout.lines().collect();
        assert_eq!(
            lines.len(),
            selected.len(),
            "{rule}: one status line per input"
        );
        for ((case, e), line) in selected.iter().zip(lines) {
            let status = if e.limit.is_some() {
                "LIMIT"
            } else if e.end >= 0 && e.end as usize == case.input.len() {
                "OK"
            } else {
                "FAIL"
            };
            if line != status {
                failures.push(format!(
                    "{}: --stdin {line}, expected {status}",
                    label(case)
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
