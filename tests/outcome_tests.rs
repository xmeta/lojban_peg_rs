//! Typed outcome API (#48): it says the same as the position, limit and
//! truncation accessors, for every start rule, with one reused parser.
#[path = "support/conformance.rs"]
mod conformance;

use conformance::cases;
use lojban_peg_rs::{
    Ast, AstEvent, LojbanParser, Mode, Outcome, ParseLimit, StartRule, AST_CAP, MAX_INPUT_LEN,
};

/// An outcome without borrows: `Some(None)` is a truncated tree.
#[derive(Debug, PartialEq)]
enum Seen {
    Accepted(Option<Vec<AstEvent>>),
    Partial(usize, Option<Vec<AstEvent>>),
    Rejected,
    Limit(ParseLimit),
}

fn events(ast: Ast<'_>) -> Option<Vec<AstEvent>> {
    match ast {
        Ast::Events(events) => {
            let len = events.len();
            let events: Vec<_> = events.collect();
            assert_eq!(events.len(), len);
            Some(events)
        }
        Ast::Truncated => None,
    }
}

fn seen(outcome: Outcome<Ast<'_>>) -> Seen {
    match outcome {
        Outcome::Accepted { ast } => Seen::Accepted(events(ast)),
        Outcome::Partial { end, ast } => Seen::Partial(end, events(ast)),
        Outcome::Rejected => Seen::Rejected,
        Outcome::ResourceLimit(limit) => Seen::Limit(limit),
    }
}

/// The same facts read through the older accessors.
fn from_accessors(parser: &mut LojbanParser, input: &[u8], rule: StartRule) -> Seen {
    let end = parser.parse_bytes_ast(input, rule);
    if let Some(limit) = parser.limit_error() {
        assert_eq!(end, -1);
        return Seen::Limit(limit);
    }
    let ast = (!parser.ast_truncated()).then(|| parser.ast_events().collect());
    match end {
        -1 => Seen::Rejected,
        end if end as usize == input.len() => Seen::Accepted(ast),
        end => Seen::Partial(end as usize, ast),
    }
}

#[test]
fn outcomes_match_the_accessors_on_the_shared_corpus() {
    // One parser for everything typed, so stale state from the previous parse would show.
    let mut typed = Box::new(LojbanParser::new());
    let mut plain = Box::new(LojbanParser::new());
    // Per start rule: accepted, partial, rejected, limit.
    let mut counts = [[0usize; 4]; 7];
    for mode in [Mode::Peg, Mode::Camxes] {
        for budget in [None, Some(200)] {
            for parser in [&mut typed, &mut plain] {
                parser.set_mode(mode);
                parser.set_work_budget(budget);
            }
            for case in cases() {
                let expected = from_accessors(&mut plain, &case.input, case.rule);
                let got = seen(typed.parse_ast_outcome(&case.input, case.rule));
                assert_eq!(got, expected, "cases.txt:{} {mode:?} {budget:?}", case.line);

                let end = plain.parse_bytes(&case.input, case.rule);
                let limit = plain.limit_error();
                let outcome = typed.parse_outcome(&case.input, case.rule);
                assert_eq!(
                    outcome.is_accepted(),
                    limit.is_none() && end == case.input.len() as i32
                );
                let kind = match outcome {
                    Outcome::Accepted { ast: () } => 0,
                    Outcome::Partial { end: at, ast: () } => {
                        assert_eq!(at as i32, end);
                        assert!(at < case.input.len());
                        1
                    }
                    Outcome::Rejected => {
                        assert_eq!((end, limit), (-1, None));
                        2
                    }
                    Outcome::ResourceLimit(got) => {
                        assert_eq!(Some(got), limit);
                        3
                    }
                };
                counts[case.rule as usize][kind] += 1;
            }
        }
    }
    for (rule, count) in counts.iter().enumerate() {
        assert!(count[0] > 0 && count[2] > 0, "start rule {rule}: {count:?}");
    }
    assert!(counts.iter().any(|c| c[1] > 0) && counts.iter().any(|c| c[3] > 0));
}

#[test]
fn a_tree_over_capacity_is_still_accepted() {
    let mut parser = Box::new(LojbanParser::new());
    let input = "mi klama .i ".repeat(AST_CAP / 8);
    assert_eq!(
        seen(parser.parse_ast_outcome(&input, StartRule::LojbanText)),
        Seen::Accepted(None)
    );
    // The next parse starts clean.
    assert!(matches!(
        seen(parser.parse_ast_outcome("mi klama", StartRule::LojbanText)),
        Seen::Accepted(Some(events)) if !events.is_empty()
    ));
}

#[test]
fn each_limit_is_reported_and_is_not_a_rejection() {
    let mut parser = Box::new(LojbanParser::new());
    let nested = format!("{}mi klama", "lu ".repeat(400));
    assert_eq!(
        parser.parse_outcome(&nested, StartRule::LojbanText),
        Outcome::ResourceLimit(ParseLimit::RecursionLimit)
    );
    assert_eq!(
        seen(parser.parse_ast_outcome(&nested, StartRule::LojbanText)),
        Seen::Limit(ParseLimit::RecursionLimit)
    );
    parser.set_work_budget(Some(1));
    assert_eq!(
        parser.parse_outcome("mi klama", StartRule::LojbanText),
        Outcome::ResourceLimit(ParseLimit::WorkBudget)
    );
    parser.set_work_budget(None);
    assert!(parser
        .parse_outcome("mi klama", StartRule::LojbanText)
        .is_accepted());
}

/// Zeroed pages that are never read, so the input costs no memory.
#[cfg(target_os = "linux")]
#[test]
fn an_input_over_the_length_limit_is_a_resource_limit() {
    let mut parser = Box::new(LojbanParser::new());
    let input = vec![0u8; MAX_INPUT_LEN + 1];
    assert_eq!(
        parser.parse_outcome(&input, StartRule::Gismu),
        Outcome::ResourceLimit(ParseLimit::InputTooLong)
    );
    assert_eq!(
        seen(parser.parse_ast_outcome(&input, StartRule::Gismu)),
        Seen::Limit(ParseLimit::InputTooLong)
    );
}

#[test]
fn boundaries() {
    let mut parser = Box::new(LojbanParser::new());
    assert!(parser
        .parse_outcome("", StartRule::LojbanText)
        .is_accepted());
    assert_eq!(
        parser.parse_outcome("", StartRule::Gismu),
        Outcome::Rejected
    );
    assert_eq!(
        parser.parse_outcome(b"\xff", StartRule::Gismu),
        Outcome::Rejected
    );
    assert_eq!(
        parser.parse_outcome("klama mi", StartRule::Gismu),
        Outcome::Partial { end: 5, ast: () }
    );
}

#[test]
fn names_round_trip() {
    for id in 0..7 {
        let rule = StartRule::from_id(id).unwrap();
        assert_eq!(StartRule::from_name(rule.name()), Some(rule));
        assert_eq!(rule.name(), conformance::RULE_NAMES[id as usize]);
    }
    for mode in [Mode::Peg, Mode::Camxes] {
        assert_eq!(Mode::from_name(mode.name()), Some(mode));
    }
}
