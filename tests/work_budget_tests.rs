//! Work budget (#45): exhaustion is a resource limit, not a grammar rejection,
//! and an unset budget changes nothing.
#[path = "support/conformance.rs"]
mod conformance;

use conformance::{cases, Case};
use lojban_peg_rs::{LojbanParser, Mode, ParseLimit, StartRule};

/// Everything a caller can observe after one parse.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    end: i32,
    max_pos: i32,
    limit: Option<ParseLimit>,
    ast: Vec<u32>,
    ast_truncated: bool,
    work: u64,
}

fn run(parser: &mut LojbanParser, input: &[u8], rule: StartRule, ast: bool) -> Outcome {
    let end = if ast {
        parser.parse_bytes_ast(input, rule)
    } else {
        parser.parse_bytes(input, rule)
    };
    Outcome {
        end,
        max_pos: parser.max_pos(),
        limit: parser.limit_error(),
        ast: parser.ast_slice().to_vec(),
        ast_truncated: parser.ast_truncated(),
        work: parser.work_used(),
    }
}

fn unlimited(input: &[u8], rule: StartRule, ast: bool) -> Outcome {
    unlimited_in(Mode::Peg, input, rule, ast)
}

fn unlimited_in(mode: Mode, input: &[u8], rule: StartRule, ast: bool) -> Outcome {
    let mut parser = Box::new(LojbanParser::new());
    parser.set_mode(mode);
    run(&mut parser, input, rule, ast)
}

fn label(case: &Case, ast: bool) -> String {
    let shown = String::from_utf8_lossy(&case.input[..case.input.len().min(40)]).into_owned();
    format!(
        "cases.txt:{} {} ast={ast} {shown:?}",
        case.line, case.rule_name
    )
}

#[test]
fn default_budget_is_unlimited_and_parses_reset_the_count() {
    let mut parser = Box::new(LojbanParser::new());
    assert_eq!(parser.work_budget(), None);
    assert_eq!(parser.work_used(), 0);
    let first = run(
        &mut parser,
        b"mi klama le zarci",
        StartRule::LojbanText,
        false,
    );
    assert!(first.work > 0);
    let again = run(
        &mut parser,
        b"mi klama le zarci",
        StartRule::LojbanText,
        false,
    );
    assert_eq!(first, again, "the count restarts at every parse");
    parser.set_work_budget(Some(7));
    assert_eq!(parser.work_budget(), Some(7));
    parser.set_work_budget(None);
    assert_eq!(parser.work_budget(), None);
}

/// On every corpus case: a budget equal to the unlimited count changes nothing,
/// one unit less is a `WorkBudget` limit with no AST, and the same parser then
/// gives the unlimited result again.
#[test]
fn exact_budget_succeeds_one_less_is_a_limit_and_reuse_is_clean() {
    let mut parser = Box::new(LojbanParser::new());
    for case in cases() {
        for ast in [false, true] {
            let name = label(&case, ast);
            let want = unlimited(&case.input, case.rule, ast);
            parser.set_work_budget(Some(want.work));
            let exact = run(&mut parser, &case.input, case.rule, ast);
            assert_eq!(exact, want, "{name}: budget == work_used");

            if want.limit != Some(ParseLimit::InputTooLong) {
                parser.set_work_budget(want.work.checked_sub(1).filter(|&b| b > 0));
                let short = run(&mut parser, &case.input, case.rule, ast);
                if want.work > 1 {
                    assert_eq!(short.end, -1, "{name}: budget - 1 must fail");
                    // A limit recorded earlier (recursion) is kept; otherwise it is the budget.
                    let expected_limit = match want.limit {
                        Some(ParseLimit::RecursionLimit) => short.limit,
                        _ => Some(ParseLimit::WorkBudget),
                    };
                    assert!(short.limit.is_some(), "{name}: not a grammar rejection");
                    assert_eq!(short.limit, expected_limit, "{name}");
                    assert!(
                        short.ast.is_empty() && !short.ast_truncated,
                        "{name}: AST left"
                    );
                    assert_eq!(
                        short.work, want.work,
                        "{name}: work stops one past the budget"
                    );
                }
            }

            parser.set_work_budget(None);
            let reused = run(&mut parser, &case.input, case.rule, ast);
            assert_eq!(reused, want, "{name}: reuse after a budget limit");
        }
    }
}

/// Every budget below the unlimited count is a limit, and every budget at or
/// above it gives the unlimited result. The inputs include the erasure and
/// gate words probed before the main parse, so some budgets run out there.
#[test]
fn every_budget_below_the_count_is_a_limit() {
    let inputs: [(Mode, &[u8]); 6] = [
        (Mode::Peg, b"mi klama le zarci"),
        (Mode::Peg, b"mi sa do .i zo'u ba'e broda zei brode bu su mi"),
        (Mode::Peg, b"lu mi lu do li'u li'u"),
        (Mode::Peg, b"le broda be le brode be le brodi"),
        (Mode::Camxes, b"li 1,0 pa2 .i la d3n. klama 2 roi"),
        (Mode::Camxes, b"li 2 si re .i 2 bu .i ba'e 3 zei brode"),
    ];
    let mut parser = Box::new(LojbanParser::new());
    for (mode, input) in inputs {
        parser.set_mode(mode);
        for ast in [false, true] {
            let want = unlimited_in(mode, input, StartRule::LojbanText, ast);
            for budget in 1..want.work {
                parser.set_work_budget(Some(budget));
                let got = run(&mut parser, input, StartRule::LojbanText, ast);
                assert_eq!(
                    (got.end, got.limit, got.ast.len(), got.work),
                    (-1, Some(ParseLimit::WorkBudget), 0, budget + 1),
                    "{:?} ast={ast} budget={budget}",
                    String::from_utf8_lossy(input)
                );
            }
            for budget in [want.work, want.work + 1, u64::MAX - 1] {
                parser.set_work_budget(Some(budget));
                assert_eq!(run(&mut parser, input, StartRule::LojbanText, ast), want);
            }
        }
    }
}

/// A zero budget stops every parse that does any work; a start rule whose
/// first-byte gate rejects the input before any rule body charges nothing.
#[test]
fn zero_budget_stops_every_parse_that_does_work() {
    let mut parser = Box::new(LojbanParser::new());
    parser.set_work_budget(Some(0));
    for rule in [
        StartRule::LojbanText,
        StartRule::Lujvo,
        StartRule::Fuhivla,
        StartRule::Gismu,
        StartRule::Brivla,
        StartRule::Cmevla,
        StartRule::Cmavo,
    ] {
        for input in ["", "mi", "broda", ".djan.", "zarci"] {
            let free = unlimited(input.as_bytes(), rule, false);
            assert_eq!(parser.parse(input, rule), -1);
            let got = (parser.limit_error(), parser.work_used());
            if free.work == 0 {
                assert_eq!(got, (free.limit, 0), "{rule:?} {input:?}");
            } else {
                assert_eq!(got, (Some(ParseLimit::WorkBudget), 1), "{rule:?} {input:?}");
            }
        }
    }
}

/// The recursion limit recorded first is not overwritten by a later budget limit,
/// and a budget smaller than the work done before the recursion limit wins.
#[test]
fn recursion_limit_and_budget_keep_the_first_limit() {
    let deep = "lu ".repeat(400);
    let want = unlimited(deep.as_bytes(), StartRule::LojbanText, false);
    assert_eq!(want.limit, Some(ParseLimit::RecursionLimit));
    let mut parser = Box::new(LojbanParser::new());
    parser.set_work_budget(Some(want.work));
    assert_eq!(
        run(&mut parser, deep.as_bytes(), StartRule::LojbanText, false),
        want
    );
    parser.set_work_budget(Some(10));
    parser.parse(&deep, StartRule::LojbanText);
    assert_eq!(parser.limit_error(), Some(ParseLimit::WorkBudget));
}

/// Adversarial shapes stop within the budget whatever their length.
#[test]
fn adversarial_inputs_stop_at_the_budget() {
    let shapes = [
        "y",
        "ay",
        "lu ",
        "le broda be ",
        "mi .e do .a ",
        "zoi gy broda gy ",
        "sa si su ",
        // No spaces: every word start rescans to the end of the input (quadratic
        // time without a budget); the scanned bytes are charged, so it stops.
        "sa'a",
        "la",
        // Digits, read only in the camxes mode (#96).
        "2",
        "2 ",
        ",,,2",
        "2 si ",
    ];
    let mut parser = Box::new(LojbanParser::new());
    parser.set_work_budget(Some(5_000));
    for (mode, shape) in [Mode::Peg, Mode::Camxes]
        .into_iter()
        .flat_map(|mode| shapes.map(|shape| (mode, shape)))
    {
        parser.set_mode(mode);
        let input = shape.repeat(200_000 / shape.len());
        let end = parser.parse(&input, StartRule::LojbanText);
        let work = parser.work_used();
        if parser.limit_error() == Some(ParseLimit::WorkBudget) {
            assert_eq!((end, work), (-1, 5_001), "{mode:?} {shape:?}");
        } else {
            assert!(work <= 5_000, "{mode:?} {shape:?}: {work}");
        }
    }
}

/// The text after FA'O is skipped once: scanning the commas again from every
/// byte took quadratic time that the budget did not count (review of #141).
#[test]
fn commas_after_faho_take_linear_time() {
    for mode in [Mode::Peg, Mode::Camxes] {
        for tail in ["x", "", " mi"] {
            let input = format!("mi fa'o {}{tail}", ",".repeat(250_000));
            let started = std::time::Instant::now();
            let got = unlimited_in(mode, input.as_bytes(), StartRule::LojbanText, true);
            assert_eq!(got.end, input.len() as i32, "{mode:?} {tail:?}");
            // About 1 ms; the quadratic scan took over 10 s in a release build.
            let elapsed = started.elapsed();
            assert!(elapsed.as_secs() < 3, "{mode:?} {tail:?}: {elapsed:?}");
        }
    }
    // The commas that end the input are read once, and that scan is charged.
    let input = format!("mi fa'o {}", ",".repeat(10_000));
    let mut parser = Box::new(LojbanParser::new());
    parser.set_mode(Mode::Camxes);
    parser.set_work_budget(Some(9_000));
    assert_eq!(parser.parse(&input, StartRule::LojbanText), -1);
    assert_eq!(parser.limit_error(), Some(ParseLimit::WorkBudget));
}
