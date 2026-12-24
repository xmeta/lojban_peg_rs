//! Word checks as another project would make them (#53): only the public API,
//! and expectations taken from CLL, not from this parser. See docs/INTEGRATION.md.
use lojban_peg_rs::{Ast, LojbanParser, Outcome, ParseLimit, StartRule};

#[derive(Debug, PartialEq, Eq)]
enum WordCheck {
    Pass,
    Fail,
    /// The parser stopped early: neither yes nor no.
    Unknown(ParseLimit),
}

/// The adapter that docs/INTEGRATION.md shows.
fn check_word(parser: &mut LojbanParser, word: &str, kind: StartRule) -> WordCheck {
    match parser.parse_outcome(word, kind) {
        Outcome::Accepted { .. } => WordCheck::Pass,
        Outcome::Partial { .. } | Outcome::Rejected => WordCheck::Fail,
        Outcome::ResourceLimit(limit) => WordCheck::Unknown(limit),
    }
}

const KINDS: [StartRule; 4] = [
    StartRule::Gismu,
    StartRule::Lujvo,
    StartRule::Fuhivla,
    StartRule::Cmevla,
];

fn kind_name(kind: StartRule) -> &'static str {
    match kind {
        StartRule::Cmevla => "cmevla",
        other => other.name(),
    }
}

/// (word, kind, form) of every row.
fn words() -> Vec<(&'static str, &'static str, &'static str)> {
    let words: Vec<_> = include_str!("integration/words.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let columns: Vec<_> = line.split('\t').collect();
            let [word, kind, form, _basis] = columns[..] else {
                panic!("4 columns expected: {line}");
            };
            (word, kind, form)
        })
        .collect();
    assert_eq!(words.len(), 36, "rows of words.tsv");
    words
}

#[test]
fn every_word_is_accepted_by_its_kind_only() {
    let mut parser = Box::new(LojbanParser::new());
    for (word, kind, form) in words() {
        assert!(["gismu", "lujvo", "fuhivla", "cmevla", "none"].contains(&kind));
        assert!(["canonical", "noncanonical", "-"].contains(&form), "{word}");
        assert_eq!(kind == "none", form == "-", "{word}");
        for candidate in KINDS {
            let want = if kind_name(candidate) == kind {
                WordCheck::Pass
            } else {
                WordCheck::Fail
            };
            assert_eq!(
                check_word(&mut parser, word, candidate),
                want,
                "{word} as {}",
                kind_name(candidate)
            );
        }
    }
}

#[test]
fn brivla_reports_its_kind_as_the_root_of_the_tree() {
    let mut parser = Box::new(LojbanParser::new());
    for (word, kind, _) in words() {
        let is_brivla = ["gismu", "lujvo", "fuhivla"].contains(&kind);
        match parser.parse_ast_outcome(word, StartRule::Brivla) {
            Outcome::Accepted {
                ast: Ast::Events(mut events),
            } => {
                let root = events.next().expect("a brivla has a root").rule_name();
                assert_eq!(root, Some(kind), "{word}");
            }
            other => assert!(!is_brivla, "{word}: {other:?}"),
        }
    }
}

#[test]
fn anything_beside_the_word_is_a_failure() {
    let mut parser = Box::new(LojbanParser::new());
    for input in [
        "",
        " melnau",
        "melnau ",
        ".melnau",
        "melnau.",
        "melnau mi",
        "mélnau",
    ] {
        assert_eq!(
            check_word(&mut parser, input, StartRule::Lujvo),
            WordCheck::Fail,
            "{input:?}"
        );
    }
}

#[test]
fn text_accepts_strings_that_are_not_one_word() {
    // `to smabru`: the reason why a word is not checked with `lojban_text`.
    let mut parser = Box::new(LojbanParser::new());
    assert!(parser.accepts("tosmabru"));
    assert_eq!(
        check_word(&mut parser, "tosmabru", StartRule::Lujvo),
        WordCheck::Fail
    );
}

#[test]
fn a_limit_is_unknown_and_the_parser_recovers() {
    let mut parser = Box::new(LojbanParser::new());
    parser.set_work_budget(Some(0));
    assert_eq!(
        check_word(&mut parser, "melnau", StartRule::Lujvo),
        WordCheck::Unknown(ParseLimit::WorkBudget)
    );
    parser.set_work_budget(None);
    assert_eq!(
        check_word(&mut parser, "melnau", StartRule::Lujvo),
        WordCheck::Pass
    );
}
