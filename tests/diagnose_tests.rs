//! Diagnosis of rejected texts (#50, docs/DIAGNOSTICS.md).
use lojban_peg_rs::{Cause, LojbanParser, Mode, Outcome, ParseLimit, StartRule};

/// `[` and `]` mark the diagnosed part, `|` the end of what was read as text.
const CASES: &[(Cause, &str)] = &[
    // Morphology.
    (Cause::NotAWord, "mi klama |le [bantcu]"),
    (Cause::NotAWord, "mi klama |[lebantcu]"),
    (Cause::NotAWord, "|[klama3] mi"),
    (Cause::NotAWord, "mi |[hqw] klama"),
    (Cause::NotAWord, "mi klama |[日本語] do"),
    (Cause::NotAWord, "mi klama |le [bantcu] le [bandji]"),
    // Syntax.
    (Cause::Unexpected, "mi klama |[le]"),
    (Cause::Unexpected, "|[le] cu klama"),
    (Cause::Unexpected, "mi |[cu] cu klama"),
    (Cause::Unexpected, "mi klama .i do |[cu]"),
    (Cause::Unexpected, "mi klama |[tu'u]"),
    (Cause::Unexpected, "klama be mi do |[ku'o]"),
    (Cause::Unexpected, "mi klama |[ku]  ku"),
    // Quotations: foreign text inside is not a wrong word, and positions are bytes.
    (Cause::OpenQuote, "mi cusku |[zo]"),
    (Cause::OpenQuote, "|[zoi] gy. hello world"),
    (Cause::OpenQuote, "|[lo'u] mi klama"),
    (Cause::Unexpected, "zoi gy. 日本語 .gy. |[cu] cu"),
    (Cause::Unexpected, "mi klama |[cu] zoi gy. hqw 3 .gy."),
    (Cause::Unexpected, "mi klama |[cu] lo'u cu cu le'u"),
    // The range is one word, without pauses, commas and hesitations.
    (Cause::Unexpected, "mi klama |[ku'o] y do"),
    (Cause::Unexpected, "mi klama |[ku'o] , do"),
    (Cause::Unexpected, "mi klama |[ku'o] y. y y"),
    (Cause::Unexpected, "sai|,[cu] klama"),
    (Cause::OpenQuote, "mi klama |ku'o [zo] ,"),
    // Anything may follow fa'o, unless it is quoted or part of a compound.
    (Cause::Unexpected, "mi |[cu] fa'o bantcu"),
    (Cause::Unexpected, "mi klama |[ku'o] fa'o zoi hello"),
    (Cause::NotAWord, "mi klama |ku'o zo fa'o [bantcu]"),
    (Cause::Unexpected, "mi klama |[ku'o] fa'o si fa'o bantcu"),
    (Cause::Unexpected, "mi klama |[ku'o] fa'o mi sa fa'o bantcu"),
    (Cause::NotAWord, "mi klama |ku'o da zei fa'o [bantcu]"),
    (Cause::NotAWord, "mi klama |ku'o lo'u fa'o le'u [bantcu]"),
    // Erasures.
    (Cause::Unexpected, "mi klama |[sa] cu"),
    (Cause::Unexpected, "mi klama si |[cu]"),
];

/// Texts that the two modes read differently: the marked text in the peg mode, then in the
/// camxes mode, where FAhO always ends the text, even before ZEI, BU and SI, ZO skips `y`, and `y` before BU
/// is a letter name. `None` means that the mode accepts the text.
type Expected = Option<(Cause, &'static str)>;
const CASES_BY_MODE: &[(Expected, Expected)] = &[
    (Some((Cause::Unexpected, "mi klama si si |[si]")), None),
    (
        Some((Cause::Unexpected, "|[yyy]bu cu")),
        Some((Cause::Unexpected, "yyybu |[cu]")),
    ),
    (None, Some((Cause::OpenQuote, "|[zo] y"))),
    (
        Some((Cause::NotAWord, "mi klama |ku'o fa'o bu [bantcu]")),
        Some((Cause::Unexpected, "mi klama |[ku'o] fa'o bu bantcu")),
    ),
    (
        Some((Cause::NotAWord, "|cu fa'o zei si [bantcu]")),
        Some((Cause::Unexpected, "|[cu] fa'o zei si bantcu")),
    ),
    (
        Some((Cause::OpenQuote, "|cu fa'o zei si [zo]")),
        Some((Cause::Unexpected, "|[cu] fa'o zei si zo")),
    ),
    (
        Some((Cause::NotAWord, "mi klama |ku'o fa'o si [bantcu]")),
        Some((Cause::Unexpected, "mi klama |[ku'o] fa'o si bantcu")),
    ),
    (
        Some((Cause::NotAWord, "mi klama |ku'o fa'o mi si si [bantcu]")),
        Some((Cause::Unexpected, "mi klama |[ku'o] fa'o mi si si bantcu")),
    ),
    (Some((Cause::NotAWord, "|fa'o zei [bantcu]")), None),
    (Some((Cause::OpenQuote, "|fa'o zei [zo]")), None),
    (Some((Cause::NotAWord, "|fa'o mi si bu [bantcu]")), None),
    (
        Some((Cause::OpenQuote, "|da zei [zoi] cu")),
        Some((Cause::Unexpected, "da zei zoi |[cu]")),
    ),
];

fn unmark(marked: &str) -> (String, usize, usize, usize) {
    let mut text = String::new();
    let (mut read_to, mut start, mut end) = (None, None, None);
    for c in marked.chars() {
        match c {
            '|' => read_to = Some(text.len()),
            '[' => start = start.or(Some(text.len())),
            ']' => end = end.or(Some(text.len())),
            _ => text.push(c),
        }
    }
    (text, read_to.unwrap(), start.unwrap(), end.unwrap())
}

#[test]
fn fixed_cases_in_both_modes() {
    let mut parser = Box::new(LojbanParser::new());
    for mode in [Mode::Peg, Mode::Camxes] {
        parser.set_mode(mode);
        for &(cause, marked) in CASES {
            let (text, read_to, start, end) = unmark(marked);
            // Digits are words of the camxes mode.
            if mode == Mode::Camxes && text.contains('3') {
                continue;
            }
            let found = parser.diagnose(&text).unwrap().expect(marked);
            assert_eq!(
                (found.cause, found.read_to, found.start, found.end),
                (cause, read_to, start, end),
                "{marked} {mode:?}"
            );
        }
    }
}

#[test]
fn fixed_cases_that_differ_between_the_modes() {
    let mut parser = Box::new(LojbanParser::new());
    for &(peg, camxes) in CASES_BY_MODE {
        let text = unmark(peg.or(camxes).unwrap().1).0;
        for (mode, expected) in [(Mode::Peg, peg), (Mode::Camxes, camxes)] {
            parser.set_mode(mode);
            let found = parser.diagnose(&text).unwrap();
            let expected = expected.map(|(cause, marked)| {
                let (same, read_to, start, end) = unmark(marked);
                assert_eq!(same, text);
                (cause, read_to, start, end)
            });
            assert_eq!(
                found.map(|d| (d.cause, d.read_to, d.start, d.end)),
                expected,
                "{text} {mode:?}"
            );
        }
    }
}

/// The work grows in proportion to the length, also when erasures reach far ahead.
#[test]
fn work_grows_linearly() {
    let mut parser = Box::new(LojbanParser::new());
    for mode in [Mode::Peg, Mode::Camxes] {
        parser.set_mode(mode);
        for (words, last) in [
            ("mi si ", ""),
            ("mi mi si ", ""),
            ("le mi sa ", "le mi"),
            ("fi da sa ", "bu"),
            ("le le le sa ", "bu si"),
            ("fa'o si ", ""),
            ("fa'o fa'o si si ", ""),
            ("fa'o fa'o si ", ""),
            ("fa'o mi sa ", "bu"),
            ("fa'o mi sa si ", ""),
            ("mi fa'o sa si ", ""),
            ("fa'o bu ", ""),
            ("fa'o zei ", ""),
            ("fa'o bu si ", ""),
            ("fa'o zei mi si ", ""),
            ("fa'o si fa'o zei su ", "si"),
            ("mi klama ", ""),
        ] {
            let mut work = [0, 0];
            for (work, len) in work.iter_mut().zip([4_000, 32_000]) {
                let text = format!("mi cu cu {}{last}", words.repeat(len / words.len()));
                // A chain of erasures can end at the recursion limit; its work still counts.
                let _ = parser.diagnose(&text);
                *work = parser.work_used();
            }
            // The length grows 8 times. Lost memo entries cost a little more than
            // that; quadratic work would grow 64 times.
            assert!(
                work[1] <= 16 * work[0] && work[1] < 3_000_000,
                "{words:?} {mode:?}: {work:?}"
            );
        }
    }
}

#[test]
fn accepted_texts_have_no_diagnosis() {
    let mut parser = Box::new(LojbanParser::new());
    for text in [
        "",
        "mi klama",
        "lu mi klama",
        "li vei pa su'i re",
        "zoi gy. hqw .gy.",
    ] {
        assert_eq!(parser.diagnose(text), Ok(None), "{text}");
    }
}

#[test]
fn bytes_that_are_not_utf8() {
    let mut parser = Box::new(LojbanParser::new());
    let found = parser.diagnose(b"mi klama \xff\xfe do").unwrap().unwrap();
    assert_eq!(
        (found.cause, found.start, found.end),
        (Cause::NotAWord, 9, 11)
    );
}

#[test]
fn a_limit_is_not_a_diagnosis() {
    let mut parser = Box::new(LojbanParser::new());
    assert_eq!(
        parser.diagnose("lu ".repeat(400)),
        Err(ParseLimit::RecursionLimit)
    );
    // Whatever the budget, the answer is the one without a budget or the limit.
    let text = "mi klama .i do nelci le bantcu";
    let free = parser.diagnose(text).unwrap().unwrap();
    let work = parser.work_used();
    for budget in 0..=work {
        parser.set_work_budget(Some(budget));
        let want = if budget < work {
            Err(ParseLimit::WorkBudget)
        } else {
            Ok(Some(free))
        };
        assert_eq!(parser.diagnose(text), want, "{budget}");
    }
    parser.set_work_budget(None);
    assert!(parser.accepts("mi klama"));
}

#[test]
fn random_texts_have_true_diagnoses() {
    const WORDS: &[&str] = &[
        "mi", "do", "le", "lo", "cu", "klama", "ku", "ku'o", "poi", "be", "be'o", "nu", "kei",
        "vau", ".i", "ni'o", "ganai", "gi", "ja", ".e", "zo", "zoi", "gy.", "lo'u", "le'u", "lu",
        "li'u", "si", "sa", "su", "bu", "zei", "la", ".alis.", "to", "toi", "tu'e", "fa'o", "sai",
        "pa", "li", "vei", "ve'o", "su'i", "ui", "y.", "xi", "ke", "co", "bantcu", "3", "日本",
    ];
    let mut parser = Box::new(LojbanParser::new());
    let mut state = 20_261_225_u64;
    let mut random = move |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    let mut causes = [0; 3];
    for mode in [Mode::Peg, Mode::Camxes] {
        parser.set_mode(mode);
        for _ in 0..20_000 {
            let mut text = String::new();
            for _ in 0..=random(8) {
                text.push_str(WORDS[random(WORDS.len())]);
                text.push_str(if random(12) > 0 { " " } else { "" });
            }
            let outcome = parser.parse_outcome(&text, StartRule::LojbanText);
            let found = parser.diagnose(&text);
            if outcome != Outcome::Rejected {
                assert_eq!(found, Ok(None), "{text:?}");
                continue;
            }
            let found = found.unwrap().expect(&text);
            assert!(found.read_to <= found.start && found.start < found.end);
            assert!(found.end <= text.len());
            assert!(parser.accepts(&text[..found.read_to]), "{text:?}");
            let part = &text[found.start..found.end];
            assert!(!part.contains([' ', ',']), "{text:?}");
            match found.cause {
                Cause::NotAWord => assert!(!parser.accepts(part), "{text:?}"),
                Cause::OpenQuote => assert!(["zo", "zoi", "lo'u"].contains(&part), "{text:?}"),
                _ => {}
            }
            causes[found.cause as usize] += 1;
        }
    }
    assert!(causes.iter().all(|&n| n > 1000), "{causes:?}");
}
