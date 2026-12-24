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
//! A failing case is shrunk by removing byte ranges before it is reported. A
//! candidate must fail with the same start rule and failure kind; if the
//! failure needs the long-lived parser's history, each candidate replays the
//! earlier cases (within `LOJBAN_ROBUSTNESS_REPLAY_BUDGET`), and the report says
//! which mode was used, or that the failure could not be reproduced. Inputs are
//! reported as exact hex (see `reported_input_from_hex`).
//!
//! The invariants live in `support/invariants.rs`, shared with the fuzz target
//! in `fuzz/`. Files in `corpus/regression/` are checked as sequences of cases
//! (the fuzz input format), and a watchdog reports any single case that runs
//! longer than `LOJBAN_ROBUSTNESS_CASE_TIMEOUT_MS` with its exact input.
//! `LOJBAN_ROBUSTNESS_CASES` and `LOJBAN_ROBUSTNESS_SEED` widen a local run.
#[path = "support/invariants.rs"]
mod invariants;

use invariants::{
    cases, check_ast, check_sequence, failure, failure_with, panic_message, parser_in, run, Key,
    Kind, Sequence, CASE_SEPARATOR, RULES,
};
use lojban_peg_rs::{ast_rule_name, LojbanParser, Mode, StartRule};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// Test-only stack for recursive PEG evaluation, especially in debug builds.
// Keep ordinary cargo test usable without changing production parser limits.
fn on_parser_stack(test: fn()) {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(test)
        .expect("spawn parser test")
        .join()
        .expect("parser test failed");
}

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

/// [`generate`], with digits for the camxes mode, which reads them (#96).
fn generate_in(mode: Mode, rng: &mut Rng) -> Vec<u8> {
    if mode == Mode::Peg {
        return generate(rng);
    }
    if rng.below(8) == 0 {
        let unit = *rng.pick(&["1", "1 ", "1,", ",,,1", "1 bu ", "1 zei ", "1 si "]);
        return format!("li {}", unit.repeat(1 + rng.below(1500))).into_bytes();
    }
    let mut s = generate(rng);
    for _ in 0..rng.below(6) {
        let at = rng.below(s.len() + 1);
        let digits = *rng.pick(&[&b"2"[..], b" 2 ", b" li 10 ", b",3", b"4'", b"5a"]);
        s.splice(at..at, digits.iter().copied());
    }
    s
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

/// How a failing case was (or was not) reduced. Every variant that carries a
/// shrunk input has been re-checked for the same [`Key`] in the stated mode;
/// the other variants say why nothing was shrunk.
#[derive(Debug, PartialEq, Eq)]
enum Reduction {
    /// Fails with the same key from a clean state; `shrunk` does too.
    Fresh { shrunk: Vec<u8> },
    /// Fails with the same key only after replaying the earlier cases;
    /// `shrunk` does too after the same replay. `exhausted` means the replay
    /// budget ran out, so `shrunk` may not be minimal (it may equal the input).
    History { shrunk: Vec<u8>, exhausted: bool },
    /// Neither a clean state nor a full history replay gave the same key.
    NotReproduced,
    /// The input did not fail on a clean state, and the replay budget did not
    /// cover even one history replay, so nothing was re-checked. Only the
    /// original detection in the main loop stands.
    Unverified,
}

/// A system under test: a state that persists across cases and a check of one case.
/// Calls the visitor once per earlier input, in order.
type History<'a> = dyn FnMut(&mut dyn FnMut(&[u8])) + 'a;

trait Subject {
    type State;
    type Key: Copy + PartialEq;
    fn new_state(&self) -> Self::State;
    fn check(&self, state: &mut Self::State, input: &[u8]) -> Option<Self::Key>;
}

/// Reduce a case that failed with `key` after the inputs in `history` were checked
/// on the same long-lived state. A clean state is tried first because it is cheap;
/// otherwise each candidate replays the whole history, within `replay_budget`
/// checked cases in total, and stops (reporting `exhausted`) when it runs out.
fn reduce<S: Subject>(
    subject: &S,
    history: &mut History,
    history_len: usize,
    input: &[u8],
    key: S::Key,
    replay_budget: usize,
) -> Reduction {
    let fresh_fails = |candidate: &[u8]| {
        let mut state = subject.new_state();
        subject.check(&mut state, candidate) == Some(key)
    };
    if fresh_fails(input) {
        let shrunk = shrink(input, 300, &mut |c| fresh_fails(c));
        let shrunk = if fresh_fails(&shrunk) {
            shrunk
        } else {
            input.to_vec()
        };
        return Reduction::Fresh { shrunk };
    }
    let cost = history_len + 1;
    let mut spent = 0;
    let mut exhausted = false;
    let mut replay_fails = |candidate: &[u8], spent: &mut usize| -> Option<bool> {
        if *spent + cost > replay_budget {
            return None;
        }
        *spent += cost;
        let mut state = subject.new_state();
        let mut clean = true;
        history(&mut |earlier| clean &= subject.check(&mut state, earlier).is_none());
        Some(clean && subject.check(&mut state, candidate) == Some(key))
    };
    // The original must reproduce under replay before anything is shrunk.
    match replay_fails(input, &mut spent) {
        Some(true) => {}
        Some(false) => return Reduction::NotReproduced,
        None => return Reduction::Unverified,
    }
    // Keep one replay in reserve for the final confirmation.
    let reserve = cost;
    let shrunk = shrink(input, usize::MAX, &mut |c| {
        if spent + cost + reserve > replay_budget {
            exhausted = true;
            return false;
        }
        replay_fails(c, &mut spent) == Some(true)
    });
    if shrunk != input && replay_fails(&shrunk, &mut spent) != Some(true) {
        return Reduction::History {
            shrunk: input.to_vec(),
            exhausted: true,
        };
    }
    Reduction::History { shrunk, exhausted }
}

/// The report line for a reduction of a failure with `key` found at `case`.
/// Only variants that were re-checked say "re-checked".
fn describe_reduction<K: std::fmt::Debug>(key: K, case: u64, reduction: &Reduction) -> String {
    match reduction {
        Reduction::Fresh { shrunk } => format!(
            "shrunk (same {key:?} on a fresh parser, re-checked): {}",
            describe(shrunk)
        ),
        Reduction::History { shrunk, exhausted } => format!(
            "shrunk (same {key:?} only after replaying cases 0..{case}, re-checked{}): {}",
            if *exhausted {
                "; replay budget exhausted, may not be minimal"
            } else {
                ""
            },
            describe(shrunk)
        ),
        Reduction::NotReproduced => format!(
            "NOT shrunk: {key:?} did not reproduce on a fresh parser or after replaying cases 0..{case}"
        ),
        Reduction::Unverified => format!(
            "NOT shrunk, NOT re-checked: {key:?} did not reproduce on a fresh parser, and \
             LOJBAN_ROBUSTNESS_REPLAY_BUDGET is smaller than one replay of cases 0..={case}; \
             only the original detection above stands"
        ),
    }
}

/// Lowercase hex: exact and reversible, unlike a lossy UTF-8 rendering.
fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

/// A byte string for a report: exact hex plus an escaped (also reversible) view.
fn describe(bytes: &[u8]) -> String {
    format!(
        "{} bytes\n  hex: {}\n  escaped: b\"{}\"",
        bytes.len(),
        to_hex(bytes),
        bytes.escape_ascii()
    )
}

/// Detects a single case that runs too long, instead of relying on the CI job
/// timeout. The case label, its input, its start time and whether it is still
/// running form one slot under one mutex, so a deadline is always checked
/// against the case that set it: [`Watchdog::poll`] takes a consistent
/// snapshot, and a case that has finished, or one that started after an older
/// case's deadline, is never reported for it. A background thread polls and,
/// for a case that stays active longer than `limit`, calls `on_hang` once with
/// that case's label and exact input. The default handler prints a
/// reproducible report and aborts the process, because a hung parse cannot be
/// interrupted.
struct Watchdog {
    limit: Duration,
    slot: Arc<Mutex<WatchSlot>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

#[derive(Default)]
struct WatchSlot {
    /// Incremented by every `enter`.
    generation: u64,
    /// Set by `enter`, cleared by `leave`.
    active: Option<ActiveCase>,
    /// The last generation reported, so a case is reported at most once.
    reported: u64,
    done: bool,
}

struct ActiveCase {
    started: Instant,
    label: String,
    input: Vec<u8>,
}

/// A label and the exact input of a case that overran.
type Hang = (String, Vec<u8>);

type HangHandler = Box<dyn Fn(&str, &[u8], Duration) + Send>;

impl Watchdog {
    /// A watchdog without a thread; [`Watchdog::poll`] is called by hand.
    fn manual(limit: Duration) -> Self {
        Watchdog {
            limit,
            slot: Arc::default(),
            thread: None,
        }
    }

    fn start(limit: Duration, on_hang: HangHandler) -> Self {
        let mut watchdog = Watchdog::manual(limit);
        let slot = Arc::clone(&watchdog.slot);
        let tick = (limit / 10).clamp(Duration::from_millis(1), Duration::from_millis(50));
        watchdog.thread = Some(std::thread::spawn(move || loop {
            std::thread::sleep(tick);
            let hang = {
                let mut slot = slot.lock().unwrap();
                if slot.done {
                    return;
                }
                Self::overdue(&mut slot, limit, Instant::now())
            };
            if let Some((label, input, elapsed)) = hang {
                on_hang(&label, &input, elapsed);
            }
        }));
        watchdog
    }

    /// The active case if it has run longer than `limit` at `now` and was not
    /// reported yet; the snapshot is taken under the same lock as the check.
    fn overdue(
        slot: &mut WatchSlot,
        limit: Duration,
        now: Instant,
    ) -> Option<(String, Vec<u8>, Duration)> {
        let case = slot.active.as_ref()?;
        let elapsed = now.saturating_duration_since(case.started);
        if slot.reported == slot.generation || elapsed <= limit {
            return None;
        }
        let hang = (case.label.clone(), case.input.clone(), elapsed);
        slot.reported = slot.generation;
        Some(hang)
    }

    fn poll(&self, now: Instant) -> Option<Hang> {
        let mut slot = self.slot.lock().unwrap();
        Self::overdue(&mut slot, self.limit, now).map(|(label, input, _)| (label, input))
    }

    /// A case starts: from now on it must finish within the limit.
    fn enter(&self, label: String, input: &[u8]) {
        self.enter_at(label, input, Instant::now());
    }

    fn enter_at(&self, label: String, input: &[u8], started: Instant) {
        let mut slot = self.slot.lock().unwrap();
        slot.generation += 1;
        slot.active = Some(ActiveCase {
            started,
            label,
            input: input.to_vec(),
        });
    }

    /// The case finished.
    fn leave(&self) {
        self.slot.lock().unwrap().active = None;
    }

    /// Run `check` as one watched case.
    fn watch<T>(&self, label: String, input: &[u8], check: impl FnOnce() -> T) -> T {
        self.enter(label, input);
        let result = check();
        self.leave();
        result
    }
}

impl Drop for Watchdog {
    fn drop(&mut self) {
        self.slot.lock().unwrap().done = true;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A [`Subject`] whose every check is a watched case: reduction re-runs the
/// parser on candidates and replayed history, and each of those runs is
/// bounded like a case of the main loop.
struct Watched<'a, S> {
    inner: &'a S,
    watchdog: &'a Watchdog,
    context: &'a str,
}

impl<S: Subject> Subject for Watched<'_, S> {
    type State = S::State;
    type Key = S::Key;
    fn new_state(&self) -> S::State {
        self.inner.new_state()
    }
    fn check(&self, state: &mut S::State, input: &[u8]) -> Option<S::Key> {
        let label = format!("{} (re-check during reduction)", self.context);
        self.watchdog
            .watch(label, input, || self.inner.check(state, input))
    }
}

/// Record a failure, then reduce it under the watchdog. The first report is
/// written to `out` (stderr in the tests) before any reduction starts, so a
/// reduction that hangs or crashes cannot lose the original input.
#[allow(clippy::too_many_arguments)]
fn record_then_reduce<S: Subject>(
    subject: &S,
    watchdog: &Watchdog,
    out: &mut dyn std::io::Write,
    header: &str,
    input: &[u8],
    key: S::Key,
    history: &mut History,
    history_len: usize,
    replay_budget: usize,
) -> String
where
    S::Key: std::fmt::Debug,
{
    let first = format!("{header}\ninput: {}", describe(input));
    let _ = writeln!(out, "FAILURE (recorded before reduction): {first}");
    let _ = out.flush();
    let watched = Watched {
        inner: subject,
        watchdog,
        context: header,
    };
    let reduction = reduce(&watched, history, history_len, input, key, replay_budget);
    format!(
        "{first}\n{}",
        describe_reduction(key, history_len as u64, &reduction)
    )
}

/// The per-case limit (`LOJBAN_ROBUSTNESS_CASE_TIMEOUT_MS`, default 10 s) and
/// a handler that reports the hung case and aborts.
fn hang_watchdog() -> Watchdog {
    let limit = Duration::from_millis(env_u64("LOJBAN_ROBUSTNESS_CASE_TIMEOUT_MS", 10_000));
    Watchdog::start(
        limit,
        Box::new(move |label, input, elapsed| {
            // Write to stderr directly: the test harness captures `eprintln!`
            // output and would lose it when the process aborts.
            let _ = writeln!(
                std::io::stderr(),
                "HANG: {label} still running after {elapsed:?} (limit {limit:?})\ninput: {}",
                describe(input)
            );
            std::process::abort();
        }),
    )
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// The parser in one mode as a [`Subject`]: the state is the long-lived parser.
struct Parser(Mode);

impl Subject for Parser {
    type State = Box<LojbanParser>;
    type Key = Key;
    fn new_state(&self) -> Box<LojbanParser> {
        parser_in(self.0)
    }
    fn check(&self, reused: &mut Box<LojbanParser>, input: &[u8]) -> Option<Key> {
        step(reused, input).err().map(|(key, _)| key)
    }
}

/// One case of the main loop. The loop and the history replay both call this,
/// so a replay leaves the parser in exactly the state the loop saw.
fn step(reused: &mut LojbanParser, input: &[u8]) -> Result<(bool, bool, bool), (Key, String)> {
    let mut fresh = Box::new(LojbanParser::new());
    if let Some(found) = failure(reused, &mut fresh, input) {
        return Err(found);
    }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| after_case(reused, input))).map_err(
        |payload| {
            let key = Key {
                rule: StartRule::LojbanText,
                kind: Kind::Panic,
            };
            (
                key,
                format!(
                    "parser panicked after the checks: {}",
                    panic_message(payload)
                ),
            )
        },
    )
}

/// Parses made after each passing case; part of the history being replayed.
fn after_case(reused: &mut LojbanParser, input: &[u8]) -> (bool, bool, bool) {
    let end = reused.parse_bytes(input, StartRule::LojbanText);
    let accepted = end == input.len() as i32;
    let limit = reused.limit_error().is_some();
    let mut truncated = false;
    if accepted {
        reused.parse_bytes_ast(input, StartRule::LojbanText);
        truncated = reused.ast_truncated();
    }
    (accepted, limit, truncated)
}

#[test]
fn arbitrary_input_keeps_parser_invariants() {
    on_parser_stack(|| arbitrary_input_keeps_parser_invariants_in(Mode::Peg));
}

#[test]
fn arbitrary_input_keeps_parser_invariants_in_the_camxes_mode() {
    on_parser_stack(|| arbitrary_input_keeps_parser_invariants_in(Mode::Camxes));
}

fn arbitrary_input_keeps_parser_invariants_in(mode: Mode) {
    let cases = env_u64("LOJBAN_ROBUSTNESS_CASES", 4000);
    let seed = env_u64("LOJBAN_ROBUSTNESS_SEED", 20261209);
    let replay_budget = env_u64("LOJBAN_ROBUSTNESS_REPLAY_BUDGET", 40_000) as usize;
    // One parser lives across every case (including resource-limit hits);
    // a second one is reset before each case as the baseline.
    let mut reused = parser_in(mode);
    let mut rng = Rng(seed);
    let mut limits = 0;
    let mut accepted = 0;
    let mut truncated = 0;
    let watchdog = hang_watchdog();
    let mut slowest = (Duration::ZERO, 0);
    for case in 0..cases {
        let input = generate_in(mode, &mut rng);
        let header = format!(
            "LOJBAN_ROBUSTNESS_SEED={seed} LOJBAN_ROBUSTNESS_CASES={} (case {case}, {mode:?} mode)",
            case + 1
        );
        let started = Instant::now();
        let result = watchdog.watch(header.clone(), &input, || step(&mut reused, &input));
        slowest = slowest.max((started.elapsed(), case));
        let (key, message) = match result {
            Ok((a, l, t)) => {
                accepted += usize::from(a);
                limits += usize::from(l);
                truncated += usize::from(t);
                continue;
            }
            Err(found) => found,
        };
        let mut history = |visit: &mut dyn FnMut(&[u8])| {
            let mut rng = Rng(seed);
            for _ in 0..case {
                visit(&generate_in(mode, &mut rng));
            }
        };
        let report = record_then_reduce(
            &Parser(mode),
            &watchdog,
            &mut std::io::stderr(),
            &format!("{header}: {message}"),
            &input,
            key,
            &mut history,
            case as usize,
            replay_budget,
        );
        panic!("{report}");
    }
    // The generator must reach both the accepting and the resource-limit paths.
    assert!(accepted > 0, "no generated input was accepted");
    assert!(limits > 0, "no generated input reached a resource limit");
    assert!(truncated > 0, "no accepted text exceeded the AST capacity");
    println!(
        "robustness ({mode:?} mode): {cases} cases x {} rules, {accepted} accepted texts, {limits} limit hits, {truncated} AST overflows; slowest case {} took {:?}",
        RULES.len(),
        slowest.1,
        slowest.0
    );
}

/// Re-check a reported input: `LOJBAN_ROBUSTNESS_INPUT_HEX=<hex> cargo test --test robustness_tests reported_input`.
/// This uses a fresh parser; a history-dependent report needs the seed/case run instead.
#[test]
fn reported_input_from_hex() {
    on_parser_stack(reported_input_from_hex_inner);
}

fn reported_input_from_hex_inner() {
    let Ok(text) = std::env::var("LOJBAN_ROBUSTNESS_INPUT_HEX") else {
        return;
    };
    let input = from_hex(&text).expect("LOJBAN_ROBUSTNESS_INPUT_HEX is not valid hex");
    if let Some((key, message)) = Sequence::default().check(&input) {
        panic!("{key:?}: {message}\ninput: {}", describe(&input));
    }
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

#[test]
fn hex_report_is_exact_and_reversible() {
    // Negative control: a lossy UTF-8 rendering cannot tell these apart.
    let (ff, fe) = (b"mi \xff".as_slice(), b"mi \xfe".as_slice());
    assert_eq!(String::from_utf8_lossy(ff), String::from_utf8_lossy(fe));
    assert_ne!(to_hex(ff), to_hex(fe));
    assert_ne!(describe(ff), describe(fe));
    let all: Vec<u8> = (0..=255).collect();
    assert_eq!(from_hex(&to_hex(&all)), Some(all));
    assert_eq!(from_hex(&to_hex(ff)).as_deref(), Some(ff));
    assert_eq!(from_hex("6d69ff"), Some(b"mi\xff".to_vec()));
    assert_eq!(from_hex("6d6"), None, "odd length must be rejected");
    assert_eq!(from_hex("zz"), None, "non-hex must be rejected");
}

/// A synthetic subject whose failure depends on history: `zoi` fails only once
/// two earlier inputs contained `x`; `zo` alone fails with a different kind.
struct Synthetic;

#[derive(Clone, Copy, Debug, PartialEq)]
enum SynthKind {
    Zoi,
    Zo,
}

impl Subject for Synthetic {
    type State = usize;
    type Key = SynthKind;
    fn new_state(&self) -> usize {
        0
    }
    fn check(&self, seen: &mut usize, input: &[u8]) -> Option<SynthKind> {
        let has = |pat: &[u8]| input.windows(pat.len()).any(|w| w == pat);
        if *seen >= 2 && has(b"zoi") {
            return Some(SynthKind::Zoi);
        }
        if has(b"zo ") {
            return Some(SynthKind::Zo);
        }
        *seen += usize::from(has(b"x"));
        None
    }
}

fn synthetic_reduce(history: &[&[u8]], input: &[u8], key: SynthKind, budget: usize) -> Reduction {
    let mut replay = |visit: &mut dyn FnMut(&[u8])| history.iter().for_each(|h| visit(h));
    reduce(&Synthetic, &mut replay, history.len(), input, key, budget)
}

#[test]
fn shrink_replays_history_for_state_dependent_failures() {
    let history: [&[u8]; 3] = [b"xu", b"mi", b"xa"];
    let input = b"mi klama zoi gy. ok .gy. le zarci";
    // From a clean state the input passes, so a fresh-parser shrink could not
    // even reproduce it; replaying the history must.
    assert_eq!(Synthetic.check(&mut 0, input), None);
    assert_eq!(
        synthetic_reduce(&history, input, SynthKind::Zoi, 10_000),
        Reduction::History {
            shrunk: b"zoi".to_vec(),
            exhausted: false
        }
    );
    // Without enough budget for a single replay, nothing was re-checked, and
    // the report must not say it was.
    let unverified = synthetic_reduce(&history, input, SynthKind::Zoi, 3);
    assert_eq!(unverified, Reduction::Unverified);
    let line = describe_reduction(SynthKind::Zoi, 3, &unverified);
    assert!(line.contains("NOT re-checked"), "{line}");
    assert!(
        !line.contains("re-checked)") && !line.contains("re-checked;"),
        "{line}"
    );
    // Exactly one replay's budget re-checks the original but leaves none for
    // shrinking: a verified result that is reported as possibly not minimal.
    let verified = synthetic_reduce(&history, input, SynthKind::Zoi, 4);
    assert_eq!(
        verified,
        Reduction::History {
            shrunk: input.to_vec(),
            exhausted: true
        }
    );
    let line = describe_reduction(SynthKind::Zoi, 3, &verified);
    assert!(
        line.contains("re-checked; replay budget exhausted"),
        "{line}"
    );
    assert!(line.contains(&to_hex(input)), "{line}");
    // A partial budget stops early, keeps a re-checked failing input, and says so.
    match synthetic_reduce(&history, input, SynthKind::Zoi, 40) {
        Reduction::History {
            shrunk,
            exhausted: true,
        } => {
            let mut state = 0;
            history
                .iter()
                .for_each(|h| assert!(Synthetic.check(&mut state, h).is_none()));
            assert_eq!(Synthetic.check(&mut state, &shrunk), Some(SynthKind::Zoi));
        }
        other => panic!("expected an exhausted history reduction, got {other:?}"),
    }
    // A wrong history (only one `x`) does not reproduce: fail closed.
    assert_eq!(
        synthetic_reduce(&[b"xu", b"mi"], input, SynthKind::Zoi, 10_000),
        Reduction::NotReproduced
    );
}

#[test]
fn shrink_keeps_the_failure_kind() {
    // Fails as `Zoi` after history; dropping the `i` would turn it into `Zo`
    // (`zo gy`), a different kind that the shrinker must not accept.
    let history: [&[u8]; 2] = [b"x", b"x"];
    let input = b"lu zoi gy. ok .gy. li'u";
    match synthetic_reduce(&history, input, SynthKind::Zoi, 10_000) {
        Reduction::History { shrunk, .. } => assert_eq!(shrunk, b"zoi"),
        other => panic!("unexpected {other:?}"),
    }
    // History-independent failures stay on the cheap fresh path.
    assert_eq!(
        synthetic_reduce(&history, b"le zo mi", SynthKind::Zo, 10_000),
        Reduction::Fresh {
            shrunk: b"zo ".to_vec()
        }
    );
    // The original input must fail with the requested kind, not just any kind.
    assert_eq!(
        synthetic_reduce(&[], b"le zo mi", SynthKind::Zoi, 10_000),
        Reduction::NotReproduced
    );
}

#[test]
fn parser_replay_matches_the_main_loop() {
    on_parser_stack(parser_replay_matches_the_main_loop_inner);
}

fn parser_replay_matches_the_main_loop_inner() {
    // The history replay must leave the parser exactly as the main loop does.
    let mut rng = Rng(7);
    let inputs: Vec<Vec<u8>> = (0..60).map(|_| generate(&mut rng)).collect();
    let mut looped = Box::new(LojbanParser::new());
    for input in &inputs[..59] {
        assert!(step(&mut looped, input).is_ok());
    }
    let subject = Parser(Mode::Peg);
    let mut replayed = subject.new_state();
    for input in &inputs[..59] {
        assert_eq!(subject.check(&mut replayed, input), None);
    }
    for rule in RULES {
        assert_eq!(
            run(&mut looped, &inputs[59], rule),
            run(&mut replayed, &inputs[59], rule)
        );
    }
}

#[test]
fn watchdog_reports_only_a_case_that_overruns() {
    let fired: Arc<Mutex<Vec<Hang>>> = Arc::default();
    let sink = Arc::clone(&fired);
    let watchdog = Watchdog::start(
        Duration::from_millis(100),
        Box::new(move |label, input, elapsed| {
            assert!(elapsed > Duration::from_millis(100));
            sink.lock()
                .unwrap()
                .push((label.to_string(), input.to_vec()));
        }),
    );
    // Many quick cases, and a long pause between cases, do not fire.
    for case in 0..20 {
        watchdog.enter(format!("quick {case}"), b"mi");
        std::thread::sleep(Duration::from_millis(10));
        watchdog.leave();
    }
    std::thread::sleep(Duration::from_millis(300));
    assert!(fired.lock().unwrap().is_empty(), "fired between cases");
    // A case that overruns fires once, with its own label and exact bytes.
    watchdog.enter("slow case".to_string(), b"\xff\xfe");
    std::thread::sleep(Duration::from_millis(400));
    watchdog.leave();
    drop(watchdog);
    let fired = fired.lock().unwrap();
    assert_eq!(*fired, [("slow case".to_string(), b"\xff\xfe".to_vec())]);
}

/// Every file in `tests/corpus/regression` is a sequence of cases separated by
/// `0x1e` (the fuzz target's input format, so a fuzz crash artifact can be
/// added as is). One long-lived parser checks the cases of a file in order.
#[test]
fn regression_corpus_keeps_parser_invariants() {
    on_parser_stack(regression_corpus_keeps_parser_invariants_inner);
}

fn regression_corpus_keeps_parser_invariants_inner() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/regression");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("regression corpus directory")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "bin"))
        .collect();
    files.sort();
    assert!(
        files.len() >= 10,
        "regression corpus has only {} files",
        files.len()
    );
    let watchdog = hang_watchdog();
    let mut total = 0;
    for path in &files {
        let data = std::fs::read(path).unwrap();
        let mut sequence = Sequence::default();
        for (index, case) in cases(&data).enumerate() {
            let result = watchdog.watch(format!("{} case {index}", path.display()), case, || {
                sequence.check(case)
            });
            if let Some((key, message)) = result {
                panic!(
                    "{}: case {index}: {key:?}: {message}\ncase: {}\nfile: {}",
                    path.display(),
                    describe(case),
                    describe(&data)
                );
            }
            total += 1;
        }
    }
    println!("regression corpus: {} files, {total} cases", files.len());
}

#[test]
fn sequence_format_splits_cases() {
    on_parser_stack(sequence_format_splits_cases_inner);
}

fn sequence_format_splits_cases_inner() {
    let data = [&b"mi"[..], b"", b"\xff"].join(&CASE_SEPARATOR);
    assert_eq!(check_sequence(&data), Ok(3));
    assert_eq!(check_sequence(b""), Ok(1));
    assert_eq!(
        cases(b"a\x1e\x1eb").collect::<Vec<_>>(),
        [&b"a"[..], b"", b"b"]
    );
}

#[test]
fn watchdog_deadline_belongs_to_the_case_that_set_it() {
    // The decision and the switch to the next case are interleaved by hand:
    // `poll(now)` is the watchdog's decision at time `now`.
    let limit = Duration::from_millis(100);
    let watchdog = Watchdog::manual(limit);
    let t0 = Instant::now();
    let at = |ms| t0 + Duration::from_millis(ms);
    watchdog.enter_at("A".into(), b"a", at(0));
    // A finishes and B starts just before A's deadline is checked: B must not
    // be reported against A's deadline, and A is no longer running.
    watchdog.leave();
    watchdog.enter_at("B".into(), b"b", at(140));
    assert_eq!(
        watchdog.poll(at(150)),
        None,
        "new case judged by an old deadline"
    );
    // B's own deadline: reported once, with B's label and bytes.
    assert_eq!(watchdog.poll(at(241)), Some(("B".into(), b"b".to_vec())));
    assert_eq!(watchdog.poll(at(400)), None, "reported twice");
    // A finished case is never reported, however late the check.
    watchdog.leave();
    assert_eq!(watchdog.poll(at(10_000)), None, "finished case reported");
    // A snapshot taken at the decision keeps the overdue case's data even if
    // the next case starts right after.
    watchdog.enter_at("C".into(), b"\xff", at(500));
    let hang = watchdog.poll(at(601));
    watchdog.leave();
    watchdog.enter_at("D".into(), b"\xfe", at(602));
    assert_eq!(hang, Some(("C".into(), b"\xff".to_vec())));
    assert_eq!(watchdog.poll(at(650)), None);
    // D finishes before anyone looks: a late check does not report it.
    watchdog.leave();
    assert_eq!(
        watchdog.poll(at(10_000)),
        None,
        "finished case reported late"
    );
}

#[test]
fn watchdog_snapshots_stay_consistent_under_concurrent_switching() {
    // With a zero limit the thread reports whatever case it catches running;
    // every report must pair a label with that same case's bytes.
    let fired: Arc<Mutex<Vec<Hang>>> = Arc::default();
    let sink = Arc::clone(&fired);
    let watchdog = Watchdog::start(
        Duration::ZERO,
        Box::new(move |label, input, _| {
            sink.lock()
                .unwrap()
                .push((label.to_string(), input.to_vec()))
        }),
    );
    let deadline = Instant::now() + Duration::from_millis(300);
    let mut case = 0u32;
    while Instant::now() < deadline {
        watchdog.enter(case.to_string(), &case.to_le_bytes());
        watchdog.leave();
        case += 1;
    }
    drop(watchdog);
    for (label, input) in fired.lock().unwrap().iter() {
        let case: u32 = label.parse().unwrap();
        assert_eq!(
            input,
            &case.to_le_bytes(),
            "label {label} reported with another case's bytes"
        );
    }
}

/// Fails on `zoi`; a check of any input that starts with `z` takes 300 ms.
struct Sleepy;

impl Subject for Sleepy {
    type State = ();
    type Key = SynthKind;
    fn new_state(&self) {}
    fn check(&self, _: &mut (), input: &[u8]) -> Option<SynthKind> {
        if input.first() == Some(&b'z') {
            std::thread::sleep(Duration::from_millis(300));
        }
        input
            .windows(3)
            .any(|w| w == b"zoi")
            .then_some(SynthKind::Zoi)
    }
}

/// A `Write` sink shared with a hang handler.
#[derive(Clone, Default)]
struct SharedLog(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for SharedLog {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn reduction_is_recorded_first_and_every_recheck_is_watched() {
    let log = SharedLog::default();
    let seen = log.clone();
    // Each hang report keeps the log as it was when the hang was detected.
    let hangs: Arc<Mutex<Vec<(Hang, String)>>> = Arc::default();
    let sink = Arc::clone(&hangs);
    let watchdog = Watchdog::start(
        Duration::from_millis(100),
        Box::new(move |label, input, _| {
            let log = String::from_utf8(seen.0.lock().unwrap().clone()).unwrap();
            sink.lock()
                .unwrap()
                .push(((label.to_string(), input.to_vec()), log));
        }),
    );
    let input = b"mi zoi";
    let report = record_then_reduce(
        &Sleepy,
        &watchdog,
        &mut log.clone(),
        "case 7",
        input,
        SynthKind::Zoi,
        &mut |_| {},
        0,
        1000,
    );
    drop(watchdog);
    let hangs = hangs.lock().unwrap();
    // Only shrink candidates start with `z`: the hang is in the reduction.
    assert!(
        !hangs.is_empty(),
        "a hanging shrink candidate was not reported"
    );
    for ((label, bytes), log_then) in hangs.iter() {
        assert_eq!(label, "case 7 (re-check during reduction)");
        assert_eq!(bytes.first(), Some(&b'z'));
        assert!(
            log_then.contains("FAILURE (recorded before reduction): case 7")
                && log_then.contains(&to_hex(input)),
            "original failure not recorded before the reduction: {log_then:?}"
        );
    }
    assert!(report.contains("hex: 7a6f69"), "{report}");
}

#[test]
fn parser_panic_is_reported_with_rule_and_input_and_shrunk() {
    on_parser_stack(parser_panic_is_reported_with_rule_and_input_and_shrunk_inner);
}

fn parser_panic_is_reported_with_rule_and_input_and_shrunk_inner() {
    // Inject a panic for the Cmavo rule on inputs containing `x`.
    let mut runner = |parser: &mut LojbanParser, input: &[u8], rule: StartRule| {
        if rule == StartRule::Cmavo && input.contains(&b'x') {
            panic!("boom at {}", input.len());
        }
        run(parser, input, rule)
    };
    let panic_key = |input: &[u8], runner: &mut invariants::Runner| {
        let mut reused = Box::new(LojbanParser::new());
        let mut fresh = Box::new(LojbanParser::new());
        failure_with(runner, &mut reused, &mut fresh, input)
    };
    let input = b"mi xu klama";
    let (key, message) = panic_key(input, &mut runner).expect("panic not reported");
    assert_eq!(
        key,
        Key {
            rule: StartRule::Cmavo,
            kind: Kind::Panic
        }
    );
    assert!(message.contains("parser panicked: boom at 11"), "{message}");
    assert_eq!(panic_key(b"mi klama", &mut runner), None);
    // The panic is a failure like any other: same key while shrinking.
    let mut shrunk_checks = 0;
    let small = shrink(input, 1000, &mut |candidate| {
        shrunk_checks += 1;
        panic_key(candidate, &mut runner).map(|(k, _)| k) == Some(key)
    });
    assert_eq!(small, b"x");
    assert!(shrunk_checks > 0);
}
