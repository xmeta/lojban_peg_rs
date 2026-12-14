//! Native test-only experiment for #83; no production memo or grammar changes.
use crate::{
    tables::{cf, F_SPACE},
    LojbanParser,
};

#[derive(Clone, Copy, Debug)]
enum Rule {
    Pause,
    InitialSpaces,
    SpaceChar,
    Eof,
}

const RULES: [Rule; 4] = [Rule::Pause, Rule::InitialSpaces, Rule::SpaceChar, Rule::Eof];

impl Rule {
    fn run(self, parser: &mut LojbanParser, text: &[u8], pos: usize) -> i32 {
        let pos = pos as i32;
        match self {
            Self::Pause => parser.r_pause(text, pos),
            Self::InitialSpaces => parser.r_initial_spaces(text, pos),
            Self::SpaceChar => parser.r_space_char(text, pos),
            Self::Eof => parser.r_EOF(text, pos),
        }
    }

    // Inclusive upper bound on the observations, including the EOF position.
    // Pause and InitialSpaces inspect only a prefix of commas/space followed
    // by its stopping byte or EOF. The bound may deliberately over-invalidate.
    fn observed(self, text: &[u8], start: usize) -> usize {
        match self {
            Self::Pause | Self::InitialSpaces => {
                let mut p = start;
                while let Some(&b) = text.get(p) {
                    if b != b',' && cf(b) & F_SPACE == 0 {
                        break;
                    }
                    p += 1;
                }
                p
            }
            Self::SpaceChar | Self::Eof => start,
        }
    }
}

#[derive(Clone, Copy)]
struct Entry {
    rule: Rule,
    start: usize,
    end: i32,
    observed: usize,
}

const SLOTS: usize = 64;

struct Memo {
    slots: [Option<Entry>; SLOTS],
    hits: usize,
    failure_hits: usize,
    shifted: usize,
    collisions: usize,
    consumed_only: bool,
}

impl Memo {
    fn new(consumed_only: bool) -> Self {
        Self {
            slots: [None; SLOTS],
            hits: 0,
            failure_hits: 0,
            shifted: 0,
            collisions: 0,
            consumed_only,
        }
    }

    fn index(rule: Rule, start: usize) -> usize {
        (start * RULES.len() + rule as usize) % SLOTS
    }

    fn store(&mut self, entry: Entry) {
        let slot = &mut self.slots[Self::index(entry.rule, entry.start)];
        if slot.is_some() {
            self.collisions += 1;
        }
        *slot = Some(entry);
    }

    fn get(&mut self, parser: &mut LojbanParser, text: &[u8], rule: Rule, start: usize) -> i32 {
        if let Some(entry) = self.slots[Self::index(rule, start)] {
            if entry.start == start && entry.rule as usize == rule as usize {
                self.hits += 1;
                if entry.end < 0 {
                    self.failure_hits += 1;
                }
                return entry.end;
            }
        }
        let end = rule.run(parser, text, start);
        let observed = if self.consumed_only {
            // Deliberately unsound negative control; never a product candidate.
            start.max((end.max(0) as usize).saturating_sub(1))
        } else {
            rule.observed(text, start)
        };
        self.store(Entry {
            rule,
            start,
            end,
            observed,
        });
        end
    }

    fn edit(&mut self, text: &mut Vec<u8>, a: usize, b: usize, replacement: &[u8]) {
        assert!(a <= b && b <= text.len());
        if &text[a..b] == replacement {
            return;
        }
        let delta = replacement.len() as isize - (b - a) as isize;
        let old = self.slots;
        self.slots = [None; SLOTS];
        for mut entry in old.into_iter().flatten() {
            if entry.observed < a {
                self.store(entry);
            } else if entry.start > b {
                entry.start = entry.start.checked_add_signed(delta).unwrap();
                entry.observed = entry.observed.checked_add_signed(delta).unwrap();
                if entry.end >= 0 {
                    entry.end = (entry.end as usize).checked_add_signed(delta).unwrap() as i32;
                }
                if delta != 0 {
                    self.shifted += 1;
                }
                self.store(entry);
            }
        }
        drop(text.splice(a..b, replacement.iter().copied()));
    }
}

#[test]
fn incremental_lexical_detects_consumed_only_stale_results() {
    let mut parser = Box::new(LojbanParser::new());
    type Case = (Rule, &'static [u8], usize, usize, &'static [u8]);
    let cases: [Case; 4] = [
        (Rule::Pause, b" ", 1, 1, b" "),
        (Rule::Pause, b",", 1, 1, b" "),
        (Rule::InitialSpaces, b",x", 1, 2, b" "),
        (Rule::InitialSpaces, b" ,x", 2, 3, b" "),
    ];
    for (rule, initial, a, b, replacement) in cases {
        for consumed_only in [false, true] {
            let mut text = initial.to_vec();
            let mut memo = Memo::new(consumed_only);
            memo.get(&mut parser, &text, rule, 0);
            memo.edit(&mut text, a, b, replacement);
            let actual = memo.get(&mut parser, &text, rule, 0);
            let expected = rule.run(&mut parser, &text, 0);
            assert_eq!(
                actual != expected,
                consumed_only,
                "{rule:?}: {initial:?}, {a}..{b}, {replacement:?}"
            );
        }
    }
}

fn random(state: &mut u64, n: usize) -> usize {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    ((*state >> 32) as usize) % n
}

fn compare_all(memo: &mut Memo, parser: &mut LojbanParser, text: &[u8], step: usize) {
    for pos in 0..=text.len() {
        for rule in RULES {
            let expected = rule.run(parser, text, pos);
            let actual = memo.get(parser, text, rule, pos);
            assert_eq!(
                actual, expected,
                "step={step}, {rule:?}, pos={pos}, {text:?}"
            );
        }
    }
}

#[test]
fn incremental_lexical_edit_series_matches_actual_rules() {
    let mut parser = Box::new(LojbanParser::new());
    let mut state = 0x83d0_2026_u64;
    let alphabet = b" ,.,\t\n\rxy\xc3\xa9\xff";
    let mut totals = (0, 0, 0, 0);
    for series in 0..25 {
        let mut text = b" , mi , klama  . ,  ".to_vec();
        let mut memo = Memo::new(false);
        compare_all(&mut memo, &mut parser, &text, series * 400);
        for step in 0..400 {
            let a = random(&mut state, text.len() + 1);
            let b = a + random(&mut state, (text.len() - a).min(4) + 1);
            let mut replacement = [0; 4];
            let limit = (48 - (text.len() - (b - a))).min(replacement.len());
            let count = random(&mut state, limit + 1);
            for byte in &mut replacement[..count] {
                *byte = alphabet[random(&mut state, alphabet.len())];
            }
            memo.edit(&mut text, a, b, &replacement[..count]);
            compare_all(&mut memo, &mut parser, &text, series * 400 + step);
        }
        totals.0 += memo.hits;
        totals.1 += memo.failure_hits;
        totals.2 += memo.shifted;
        totals.3 += memo.collisions;
    }
    assert!(totals.0 > 0 && totals.1 > 0 && totals.2 > 0 && totals.3 > 0);
    assert_eq!(parser.max_pos(), 0);
    assert_eq!(parser.work_used(), 0);
    assert_eq!(parser.limit_error(), None);
    assert!(parser.ast_slice().is_empty());
    eprintln!("10,000 edits; hits/failure hits/shifts/collisions={totals:?}");
}

#[test]
fn incremental_lexical_boundaries_and_shifts() {
    let mut parser = Box::new(LojbanParser::new());
    let mut text = b"x,  y".to_vec();
    let mut memo = Memo::new(false);
    assert_eq!(memo.get(&mut parser, &text, Rule::Pause, 1), 4);
    assert_eq!(memo.get(&mut parser, &text, Rule::Pause, 4), -1);
    assert_eq!(memo.get(&mut parser, &text, Rule::Eof, 5), 5);
    memo.edit(&mut text, 0, 0, b"zz");
    assert_eq!(memo.get(&mut parser, &text, Rule::Pause, 3), 6);
    assert_eq!(memo.get(&mut parser, &text, Rule::Pause, 6), -1);
    assert_eq!(memo.get(&mut parser, &text, Rule::Eof, 7), 7);
    assert_eq!(memo.hits, 3);
    assert_eq!(memo.failure_hits, 1);
    assert_eq!(memo.shifted, 3);
    memo.edit(&mut text, 7, 7, b" ");
    assert_eq!(memo.get(&mut parser, &text, Rule::Eof, 7), -1);
    let end = text.len();
    memo.edit(&mut text, 0, end, b"");
    compare_all(&mut memo, &mut parser, &text, 0);
    memo.edit(&mut text, 0, 0, b", ");
    compare_all(&mut memo, &mut parser, &text, 1);
}
