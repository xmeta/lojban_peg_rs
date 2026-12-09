//! Deterministic robustness checks for arbitrary input (#44).
//!
//! No external crates: a seeded SplitMix64 generator produces raw bytes,
//! invalid UTF-8, long vowel/`y` runs, deep quotes/abstractions and byte-level
//! mutations of a valid seed corpus. Every case is parsed with all seven start
//! rules, and the following invariants are checked:
//!
//! - the result is `-1` or a position in `0..=len`, and `max_pos <= len`;
//! - parsing is deterministic, and a long-lived parser that has already hit
//!   resource limits gives the same results as a fresh parser;
//! - with no resource limit, AST mode consumes the same prefix as plain mode;
//! - a successful AST is well formed: balanced enter/exit pairs, known rule
//!   ids, non-decreasing positions inside the consumed span, children inside
//!   their parent.
//!
//! A failing case is shrunk by removing byte ranges before it is reported.
//! `LOJBAN_ROBUSTNESS_CASES` and `LOJBAN_ROBUSTNESS_SEED` widen a local run.
use lojban_peg_rs::{ast_rule_name, LojbanParser, ParseLimit, StartRule};

const RULES: [StartRule; 7] = [
    StartRule::LojbanText,
    StartRule::Lujvo,
    StartRule::Fuhivla,
    StartRule::Gismu,
    StartRule::Brivla,
    StartRule::Cmevla,
    StartRule::Cmavo,
];

const SEEDS: &[&str] = &[
    "mi klama le zarci",
    "la .lojban. cu bangu",
    "lo nu mi klama kei cu xamgu",
    "li vei pa su'i re ve'o du li ci",
    "zoi gy. Alice .gy. cu cmene",
    "la'o gy. New York .gy.",
    "lu mi klama li'u se cusku",
    "zo si cu cmavo .i mi klama si cadzu",
    "mi klama le zarci sa le zdani",
    "mi viska lo blanu zei gerku",
    "lo'u mi le le'u",
    "ro da poi prenu ku'o zo'u ganai da prami de gi de prami da",
    "mi citka lo cidjrspageti ca lo bavlamdei",
    "abu bi'i cy. cu lerfu",
    "coi ro do ui .i ni'o do pu klama",
    "blanygerku",
    "klama",
    "tosmabru",
];

const FRAGMENTS: &[&[u8]] = &[
    b" ",
    b".",
    b",",
    b"'",
    b"y",
    b"zoi ",
    b"zo ",
    b"la'o ",
    b"lu ",
    b" li'u",
    b"lo'u ",
    b" le'u",
    b" si",
    b" sa",
    b" su",
    b" zei ",
    b" bu",
    b"nu ",
    b" kei",
    b" ku",
    b" vau",
    b"fa'o",
    b"\xff",
    b"\xc3",
    b"\xe6\x97\xa5",
    b"\0",
    b"\n",
    b"aiau",
    b"yyyy",
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

fn generate(rng: &mut Rng) -> Vec<u8> {
    match rng.below(7) {
        // Raw bytes, including invalid UTF-8 and control characters.
        0 => (0..rng.below(64)).map(|_| rng.next() as u8).collect(),
        // Lojban-alphabet noise.
        1 => {
            let alphabet = b"abcdefgijklmnoprstuvxyz.' ,";
            (0..rng.below(200)).map(|_| *rng.pick(alphabet)).collect()
        }
        // Long vowel and `y` runs (the #3 quadratic-time regression class).
        2 => {
            let unit: &[u8] = rng.pick(&[&b"y"[..], b"a", b"ai", b"y'y", b"iu", b"y."]);
            let mut s = b"mi ".to_vec();
            for _ in 0..1 + rng.below(3000) {
                s.extend_from_slice(unit);
            }
            s
        }
        // Deep nesting (recursion limit and erasure/quote interaction).
        3 => {
            let (open, close): (&[u8], &[u8]) = *rng.pick(&[
                (&b"lu "[..], &b" li'u"[..]),
                (b"lo nu ", b" kei ku"),
                (b"li vei ", b" ve'o"),
            ]);
            let depth = rng.below(260);
            let mut s = Vec::new();
            for _ in 0..depth {
                s.extend_from_slice(open);
            }
            s.extend_from_slice(b"mi klama");
            for _ in 0..depth {
                s.extend_from_slice(close);
            }
            s
        }
        // Long valid texts, some beyond the fixed AST capacity.
        4 => {
            let sentence = rng.pick(&SEEDS[..15]).as_bytes();
            let mut s = sentence.to_vec();
            for _ in 0..rng.below(1500) {
                s.extend_from_slice(b" .i ");
                s.extend_from_slice(sentence);
            }
            s
        }
        // Byte-level mutations of valid text.
        _ => {
            let mut s = rng.pick(SEEDS).as_bytes().to_vec();
            for _ in 0..1 + rng.below(6) {
                let at = rng.below(s.len() + 1);
                match rng.below(5) {
                    0 if !s.is_empty() => {
                        let end = (at + 1 + rng.below(8)).min(s.len());
                        s.drain(at.min(end)..end);
                    }
                    1 => {
                        let fragment = *rng.pick(FRAGMENTS);
                        s.splice(at..at, fragment.iter().copied());
                    }
                    2 if at < s.len() => s[at] = rng.next() as u8,
                    3 => {
                        let other = rng.pick(SEEDS).as_bytes();
                        s.splice(at..at, other.iter().copied());
                    }
                    _ => {
                        let copy = s[..at].to_vec();
                        s.extend_from_slice(&copy);
                    }
                }
            }
            s
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    end: i32,
    max_pos: i32,
    limit: Option<ParseLimit>,
    ast_end: i32,
    ast_limit: Option<ParseLimit>,
    ast_truncated: bool,
    ast: Vec<u32>,
}

fn run(parser: &mut LojbanParser, input: &[u8], rule: StartRule) -> Outcome {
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
fn check_ast(events: &[u32], end: u32) -> Result<(), String> {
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

fn check_outcome(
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

fn failure(reused: &mut LojbanParser, fresh: &mut LojbanParser, input: &[u8]) -> Option<String> {
    for rule in RULES {
        let got = run(reused, input, rule);
        let again = run(reused, input, rule);
        if got != again {
            return Some(format!("{rule:?}: not deterministic: {got:?} vs {again:?}"));
        }
        let baseline = run(fresh, input, rule);
        if let Err(e) = check_outcome(input, rule, &got, &baseline) {
            return Some(format!("{rule:?}: {e}"));
        }
    }
    None
}

/// Remove byte ranges while the input still fails, so a report is small.
/// At most `budget` candidates are tried, so a large failing input still reports quickly.
fn shrink(input: &[u8], budget: usize, fails: &mut dyn FnMut(&[u8]) -> bool) -> Vec<u8> {
    let mut best = input.to_vec();
    let mut chunk = best.len().div_ceil(2).max(1);
    let mut tries = 0;
    while chunk >= 1 && tries < budget {
        let mut at = 0;
        let mut progressed = false;
        while at < best.len() && tries < budget {
            tries += 1;
            let mut candidate = best.clone();
            candidate.drain(at..(at + chunk).min(best.len()));
            if fails(&candidate) {
                best = candidate;
                progressed = true;
            } else {
                at += chunk;
            }
        }
        if !progressed {
            if chunk == 1 {
                break;
            }
            chunk /= 2;
        }
    }
    best
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[test]
fn arbitrary_input_keeps_parser_invariants() {
    let cases = env_u64("LOJBAN_ROBUSTNESS_CASES", 4000);
    let seed = env_u64("LOJBAN_ROBUSTNESS_SEED", 20261209);
    // One parser lives across every case (including resource-limit hits);
    // a second one is reset before each case as the baseline.
    let mut reused = Box::new(LojbanParser::new());
    let mut rng = Rng(seed);
    let mut limits = 0;
    let mut accepted = 0;
    let mut truncated = 0;
    for case in 0..cases {
        let input = generate(&mut rng);
        let mut fresh = Box::new(LojbanParser::new());
        if let Some(message) = failure(&mut reused, &mut fresh, &input) {
            let small = shrink(&input, 300, &mut |candidate| {
                let mut a = Box::new(LojbanParser::new());
                let mut b = Box::new(LojbanParser::new());
                failure(&mut a, &mut b, candidate).is_some()
            });
            panic!(
                "seed {seed} case {case}: {message}\ninput ({} bytes): {:?}\nshrunk ({} bytes): {:?}",
                input.len(),
                String::from_utf8_lossy(&input),
                small.len(),
                String::from_utf8_lossy(&small)
            );
        }
        let end = reused.parse_bytes(&input, StartRule::LojbanText);
        accepted += usize::from(end == input.len() as i32);
        limits += usize::from(reused.limit_error().is_some());
        if end == input.len() as i32 {
            reused.parse_bytes_ast(&input, StartRule::LojbanText);
            truncated += usize::from(reused.ast_truncated());
        }
    }
    // The generator must reach both the accepting and the resource-limit paths.
    assert!(accepted > 0, "no generated input was accepted");
    assert!(limits > 0, "no generated input reached a resource limit");
    assert!(truncated > 0, "no accepted text exceeded the AST capacity");
    println!(
        "robustness: {cases} cases x {} rules, {accepted} accepted texts, {limits} limit hits, {truncated} AST overflows",
        RULES.len()
    );
}

#[test]
fn ast_checker_rejects_malformed_tapes() {
    // Negative controls: the structural checker must catch each defect class.
    let text = 0u32; // any known id
    assert!(ast_rule_name(text).is_some());
    let enter = |id: u32, pos| [id << 1, pos];
    let exit = |id: u32, pos| [id << 1 | 1, pos];
    let ok: Vec<u32> = [enter(0, 0), enter(1, 0), exit(1, 2), exit(0, 4)].concat();
    assert_eq!(check_ast(&ok, 4), Ok(()));
    let bad: [(&str, Vec<u32>); 6] = [
        ("unclosed", [enter(0, 0)].concat()),
        (
            "mismatched exit",
            [enter(0, 0), enter(1, 0), exit(0, 1), exit(1, 2)].concat(),
        ),
        ("exit without enter", [exit(0, 0)].concat()),
        ("position beyond end", [enter(0, 0), exit(0, 5)].concat()),
        (
            "position goes backwards",
            [enter(0, 2), exit(0, 1)].concat(),
        ),
        ("unknown rule", [enter(10_000, 0), exit(10_000, 0)].concat()),
    ];
    for (label, tape) in bad {
        assert!(check_ast(&tape, 4).is_err(), "{label} not detected");
    }
    assert!(check_ast(&[0], 4).is_err(), "odd length not detected");
}

#[test]
fn shrink_finds_a_minimal_failing_input() {
    let input = b"mi klama zoi gy. ok .gy. le zarci".to_vec();
    let small = shrink(&input, 1000, &mut |s| s.windows(3).any(|w| w == b"zoi"));
    assert_eq!(small, b"zoi");
}
