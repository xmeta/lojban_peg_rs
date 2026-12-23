//! 修正済みバグのプロパティベース回帰テスト。
//!
//! 外部クレートに依存しない小さな生成・縮小器（SplitMix64）を使う。各テストは
//! 過去に修正したバグ（Issue 番号を併記）を、固定例ではなく入力空間全体に対する
//! 性質として表現する。失敗時は同一障害を再現した予算付き縮小候補とシードを報告する。
//!
//! `LOJBAN_PROP_SEED` でシード、`LOJBAN_PROP_SCALE` でケース数の倍率を変更できる。

use super::*;
use crate::tables::eval_vy_run;
use crate::vy_cache::VyRunCache;

// ---------------------------------------------------------------------------
// 最小限の PBT 基盤
// ---------------------------------------------------------------------------

pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    pub(crate) fn range(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below(hi - lo + 1)
    }

    pub(crate) fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    pub(crate) fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

pub(crate) fn scaled(cases: usize) -> usize {
    cases * env_u64("LOJBAN_PROP_SCALE", 1) as usize
}

fn name_hash(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

#[derive(Debug)]
struct Failure {
    // Assertion site and stable semantic context, not the changing diagnostic text.
    key: (u32, u32, String),
    detail: String,
}

impl Failure {
    fn new(line: u32, col: u32, context: impl Into<String>, detail: String) -> Self {
        Self {
            key: (line, col, context.into()),
            detail,
        }
    }
}

/// Bounded reduction, accepting only the original failure key.
fn shrink(
    mut input: Vec<u8>,
    mut err: Failure,
    prop: &mut dyn FnMut(&[u8]) -> Result<(), Failure>,
) -> (Vec<u8>, Failure) {
    let mut budget = 3000usize;
    let mut try_candidate =
        |candidate: Vec<u8>, input: &mut Vec<u8>, err: &mut Failure, budget: &mut usize| -> bool {
            if *budget == 0 {
                return false;
            }
            *budget -= 1;
            match prop(&candidate) {
                Err(e) if e.key == err.key => {
                    *input = candidate;
                    *err = e;
                    true
                }
                _ => false,
            }
        };
    loop {
        let mut improved = false;
        let mut chunk = input.len().max(1);
        while chunk >= 1 {
            let mut start = 0;
            while start < input.len() {
                let end = (start + chunk).min(input.len());
                let mut candidate = input[..start].to_vec();
                candidate.extend_from_slice(&input[end..]);
                if try_candidate(candidate, &mut input, &mut err, &mut budget) {
                    improved = true;
                } else {
                    start += chunk;
                }
            }
            chunk /= 2;
        }
        for i in 0..input.len() {
            for simpler in [input[i].to_ascii_lowercase(), b'a'] {
                if simpler < input[i] || (simpler == b'a' && input[i] > b'z') {
                    let mut candidate = input.clone();
                    candidate[i] = simpler;
                    if try_candidate(candidate, &mut input, &mut err, &mut budget) {
                        improved = true;
                        break;
                    }
                }
            }
        }
        if !improved || budget == 0 {
            return (input, err);
        }
    }
}

fn seed_for_case(seed: u64, case: usize) -> u64 {
    seed.wrapping_add((case as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for b in bytes {
        write!(&mut out, "{b:02x}").unwrap();
    }
    out
}

enum Replay {
    Evaluated(Result<(), Failure>),
    HistoryDiverged,
    NoBudget,
}

/// Every attempt starts with new property state and replays the exact prefix.
fn replay<P: FnMut(&[u8]) -> Result<(), Failure>>(
    make_prop: &impl Fn() -> P,
    generate: &impl Fn(&mut Rng) -> Vec<u8>,
    seed: u64,
    case: usize,
    input: &[u8],
    remaining: &mut usize,
) -> Replay {
    let cost = case.saturating_add(1);
    if *remaining < cost {
        return Replay::NoBudget;
    }
    *remaining -= cost;
    let mut prop = make_prop();
    for prior in 0..case {
        let previous = generate(&mut Rng::new(seed_for_case(seed, prior)));
        if prop(&previous).is_err() {
            return Replay::HistoryDiverged;
        }
    }
    Replay::Evaluated(prop(input))
}

/// Keep long-lived state in the original run; use fresh factories for replay.
fn forall<P: FnMut(&[u8]) -> Result<(), Failure>>(
    name: &str,
    cases: usize,
    generate: impl Fn(&mut Rng) -> Vec<u8>,
    make_prop: impl Fn() -> P,
) {
    let base_seed = env_u64("LOJBAN_PROP_SEED", 0x5eed_1234);
    let seed = base_seed ^ name_hash(name);
    let scale = env_u64("LOJBAN_PROP_SCALE", 1);
    let replay_budget = env_u64("LOJBAN_PROP_REPLAY_BUDGET", 40_000);
    let mut prop = make_prop();
    for case in 0..scaled(cases) {
        let case_seed = seed_for_case(seed, case);
        let input = generate(&mut Rng::new(case_seed));
        if let Err(err) = prop(&input) {
            eprintln!(
                "original failure before reduction: {name} case={case} case_seed={case_seed:#x}\n\
                 LOJBAN_PROP_SEED={base_seed} LOJBAN_PROP_SCALE={scale} \
                 LOJBAN_PROP_REPLAY_BUDGET={replay_budget}\n\
                 original_hex={} key={:?} reason={}",
                hex(&input),
                err.key,
                err.detail
            );
            let mut remaining = usize::try_from(replay_budget).unwrap_or(usize::MAX);
            let cost = case.saturating_add(1);
            let mut report = String::new();
            match replay(&make_prop, &generate, seed, case, &input, &mut remaining) {
                Replay::Evaluated(Err(reproduced)) if reproduced.key == err.key => {
                    report.push_str("original independently replayed");
                    if remaining >= cost {
                        let mut diverged = false;
                        let mut candidate = |bytes: &[u8]| {
                            // Reserve one complete replay for the final candidate.
                            if remaining < cost.saturating_mul(2) {
                                return Ok(());
                            }
                            match replay(&make_prop, &generate, seed, case, bytes, &mut remaining) {
                                Replay::Evaluated(result) => result,
                                Replay::HistoryDiverged => {
                                    diverged = true;
                                    Ok(())
                                }
                                Replay::NoBudget => Ok(()),
                            }
                        };
                        let (reduced, _) = shrink(input.clone(), reproduced, &mut candidate);
                        match replay(&make_prop, &generate, seed, case, &reduced, &mut remaining) {
                            Replay::Evaluated(Err(final_err))
                                if !diverged && final_err.key == err.key =>
                            {
                                report.push_str(&format!(
                                    "\nrechecked bounded candidate (not necessarily minimal): \
                                     {}\nreason: {}",
                                    hex(&reduced),
                                    final_err.detail
                                ));
                            }
                            _ => {
                                report.push_str("\nreduction discarded: final replay did not match")
                            }
                        }
                    } else {
                        report.push_str("\nno reduction: replay budget exhausted");
                    }
                }
                Replay::NoBudget => {
                    report.push_str("no reduction: original not rechecked (budget)")
                }
                _ => report.push_str("no reduction: original failure did not reproduce"),
            }
            panic!(
                "property {tick}{name}{tick} failed (case {case}, seed {case_seed:#x})\n\
                 LOJBAN_PROP_SEED={base_seed} LOJBAN_PROP_SCALE={scale} \
                 LOJBAN_PROP_REPLAY_BUDGET={replay_budget}\n\
                 original_hex: {}\nkey: {:?}\nreason: {}\n{report}",
                hex(&input),
                err.key,
                err.detail,
                tick = '\u{60}'
            );
        }
    }
}

macro_rules! ensure_key {
    ($cond:expr, $context:expr, $($fmt:tt)*) => {
        if !$cond {
            return Err(Failure::new(line!(), column!(), $context, format!($($fmt)*)));
        }
    };
}

macro_rules! ensure {
    ($cond:expr, $($fmt:tt)*) => {
        ensure_key!($cond, "", $($fmt)*)
    };
}

// ---------------------------------------------------------------------------
// 文法から抽出する語彙（Trie 生成器とは独立に PEG 本文を読む）
// ---------------------------------------------------------------------------

/// selma'o 規則：(名前, cmavo の綴り列, gismu 代替の綴り列)。PEG の定義順を保つ。
pub(crate) struct SelmaoRule {
    pub(crate) name: String,
    pub(crate) cmavo: Vec<String>,
    pub(crate) gismu: Vec<String>,
}

fn spelling_list(text: &str) -> Vec<String> {
    text.split('/')
        .map(|alt| alt.split_whitespace().collect::<String>())
        .collect()
}

pub(crate) fn selmao_rules() -> Vec<SelmaoRule> {
    let source = include_str!("../grammar/lojban.peg");
    let mut rules = Vec::new();
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((name, expr)) = line.split_once("<-") else {
            continue;
        };
        let name = name.trim();
        let expr = expr.trim();
        if !expr.starts_with("&cmavo")
            || !name.starts_with(|c: char| c.is_ascii_uppercase())
            || name.contains(' ')
        {
            continue;
        }
        let open = expr.find('(').unwrap();
        let close = expr.rfind(')').unwrap();
        let cmavo = spelling_list(&expr[open + 1..close]);
        let mut gismu = Vec::new();
        if let Some(next) = lines.peek() {
            let next = next.trim();
            if let Some(rest) = next.strip_prefix("/ &gismu") {
                let open = rest.find('(').unwrap();
                let close = rest.rfind(')').unwrap();
                gismu = spelling_list(&rest[open + 1..close]);
                lines.next();
            }
        }
        rules.push(SelmaoRule {
            name: name.to_string(),
            cmavo,
            gismu,
        });
    }
    rules
}

/// `selmao_generated.rs` の `SELMAO_<name>` 定数値を名前から引く。
pub(crate) fn selmao_id(name: &str) -> u8 {
    let source = include_str!("selmao_generated.rs");
    let needle = format!("SELMAO_{name}: u8 = ");
    let start = source.find(&needle).expect(&needle) + needle.len();
    let end = start + source[start..].find(';').unwrap();
    source[start..end].parse().unwrap()
}

fn cmavo_vocabulary() -> Vec<String> {
    let mut words: Vec<String> = selmao_rules()
        .into_iter()
        .flat_map(|r| r.cmavo.into_iter().chain(r.gismu))
        .map(|w| w.replace('h', "'"))
        .collect();
    words.sort();
    words.dedup();
    assert!(words.len() > 500, "unexpected cmavo count {}", words.len());
    words
}

const BRIVLA: &[&str] = &[
    "klama",
    "gerku",
    "blanu",
    "zarci",
    "prenu",
    "viska",
    "cadzu",
    "tavla",
    "valsi",
    "broda",
    "brode",
    "blanygerku",
    "nuntavla",
    "xagzmadu",
    "cidjrspageti",
    "bavlamdei",
    "rinsybakni",
];
const CMEVLA: &[&str] = &["djan.", ".alis.", "meris", "la.", "bab"];
const GATES: &[&str] = &["sa", "si", "su", "bu", "zei", "ba'e", "za'e", "zo'u"];
const SPECIAL: &[&str] = &[
    "zo", "zoi", "la'o", "lu", "li'u", "lo'u", "le'u", "si", "sa", "su", "zei", "bu", "ba'e",
    "za'e", "zo'u", "y", "yy", ".y.", "ni'o", ".i", "lo", "cu", "ku", "kei", "vau", "nu",
];

/// 語彙語を確率的に表記揺れさせる（大文字化、' ↔ h、コンマ挿入）。
fn vary_word(rng: &mut Rng, word: &str) -> String {
    let mut w: String = word.to_string();
    if rng.chance(10) {
        w = w.to_ascii_uppercase();
    } else if rng.chance(10) {
        let i = rng.below(w.len());
        w = w
            .char_indices()
            .map(|(j, c)| if i == j { c.to_ascii_uppercase() } else { c })
            .collect();
    }
    if rng.chance(10) {
        w = w.replace('\'', "h");
    }
    if rng.chance(5) && w.len() > 1 {
        let i = rng.range(1, w.len() - 1);
        if w.is_char_boundary(i) {
            w.insert(i, ',');
        }
    }
    w
}

pub(crate) struct TextGen {
    cmavo: Vec<String>,
}

impl TextGen {
    pub(crate) fn new() -> Self {
        Self {
            cmavo: cmavo_vocabulary(),
        }
    }

    fn word(&self, rng: &mut Rng) -> String {
        let roll = rng.below(100);
        let base: String = if roll < 10 {
            rng_pick_str(rng, GATES).to_string()
        } else if roll < 40 {
            rng.pick(&self.cmavo).clone()
        } else if roll < 70 {
            rng.pick(BRIVLA).to_string()
        } else if roll < 78 {
            rng.pick(CMEVLA).to_string()
        } else {
            rng.pick(SPECIAL).to_string()
        };
        let mut w = vary_word(rng, &base);
        // 語境界を揺さぶる後続文字（#18 の反例 saiy / buuy などを含む一般形）
        if rng.chance(if w.len() <= 4 { 30 } else { 10 }) {
            w.push_str(rng_pick_str(
                rng,
                &["y", "iy", "uy", "ay", "'y", "hy", ",y", "i", "u"],
            ));
        }
        w
    }

    fn separator(rng: &mut Rng) -> &'static str {
        rng.pick(&[
            " ", " ", " ", " ", " ", " ", " ", " ", "", ",", ".", "  ", "\n", " .", ". ",
        ])
    }

    /// 文法的に妥当な文を多く含むよう、テンプレートと語のランダム列を混ぜる。
    pub(crate) fn text(&self, rng: &mut Rng, max_words: usize) -> Vec<u8> {
        let mut out = String::new();
        let roll = rng.below(100);
        if roll < 35 {
            const TEMPLATES: &[&str] = &[
                "mi {b}",
                "mi {b} do",
                "lo {b} cu {b}",
                "le {b} ku {c} cu {b} lo {b}",
                "mi {b} {c} do",
                "la {n} {b} .i {c} {b}",
                "mi {b} {a} si {a} do",
                "mi {a} {a} sa {b} do",
                "mi {b} su {a} {b}",
                "zo {a} cu valsi",
                "zo {a} si mi {b}",
                "lu {a} {a} li'u cu {b}",
                "lo'u {a} {a} le'u cu {b}",
                "mi {b} lo {b} zei {b}",
                "mi {a} zei {a} do",
                "mi {a} bu {b}",
                "mi ba'e {a} {b}",
                "ro da zo'u {c} da {b}",
                "mi {b} lo nu do {b} kei {c}",
                "zoi {d} {a} {d} cu valsi",
                "la'o {d} {a} {d}",
                "{c} {c} {b} {c} {c}",
            ];
            let template = *rng.pick(TEMPLATES);
            let delim = if rng.chance(50) {
                "gy".to_string()
            } else {
                self.word(rng)
            };
            let mut rest = template;
            while let Some(i) = rest.find('{') {
                out.push_str(&rest[..i]);
                let kind = rest.as_bytes()[i + 1];
                rest = &rest[i + 3..];
                let w = match kind {
                    b'b' => {
                        let base = rng_pick_str(rng, BRIVLA);
                        vary_word(rng, base)
                    }
                    b'c' => {
                        let base = rng.pick(&self.cmavo).clone();
                        vary_word(rng, &base)
                    }
                    b'n' => rng_pick_str(rng, CMEVLA).to_string(),
                    b'd' => delim.clone(),
                    _ => self.word(rng),
                };
                out.push_str(&w);
            }
            out.push_str(rest);
            if rng.chance(30) {
                out.push_str(" .i ");
                out.push_str(&self.word(rng));
                out.push(' ');
                out.push_str(rng_pick_str(rng, BRIVLA));
            }
        } else {
            let n = rng.range(0, max_words);
            for i in 0..n {
                if i > 0 {
                    out.push_str(Self::separator(rng));
                }
                out.push_str(&self.word(rng));
            }
        }
        let mut bytes = out.into_bytes();
        // ときどき任意バイト・UTF-8 を混入する
        if rng.chance(8) && !bytes.is_empty() {
            let i = rng.below(bytes.len() + 1);
            let noise: &[u8] = rng.pick(&[
                b"\xff".as_slice(),
                b"\0",
                "\u{65e5}".as_bytes(),
                b"'",
                b",",
                b"h",
                b"y",
                b"\t",
            ]);
            bytes.splice(i..i, noise.iter().copied());
        }
        bytes
    }
}

fn rng_pick_str(rng: &mut Rng, items: &[&'static str]) -> &'static str {
    items[rng.below(items.len())]
}

// ---------------------------------------------------------------------------
// 観測と比較のための補助
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    result: i32,
    limit: Option<ParseLimit>,
    ast: Vec<u32>,
    truncated: bool,
}

fn run(p: &mut LojbanParser, s: &[u8], rule: StartRule, ast: bool) -> Outcome {
    let result = if ast {
        p.parse_bytes_ast(s, rule)
    } else {
        p.parse_bytes(s, rule)
    };
    Outcome {
        result,
        limit: p.limit_error(),
        ast: p.ast_slice().to_vec(),
        truncated: p.ast_truncated(),
    }
}

/// AST イベント列が整形式（入れ子・ID・位置の単調性）であることを検査する。
fn ast_well_formed(events: &[u32], len: usize, consumed: usize) -> Result<(), Failure> {
    ensure!(
        events.len().is_multiple_of(2),
        "odd event tape length {}",
        events.len()
    );
    let mut stack: Vec<(u32, u32)> = Vec::new();
    let mut last_pos = 0u32;
    for (i, e) in events.as_chunks::<2>().0.iter().enumerate() {
        let (id, exit, pos) = (e[0] >> 1, e[0] & 1 != 0, e[1]);
        ensure!(
            ast_rule_name(id).is_some(),
            "event {i}: unknown rule id {id}"
        );
        ensure!(pos as usize <= len, "event {i}: position {pos} > len {len}");
        ensure!(
            pos >= last_pos,
            "event {i}: position {pos} goes backwards from {last_pos}"
        );
        last_pos = pos;
        if exit {
            let Some((open, _)) = stack.pop() else {
                return Err(Failure::new(
                    line!(),
                    column!(),
                    "",
                    format!("event {i}: unmatched exit {id}"),
                ));
            };
            ensure!(open == id, "event {i}: exit {id} closes {open}");
        } else {
            stack.push((id, pos));
        }
    }
    ensure!(stack.is_empty(), "unclosed AST nodes {stack:?}");
    if let (Some(first), Some(last)) = (events.first(), events.get(events.len().wrapping_sub(1))) {
        let _ = first;
        ensure!(
            *last as usize == consumed,
            "root ends at {last}, parse consumed {consumed}"
        );
    }
    Ok(())
}

/// v1.0.2 で不可分化したリーフ規則。
fn atomic_ids() -> [u32; 8] {
    [
        "CMEVLA",
        "any_word",
        "fuhivla",
        "gismu",
        "lujvo",
        "zoi_close",
        "zoi_open",
        "zoi_word",
    ]
    .map(|n| ast_rule_id(n).unwrap())
}

fn atomic_leaves(events: &[u32]) -> Result<(), Failure> {
    let atomic = atomic_ids();
    for (i, e) in events.as_chunks::<2>().0.iter().enumerate() {
        if e[0] & 1 == 0 && atomic.contains(&(e[0] >> 1)) {
            ensure_key!(
                events.get(i * 2 + 2) == Some(&(e[0] | 1)),
                format!("{}", e[0] >> 1),
                "atomic node {:?} at event {i} has a child",
                ast_rule_name(e[0] >> 1)
            );
        }
    }
    Ok(())
}

fn reset_for_probe(p: &mut LojbanParser) {
    p.begin_generation();
    p.vy_cache.clear();
    p.limit_error = None;
    p.recursion_depth = 0;
    p.ast_mode = false;
}

// ---------------------------------------------------------------------------
// #18, #6, #22, #25: 消去語・ゲート・FIRST 集合の枝刈りは意味を変えない
// ---------------------------------------------------------------------------

/// 枝刈りあり（本番）と、全位置を候補とみなす枝刈りなしで、戻り値・上限・AST が一致する。
/// #18（母音後続プリフィルタが有効候補を除外）や #25（孤立母音の省略）の類の誤りは
/// すべてこの性質の反例として現れる。
#[test]
fn prop_pruning_never_changes_the_parse() {
    let gen = TextGen::new();
    const RULES: [StartRule; 7] = [
        StartRule::LojbanText,
        StartRule::Lujvo,
        StartRule::Fuhivla,
        StartRule::Gismu,
        StartRule::Brivla,
        StartRule::Cmevla,
        StartRule::Cmavo,
    ];
    forall(
        "pruning_never_changes_the_parse",
        1500,
        |rng| {
            let mut v = gen.text(rng, 10);
            // 開始規則を先頭バイトに符号化する（縮小時も保たれる）
            v.insert(0, b'0' + rng.below(100).min(85) as u8 / 13);
            v
        },
        || {
            let mut pruned = Box::new(LojbanParser::new());
            let mut plain = Box::new(LojbanParser::new());
            plain.no_pruning = true;
            move |input: &[u8]| {
                let Some((&tag, s)) = input.split_first() else {
                    return Ok(());
                };
                let rule = RULES[(tag.wrapping_sub(b'0') as usize) % RULES.len()];
                for ast in [false, true] {
                    let a = run(&mut pruned, s, rule, ast);
                    let b = run(&mut plain, s, rule, ast);
                    ensure_key!(
                        a == b,
                        format!("{rule:?}/{ast}"),
                        "{rule:?} ast={ast}: pruned {a:?} != unpruned {b:?}"
                    );
                }
                Ok(())
            }
        },
    );
}

/// #18: 逆方向走査が記録する各ゲートの最終位置は、全位置の字句分類による
/// 真の最終位置以上（偽陰性ゼロ）である。
#[test]
fn prop_erasure_scan_is_conservative() {
    use crate::tables::selmao::*;
    let gen = TextGen::new();
    let ids = [
        SELMAO_SA,
        SELMAO_SI,
        SELMAO_SU,
        SELMAO_BAhE,
        SELMAO_BU,
        SELMAO_ZEI,
        SELMAO_ZOhU,
    ];
    forall(
        "erasure_scan_is_conservative",
        4000,
        |rng| gen.text(rng, 12),
        || {
            let mut scanner = Box::new(LojbanParser::new());
            let mut reference = Box::new(LojbanParser::new());
            move |s: &[u8]| {
                reset_for_probe(&mut reference);
                let mut truth = [-1i32; 7];
                for pos in 0..s.len() {
                    let (sid, _) = reference.classify_selmao(s, pos as i32);
                    if let Some(i) = ids.iter().position(|&id| id == sid) {
                        truth[i] = pos as i32;
                    }
                }
                if reference.limit_error().is_some() {
                    return Ok(());
                }
                reset_for_probe(&mut scanner);
                scanner.last_sa = -1;
                scanner.last_si = -1;
                scanner.last_su = -1;
                scanner.last_bahe = -1;
                scanner.last_bu = -1;
                scanner.last_zei = -1;
                scanner.last_zohu = -1;
                scanner.scan_erasures(s);
                let got = [
                    scanner.last_sa,
                    scanner.last_si,
                    scanner.last_su,
                    scanner.last_bahe,
                    scanner.last_bu,
                    scanner.last_zei,
                    scanner.last_zohu,
                ];
                if let Some(missed) = got.iter().zip(truth).position(|(&g, t)| g < t) {
                    return Err(Failure::new(
                        line!(),
                        column!(),
                        format!("{}", ids[missed]),
                        format!("scan {got:?} misses true last positions {truth:?}"),
                    ));
                }
                ensure!(
                    scanner.last_pre == got[0].max(got[1]).max(got[3])
                        && scanner.last_guard == scanner.last_pre.max(got[4]).max(got[5]),
                    "derived guards inconsistent"
                );
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// #17: selma'o Trie 分類は PEG の順序付き選択と一致する
// ---------------------------------------------------------------------------

/// PEG の `X <- &cmavo ( w1 / w2 / … ) &post_word [/ &gismu ( … ) &post_word]` を
/// 綴りの定義順に直接評価する参照実装。Trie と最長一致の最適化を使わない。
pub(crate) fn reference_selmao_for_tests(
    p: &mut LojbanParser,
    rules: &[(u8, &SelmaoRule)],
    s: &[u8],
) -> Vec<(u8, i32)> {
    fn literal(p: &mut LojbanParser, s: &[u8], word: &str) -> i32 {
        let mut cur = 0i32;
        for c in word.bytes() {
            cur = match c {
                b'h' => p.r_h(s, cur),
                b'y' => p.r_y(s, cur),
                // 文字規則は `comma* [x]`（#81）
                _ => {
                    let q = crate::tables::skip_commas(s, cur as usize);
                    match s.get(q) {
                        Some(&b) if b.to_ascii_lowercase() == c => q as i32 + 1,
                        _ => -1,
                    }
                }
            };
            if cur < 0 {
                return -1;
            }
        }
        cur
    }
    fn alternative(
        p: &mut LojbanParser,
        s: &[u8],
        guard_ok: bool,
        words: &[String],
    ) -> Option<i32> {
        if !guard_ok {
            return None;
        }
        // 順序付き選択：最初に一致した綴りで確定し、後続の &post_word 失敗で再試行しない
        let end = words.iter().map(|w| literal(p, s, w)).find(|&e| e >= 0)?;
        (p.r_post_word(s, end) >= 0).then_some(end)
    }
    let mut hits = Vec::new();
    for &(id, rule) in rules {
        let is_cmavo = p.r_cmavo(s, 0) >= 0;
        let mut end = alternative(p, s, is_cmavo, &rule.cmavo);
        if end.is_none() && !rule.gismu.is_empty() {
            let is_gismu = p.r_gismu(s, 0) >= 0;
            end = alternative(p, s, is_gismu, &rule.gismu);
        }
        if let Some(end) = end {
            hits.push((id, end));
        }
    }
    hits
}

#[test]
fn prop_trie_classification_matches_peg_ordered_choice() {
    let rules = selmao_rules();
    let with_ids: Vec<(u8, &SelmaoRule)> = rules.iter().map(|r| (selmao_id(&r.name), r)).collect();
    assert_eq!(with_ids.len(), 121, "selma'o class count");
    let vocab = cmavo_vocabulary();
    forall(
        "trie_classification_matches_peg_ordered_choice",
        4000,
        |rng| {
            let base = rng.pick(&vocab).clone();
            let mut w = vary_word(rng, &base);
            // 語境界の成否を揺さぶる接尾辞（#17 の反例 deiy / faiy … を含む族）
            let suffix = *rng.pick(&[
                "", "", " ", "y", "iy", "uy", "yy", "a", "i", "'u", "'", "h", ",", ".", "n", "mi",
                "klama", " klama", "Y", ",y", "ai", "\u{ff}",
            ]);
            w.push_str(suffix);
            if rng.chance(15) {
                w.push_str(&rng.pick(&vocab).clone());
            }
            w.into_bytes()
        },
        || {
            let mut trie = Box::new(LojbanParser::new());
            let mut peg = Box::new(LojbanParser::new());
            let with_ids = with_ids.as_slice();
            move |s: &[u8]| {
                reset_for_probe(&mut trie);
                let got = trie.classify_selmao(s, 0);
                let trie_limited = trie.limit_error().is_some();
                reset_for_probe(&mut peg);
                let hits = reference_selmao_for_tests(&mut peg, with_ids, s);
                if trie_limited || peg.limit_error().is_some() {
                    return Ok(());
                }
                // 暗黙の不変条件：同一位置で成立する selma'o は高々 1 つ
                ensure!(hits.len() <= 1, "several selma'o classes match: {hits:?}");
                let want = hits.first().copied().unwrap_or((0, -1));
                ensure!(got == want, "trie {got:?} != PEG {want:?}");
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// #4 (BUG-002): 世代番号の周回で古いメモ・トークン分類が復活しない
// ---------------------------------------------------------------------------

#[test]
fn prop_generation_wrap_never_revives_stale_results() {
    let gen = TextGen::new();
    forall(
        "generation_wrap_never_revives_stale_results",
        600,
        |rng| {
            let a = gen.text(rng, 8);
            let b = gen.text(rng, 8);
            // 先頭バイト：周回前の残り世代数、続いて a \0\0 b
            let mut v = vec![rng.below(32) as u8];
            v.extend(a);
            v.extend_from_slice(b"\0\0");
            v.extend(b);
            v
        },
        || {
            let mut reused = Box::new(LojbanParser::new());
            let mut fresh = Box::new(LojbanParser::new());
            move |input: &[u8]| {
                let Some((&offset, rest)) = input.split_first() else {
                    return Ok(());
                };
                let split = rest
                    .windows(2)
                    .position(|w| w == b"\0\0")
                    .unwrap_or(rest.len());
                let (a, b) = (&rest[..split], rest.get(split + 2..).unwrap_or(&[]));
                for rule in [StartRule::LojbanText, StartRule::Cmavo] {
                    // a を周回後と同じ小さな世代番号で解析し、その結果をキャッシュに残す。
                    // 世代番号は前進のみ（公開 API で到達可能な状態）とするため新品から始める。
                    *reused = LojbanParser::new();
                    reused.gen = offset as u32 % 3;
                    let _ = run(&mut reused, a, rule, offset & 4 != 0);
                    // 世代番号を前方へ飛ばし（間の解析を省略したのと同値）、次の解析で周回させて
                    // b の世代を a の世代と衝突させる
                    reused.gen = LojbanParser::GEN_MAX - (offset as u32 >> 3) % 3;
                    for ast in [false, true] {
                        let got = run(&mut reused, b, rule, ast);
                        *fresh = LojbanParser::new();
                        let want = run(&mut fresh, b, rule, ast);
                        ensure_key!(
                            got == want,
                            format!("{rule:?}/{ast}"),
                            "{rule:?} ast={ast} gen={}: reused {got:?} != fresh {want:?}",
                            reused.gen
                        );
                        ensure_key!(
                            reused.max_pos() == fresh.max_pos(),
                            format!("{rule:?}/{ast}"),
                            "max_pos {} != {}",
                            reused.max_pos(),
                            fresh.max_pos()
                        );
                    }
                }
                Ok(())
            }
        },
    );
}

/// #4 の直接形：周回前に残った 1 エントリのトークン分類が、周回後の同じ世代番号・
/// 同じ位置で別入力に対して再利用されない。
#[test]
fn prop_token_classification_survives_no_generation_wrap() {
    let vocab = cmavo_vocabulary();
    forall(
        "token_classification_survives_no_generation_wrap",
        2000,
        |rng| {
            let a = rng.pick(&vocab).clone();
            let b = if rng.chance(50) {
                rng.pick(&vocab).clone()
            } else {
                rng_pick_str(rng, BRIVLA).to_string()
            };
            let prefix = " ".repeat(rng.below(3));
            format!("{prefix}{a}\0{prefix}{b}").into_bytes()
        },
        || {
            let mut reused = Box::new(LojbanParser::new());
            let mut fresh = Box::new(LojbanParser::new());
            move |input: &[u8]| {
                let Some(split) = input.iter().position(|&b| b == 0) else {
                    return Ok(());
                };
                let (a, b) = (&input[..split], &input[split + 1..]);
                let pos = a.iter().take_while(|&&c| c == b' ').count() as i32;
                *reused = LojbanParser::new();
                reused.gen = 0;
                reset_for_probe(&mut reused);
                let _ = reused.classify_selmao(a, pos);
                reused.gen = LojbanParser::GEN_MAX;
                reset_for_probe(&mut reused);
                ensure!(reused.gen == 1, "generation did not wrap");
                let got = reused.classify_selmao(b, pos);
                reset_for_probe(&mut fresh);
                let want = fresh.classify_selmao(b, pos);
                ensure!(got == want, "after wrap {got:?} != fresh {want:?}");
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// #7 (RISK-003) の一般形：メモ化は解析結果・上限・AST を変えない
// ---------------------------------------------------------------------------

/// メモ化あり（本番）と参照を無効化した解析で、戻り値・上限・AST 全体が一致する。
/// AST モードで成功結果を再利用すると部分木が欠落するが、欠落した AST も入れ子は
/// 整合するため構造検査では検出できない。この性質で検出する。
#[test]
fn prop_memoization_never_changes_the_parse() {
    let gen = TextGen::new();
    forall(
        "memoization_never_changes_the_parse",
        1000,
        |rng| {
            let mut v = vec![rng.range(4, 130) as u8];
            v.extend(gen.text(rng, 7));
            v
        },
        || {
            let mut memo = Box::new(LojbanParser::new());
            let mut bare = Box::new(LojbanParser::new());
            bare.no_memo = 1;
            move |input: &[u8]| {
                let Some((&limit, s)) = input.split_first() else {
                    return Ok(());
                };
                memo.set_recursion_limit(limit as usize);
                bare.set_recursion_limit(limit as usize);
                for ast in [false, true] {
                    let a = run(&mut memo, s, StartRule::LojbanText, ast);
                    let b = run(&mut bare, s, StartRule::LojbanText, ast);
                    // メモ化ありの呼び出し木はメモ化なしの部分木なので、上限到達は一方向のみ
                    // 含意する（反例 "aaa", 上限 15：メモ化なしのみ上限到達。docs/INVARIANTS.md）。
                    if a.limit.is_some() {
                        ensure_key!(
                            b.limit.is_some(),
                            format!("{ast}"),
                            "limit {limit}: only memoized parse hit it"
                        );
                    }
                    if b.limit.is_none() {
                        ensure_key!(
                            a == b,
                            format!("{ast}"),
                            "limit {limit} ast={ast}: memo {a:?} != no-memo {b:?}"
                        );
                    }
                }
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// #3 (BUG-001): y・母音列の線形化キャッシュは素朴な DP と一致し、仕事量は線形
// ---------------------------------------------------------------------------

#[test]
fn prop_vowel_run_cache_matches_dp() {
    forall(
        "vowel_run_cache_matches_dp",
        400,
        |rng| {
            let n = if rng.chance(10) {
                rng.range(256, 2100)
            } else {
                rng.range(0, 300)
            };
            let alphabet: &[u8] = if rng.chance(50) {
                b"aeiouyAEIOUY"
            } else {
                b"aeiouyAEIOUY yk,'h.\xff"
            };
            (0..n).map(|_| *rng.pick(alphabet)).collect()
        },
        || {
            let mut cache = VyRunCache::new();
            let mut oracle = VyRunCache::new();
            move |s: &[u8]| {
                cache.clear();
                // 前進・後退の両方向で全位置を問い合わせる
                for pos in (0..s.len()).chain((0..s.len()).rev()) {
                    let got = cache.eval(s, pos);
                    let want = eval_vy_run(s, pos, &mut oracle);
                    ensure!(got == want, "pos {pos}: cache {got:?} != DP {want:?}");
                }
                // 1 位置 2 回の問い合わせで線形（実測 6〜46/バイト）。二次の再走査は
                // n ≳ 140 でこの上限を超える。
                let n = s.len() as u64;
                ensure!(
                    cache.work <= 128 * n + 1024,
                    "cache work {} for {n} bytes",
                    cache.work
                );
                Ok(())
            }
        },
    );
}

#[test]
fn prop_public_vowel_run_work_is_linear() {
    forall(
        "public_vowel_run_work_is_linear",
        120,
        |rng| {
            let n = rng.range(1, 6000);
            let pattern: &[u8] =
                rng.pick(&[b"y".as_slice(), b"aiy", b"yya", b"aeiouy", b"y y", b"ya'y"]);
            let mut v: Vec<u8> = (0..n).map(|i| pattern[i % pattern.len()]).collect();
            if rng.chance(50) {
                let mut prefix = b"mi ".to_vec();
                prefix.append(&mut v);
                v = prefix;
            }
            v
        },
        || {
            let mut p = Box::new(LojbanParser::new());
            move |s: &[u8]| {
                for rule in [StartRule::LojbanText, StartRule::Cmavo] {
                    let plain = run(&mut p, s, rule, false);
                    let budget = 1024 * s.len() as u64 + 4096;
                    ensure_key!(
                        p.vy_cache.work <= budget,
                        format!("{rule:?}"),
                        "{rule:?}: vowel work {} > {budget}",
                        p.vy_cache.work
                    );
                    let ast = run(&mut p, s, rule, true);
                    ensure_key!(
                        (plain.result, plain.limit) == (ast.result, ast.limit),
                        format!("{rule:?}"),
                        "{rule:?}: plain {plain:?} vs AST {ast:?}"
                    );
                }
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// #7 (RISK-003): 再帰上限とメモ化の相互作用
// ---------------------------------------------------------------------------

#[test]
fn prop_recursion_limit_is_all_or_nothing() {
    // 上限なし側（10,000）の降下は既定のテストスレッドのスタックを超えうる（debug・シード 129 で
    // スタック溢れ。Codex レビュー 4）。明示した大きなスタックで実行する。
    crate::rule_contract_tests::on_big_stack(move || {
        let gen = TextGen::new();
        const WRAPPERS: &[(&str, &str)] = &[
            ("lu ", " li'u"),
            ("lo nu ", " kei"),
            ("to ", " toi"),
            ("le ", " ku"),
            ("ke ", " ke'e"),
            ("li vei ", " ve'o"),
            ("mi klama lo nu ", " kei"),
            ("lo'u ", " le'u"),
        ];
        forall(
            "recursion_limit_is_all_or_nothing",
            500,
            |rng| {
                let depth = rng.range(0, 40);
                let mut open = String::new();
                let mut close = String::new();
                for _ in 0..depth {
                    let (o, c) = *rng.pick(WRAPPERS);
                    open.push_str(o);
                    close.insert_str(0, c);
                }
                let core = if rng.chance(70) {
                    "mi klama".to_string()
                } else {
                    String::from_utf8_lossy(&gen.text(rng, 4)).into_owned()
                };
                let mut v = vec![rng.range(1, 64) as u8];
                v.extend(format!("{open}{core}{close}").into_bytes());
                v
            },
            || {
                let mut limited = Box::new(LojbanParser::new());
                let mut unlimited = Box::new(LojbanParser::new());
                unlimited.set_recursion_limit(10_000);
                move |input: &[u8]| {
                    let Some((&limit, s)) = input.split_first() else {
                        return Ok(());
                    };
                    limited.set_recursion_limit(limit as usize);
                    for ast in [false, true] {
                        let got = run(&mut limited, s, StartRule::LojbanText, ast);
                        ensure_key!(
                            limited.recursion_depth == 0,
                            format!("{ast}"),
                            "depth not restored"
                        );
                        let want = run(&mut unlimited, s, StartRule::LojbanText, ast);
                        match got.limit {
                            // 上限到達は解析全体を -1 とし、AST を公開しない
                            Some(_) => ensure_key!(
                                got.result == -1 && got.ast.is_empty() && !got.truncated,
                                format!("{ast}"),
                                "limit hit but result {got:?}"
                            ),
                            // 上限に達しなかった解析は上限なしと完全に一致する
                            None => ensure_key!(
                                got == want,
                                format!("{ast}"),
                                "limit {limit}: {got:?} != unlimited {want:?}"
                            ),
                        }
                    }
                    // 上限到達後もパーサーは再利用できる
                    limited.set_recursion_limit(DEFAULT_RECURSION_LIMIT);
                    let reuse = run(&mut limited, b"mi klama", StartRule::LojbanText, true);
                    ensure!(
                        reuse.result == 8 && reuse.limit.is_none() && !reuse.ast.is_empty(),
                        "parser not reusable: {reuse:?}"
                    );
                    Ok(())
                }
            },
        );
    });
}

// ---------------------------------------------------------------------------
// v1.0.2（不可分リーフ）、AST 容量超過のトランザクション性、AST と通常解析の一致
// ---------------------------------------------------------------------------

#[test]
fn prop_ast_is_transactional_well_formed_and_atomic() {
    let gen = TextGen::new();
    forall(
        "ast_is_transactional_well_formed_and_atomic",
        800,
        |rng| {
            if rng.chance(5) {
                // AST 容量 (32,768 語) を超える長文
                let n = rng.range(500, 1400);
                let mut v = b"mi klama".to_vec();
                for _ in 0..n {
                    v.extend_from_slice(b" .i mi klama");
                }
                v
            } else {
                gen.text(rng, 14)
            }
        },
        || {
            let mut p = Box::new(LojbanParser::new());
            move |s: &[u8]| {
                let plain = run(&mut p, s, StartRule::LojbanText, false);
                let ast = run(&mut p, s, StartRule::LojbanText, true);
                ensure!(
                    (plain.result, plain.limit) == (ast.result, ast.limit),
                    "plain {:?} vs AST {:?}",
                    (plain.result, plain.limit),
                    (ast.result, ast.limit)
                );
                ensure!(plain.ast.is_empty(), "plain mode exposed AST events");
                if ast.result < 0 || ast.truncated {
                    ensure!(ast.ast.is_empty(), "failed/truncated parse exposed AST");
                    return Ok(());
                }
                ensure!(!ast.ast.is_empty(), "successful parse has empty AST");
                ensure!(
                    ast.ast[0] == ast_rule_id("text").unwrap() << 1 && ast.ast[1] == 0,
                    "root is not text@0"
                );
                ast_well_formed(&ast.ast, s.len(), ast.result as usize)?;
                atomic_leaves(&ast.ast)?;
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// ZOI 区切り語（256 バイト制限の撤廃・正規化・状態付き再利用）
// ---------------------------------------------------------------------------

/// 区切り語の比較は反射的・対称的で、コンマ・大小文字・h/' の揺れに不変。
#[test]
fn prop_zoi_delimiter_equality_is_a_normalized_equivalence() {
    let vocab = cmavo_vocabulary();
    forall(
        "zoi_delimiter_equality_is_a_normalized_equivalence",
        3000,
        |rng| {
            let a = if rng.chance(50) {
                rng.pick(&vocab).clone()
            } else {
                rng_pick_str(rng, BRIVLA).to_string()
            };
            let b = if rng.chance(50) {
                vary_word(rng, &a)
            } else {
                rng.pick(&vocab).clone()
            };
            [a.as_bytes(), b"\0", b.as_bytes()].concat()
        },
        || {
            move |input: &[u8]| {
                let Some(split) = input.iter().position(|&b| b == 0) else {
                    return Ok(());
                };
                let (a, b) = (&input[..split], &input[split + 1..]);
                let eq = LojbanParser::zoi_delimiters_equal;
                ensure!(eq(a, a) && eq(b, b), "not reflexive");
                ensure!(eq(a, b) == eq(b, a), "not symmetric");
                let canon = |w: &[u8]| -> Vec<u8> {
                    w.iter()
                        .filter(|&&c| c != b',')
                        .map(|c| match c.to_ascii_lowercase() {
                            b'h' => b'\'',
                            c => c,
                        })
                        .collect()
                };
                ensure!(
                    eq(a, b) == (canon(a) == canon(b)),
                    "disagrees with canonical form"
                );
                Ok(())
            }
        },
    );
}

/// 長い区切り語でも全体を比較する（旧 256 バイト制限の回帰）。
#[test]
fn prop_long_zoi_delimiters_are_compared_in_full() {
    forall(
        "long_zoi_delimiters_are_compared_in_full",
        150,
        |rng| {
            let k = rng.range(1, 400);
            let mut v = vec![rng.below(3) as u8];
            v.extend(std::iter::repeat_n(*b"ba", k).flatten());
            v
        },
        || {
            let mut p = Box::new(LojbanParser::new());
            move |input: &[u8]| {
                let Some((&mode, stem)) = input.split_first() else {
                    return Ok(());
                };
                if stem.len() < 2 || stem.len() % 2 != 0 || !stem.chunks(2).all(|c| c == b"ba") {
                    return Ok(()); // 縮小で形が崩れた候補は対象外
                }
                let stem = std::str::from_utf8(stem).unwrap();
                let open = format!("{stem}b");
                let other = format!("{stem}d");
                let ok = p.accepts(&format!("zoi {open} hi {open}"));
                ensure!(ok, "same delimiter rejected (len {})", open.len());
                let mismatch = p.accepts(&format!("zoi {open} hi {other}"));
                ensure!(
                    !mismatch,
                    "different delimiter accepted (len {})",
                    open.len()
                );
                if mode == 1 {
                    let reopened = p.accepts(&format!("zoi {open} hi {other} {open}"));
                    ensure!(reopened, "close after a near-miss rejected");
                }
                Ok(())
            }
        },
    );
}

/// `zoi_word` の結果は問い合わせ順序（他の区切り語での先行評価）に依存しない。
#[test]
fn prop_zoi_word_does_not_leak_between_delimiters() {
    let vocab = cmavo_vocabulary();
    forall(
        "zoi_word_does_not_leak_between_delimiters",
        1500,
        |rng| {
            let base = rng.pick(&vocab).clone();
            let w = vary_word(rng, &base);
            let d1 = rng.pick(&vocab).clone();
            let d2 = if rng.chance(30) {
                w.clone()
            } else {
                rng.pick(&vocab).clone()
            };
            format!("{w} \0{d1}\0{d2}").into_bytes()
        },
        || {
            let mut p = Box::new(LojbanParser::new());
            let mut q = Box::new(LojbanParser::new());
            move |input: &[u8]| {
                let parts: Vec<&[u8]> = input.split(|&b| b == 0).collect();
                let [s, d1, d2] = parts[..] else {
                    return Ok(());
                };
                p.parse_bytes(s, StartRule::Cmavo);
                let first = p.r_zoi_word(s, 0, d1);
                let second = p.r_zoi_word(s, 0, d2);
                let again = p.r_zoi_word(s, 0, d1);
                q.parse_bytes(s, StartRule::Cmavo);
                let fresh = q.r_zoi_word(s, 0, d2);
                ensure!(first == again, "d1 result changed: {first} then {again}");
                ensure!(second == fresh, "d2 result {second} != fresh {fresh}");
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// v1.0.2: ZO はためらい音 y を含む任意の 1 語を引用し、引用語を読み飛ばさない
// ---------------------------------------------------------------------------

#[test]
fn prop_zo_quotes_exactly_the_next_word() {
    let vocab = cmavo_vocabulary();
    let any_word = ast_rule_id("any_word").unwrap();
    forall(
        "zo_quotes_exactly_the_next_word",
        1500,
        |rng| {
            let w = match rng.below(4) {
                0 => "y".repeat(rng.range(1, 5)),
                1 => rng_pick_str(rng, BRIVLA).to_string(),
                _ => rng.pick(&vocab).clone(),
            };
            let w = vary_word(rng, &w);
            let tail = *rng.pick(&[" cu valsi", "", " si mi klama", " .i mi klama"]);
            format!("zo {w}{tail}").into_bytes()
        },
        || {
            let mut p = Box::new(LojbanParser::new());
            let mut plain = Box::new(LojbanParser::new());
            plain.no_pruning = true;
            move |s: &[u8]| {
                if !s.starts_with(b"zo ") {
                    return Ok(()); // 縮小で生成器の定義域を外れた候補
                }
                let got = run(&mut p, s, StartRule::LojbanText, true);
                let want = run(&mut plain, s, StartRule::LojbanText, true);
                ensure!(got == want, "pruned {got:?} != unpruned {want:?}");
                if got.result == s.len() as i32 && !got.truncated {
                    // 引用語は位置 3 から始まる不可分リーフとして記録される
                    let leaf = got
                        .ast
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .position(|e| e[0] == any_word << 1);
                    let Some(i) = leaf else {
                        return Err(Failure::new(
                            line!(),
                            column!(),
                            "",
                            "accepted ZO quotation without any_word leaf".into(),
                        ));
                    };
                    ensure!(
                        got.ast[i * 2 + 1] == 3,
                        "quoted word starts at {}",
                        got.ast[i * 2 + 1]
                    );
                    atomic_leaves(&got.ast)?;
                }
                Ok(())
            }
        },
    );
}

// ---------------------------------------------------------------------------
// 基盤自体の負の対照：縮小器が最小反例へ到達すること
// ---------------------------------------------------------------------------

#[test]
fn shrinker_preserves_failure_key() {
    let mut prop = |s: &[u8]| -> Result<(), Failure> {
        if s.windows(2).any(|w| w == b"si") {
            Err(Failure::new(1, 1, "si", "contains si".into()))
        } else if s.contains(&b's') {
            Err(Failure::new(2, 1, "s", "contains s".into()))
        } else {
            Ok(())
        }
    };
    let original = b"mi klama si do .i ko".to_vec();
    let err = prop(&original).unwrap_err();
    let (reduced, err) = shrink(original, err, &mut prop);
    assert_eq!(reduced, b"si");
    assert_eq!(err.key.2, "si");
}

#[test]
fn replay_recreates_state_and_respects_budget() {
    let factory = || {
        let mut seen = false;
        move |input: &[u8]| {
            if seen && input.contains(&b'z') {
                return Err(Failure::new(1, 1, "history", "history-dependent".into()));
            }
            seen |= input.contains(&b'x');
            Ok(())
        }
    };
    let generate = |_: &mut Rng| b"x".to_vec();
    let mut budget = 3;
    assert!(matches!(
        replay(&factory, &generate, 0, 0, b"z", &mut budget),
        Replay::Evaluated(Ok(()))
    ));
    assert!(matches!(
        replay(&factory, &generate, 0, 1, b"z", &mut budget),
        Replay::Evaluated(Err(err)) if err.key.2 == "history"
    ));
    assert!(matches!(
        replay(&factory, &generate, 0, 1, b"z", &mut budget),
        Replay::NoBudget
    ));
    assert_eq!(hex(b"mi \xff"), "6d6920ff");
    assert_eq!(hex(b"mi \xfe"), "6d6920fe");
}

#[test]
fn pruning_switch_is_observable_in_gate_state() {
    let mut p = Box::new(LojbanParser::new());
    p.no_pruning = true;
    assert!(p.accepts("mi klama"));
    assert_eq!(p.last_guard, i32::MAX);
    p.no_pruning = false;
    assert!(p.accepts("mi klama"));
    assert_eq!(p.last_guard, -1);
}

// ---------------------------------------------------------------------------
// 負の位置（INV-15、葉の関数 8 個のパニック修正）
// ---------------------------------------------------------------------------

/// 任意の規則関数を任意の負の位置で呼んでもパニックせず負の値（失敗）を返し、AST・最遠位置を変えない。
/// 位置 -1 では結果も -1。-1 以外の負の位置では -1 に正規化されない（R-3、下の反例テスト）。
/// 以前は 28 関数が位置 -1 でパニックした（`phonology.rs` の葉 8 関数で `pos as usize` が巨大値になった）。
/// 各ケースで全規則関数を呼ぶ。生成データの先頭 1 バイトが負の位置、残りが入力文。
/// 先頭バイトで負の位置を選び、残りを入力として全規則を呼ぶ。障害キーは
/// （違反の種類・規則・AST モード・位置の区分 −1／それ以外）なので、縮小候補は
/// 同じ規則・同じモードの同じ種類の違反を再現したときだけ採用される。
fn negative_position_holds(
    p: &mut LojbanParser,
    rules: &[(&str, crate::rule_contract_tests::RuleFn)],
    data: &[u8],
) -> Result<(), Failure> {
    let Some((&sel, s)) = data.split_first() else {
        return Ok(());
    };
    // 実際の解析で現れる負の位置は -1 だけなので、半分は -1 にする。
    let pos = match sel {
        0..=127 => -1,
        128 => i32::MIN,
        b => -i32::from(b - 127),
    };
    let class = if pos == -1 { "-1" } else { "<-1" };
    for ast in [false, true] {
        // 実際の解析と同じ状態（世代・ゲート・キャッシュ）を作ってから単独で呼ぶ。
        p.parse_bytes(s, StartRule::LojbanText);
        for &(name, rule) in rules {
            let key = |kind: &str| format!("{kind} {name} ast={ast} pos{class}");
            p.recursion_depth = 0;
            p.limit_error = None;
            p.ast_len = 0;
            p.ast_truncated = false;
            p.ast_mode = ast;
            let max_before = p.max_pos;
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rule(p, s, pos)));
            p.ast_mode = false;
            let Ok(r) = r else {
                *p = LojbanParser::new();
                ensure_key!(
                    false,
                    key("panic"),
                    "{name} panicked at pos={pos}, ast={ast}"
                );
                unreachable!();
            };
            ensure_key!(
                r < 0,
                key("non-negative"),
                "{name}(pos={pos}, ast={ast}) = {r}"
            );
            if pos == -1 {
                ensure_key!(r == -1, key("not -1"), "{name}(pos=-1, ast={ast}) = {r}");
            }
            ensure_key!(
                p.ast_len == 0 && !p.ast_truncated && p.max_pos == max_before,
                key("side effect"),
                "{name}(pos={pos}, ast={ast}) changed AST or farthest position"
            );
        }
    }
    Ok(())
}

/// 負例：負の位置の性質でも、縮小で別の規則の違反にすり替わる候補は採用されない。
/// 規則 `x` は入力に `x` があると、規則 `any` は常に、負の位置で 0 を返す（契約違反）。
#[test]
fn negative_position_shrinking_keeps_the_rule() {
    fn x(_: &mut LojbanParser, s: &[u8], _: i32) -> i32 {
        if s.contains(&b'x') {
            0
        } else {
            -1
        }
    }
    fn any(_: &mut LojbanParser, s: &[u8], _: i32) -> i32 {
        if s.is_empty() {
            -1
        } else {
            0
        }
    }
    let rules: &[(&str, crate::rule_contract_tests::RuleFn)] = &[("x", x), ("any", any)];
    let mut p = Box::new(LojbanParser::new());
    let mut prop = |d: &[u8]| negative_position_holds(&mut p, rules, d);
    let original = b"\x00ab x cd".to_vec();
    let err = prop(&original).unwrap_err();
    assert_eq!(err.key.2, "non-negative x ast=false pos-1");
    let (reduced, err) = shrink(original, err, &mut prop);
    // 先頭（位置の選択）は −1 の区分（0..=127）のまま、入力は `x` の違反を保って "x" になる。
    assert!(matches!(reduced.as_slice(), [0..=127, b'x']), "{reduced:?}");
    assert_eq!(err.key.2, "non-negative x ast=false pos-1");
}

#[test]
fn prop_rules_are_total_at_negative_positions() {
    use crate::rule_contract_tests::RULES;
    let gen = TextGen::new();
    forall(
        "rules_are_total_at_negative_positions",
        300,
        |rng| {
            let mut v = vec![rng.below(256) as u8];
            if rng.chance(30) {
                let n = rng.range(0, 24);
                v.extend((0..n).map(|_| rng.below(256) as u8));
            } else {
                v.extend(gen.text(rng, 6));
            }
            v
        },
        || {
            let mut p = Box::new(LojbanParser::new());
            move |data: &[u8]| negative_position_holds(&mut p, RULES, data)
        },
    );
}

/// R-3（反証）：「負の位置で呼んだ規則関数は -1 を返す」は -1 以外の負の位置では成り立たない。
/// 位置をそのまま返す規則がある（失敗であることは変わらない）。解析器は失敗を -1 でしか表さないため、
/// 実際の解析に -1 以外の負の位置は現れない（入力長の上限、K11）。
#[test]
fn r3_negative_positions_other_than_minus_one_are_not_normalized() {
    let mut p = Box::new(LojbanParser::new());
    let s = b" aa";
    p.parse_bytes(s, StartRule::LojbanText);
    assert_eq!(p.r_CEhE_clause(s, -97), -97);
    assert_eq!(p.r_CEhE_clause(s, -1), -1);
}

// ---------------------------------------------------------------------------
// 規則関数の契約（INV-16・INV-17）をランダム入力で
// ---------------------------------------------------------------------------

/// 規則表 `rules` が入力 `s` で契約を満たすか。障害キーは（違反の種類・規則・AST モード）なので、
/// 縮小候補は同じ規則の同じ種類の違反を再現したときだけ採用される。
fn contract_holds(
    rules: &[(&str, crate::rule_contract_tests::RuleFn)],
    s: &[u8],
) -> Result<(), Failure> {
    if let Some(v) = crate::rule_contract_tests::run_contract(rules, &[s]).first() {
        ensure_key!(false, v.key(), "{v}");
    }
    Ok(())
}

/// 負例：縮小で別の規則の違反にすり替わる候補は採用されない。
/// 規則 `x` は入力に `x` があると、規則 `any` は空でない入力なら位置の契約を破る。
/// "ab x cd" の最初の違反は `x` のもので、"a" などへの縮小は `any` の違反にすり替わるので拒否され、
/// 縮小結果は `x` の違反を保ったまま "x" になる。
#[test]
fn contract_shrinking_keeps_the_rule_and_violation_kind() {
    fn x(_: &mut LojbanParser, s: &[u8], pos: i32) -> i32 {
        if pos >= 0 && s.contains(&b'x') {
            s.len() as i32 + 1
        } else {
            -1
        }
    }
    fn any(_: &mut LojbanParser, s: &[u8], pos: i32) -> i32 {
        if pos >= 0 && !s.is_empty() {
            s.len() as i32 + 1
        } else {
            -1
        }
    }
    let rules: &[(&str, crate::rule_contract_tests::RuleFn)] = &[("x", x), ("any", any)];
    crate::rule_contract_tests::on_big_stack(move || {
        let mut prop = |s: &[u8]| contract_holds(rules, s);
        let original = b"ab x cd".to_vec();
        let err = prop(&original).unwrap_err();
        assert_eq!(err.key.2, "INV-16 x ast=false memo=warm");
        let (reduced, err) = shrink(original, err, &mut prop);
        assert_eq!(reduced, b"x");
        assert_eq!(err.key.2, "INV-16 x ast=false memo=warm");
        // 対照：同じ入力でも `any` だけなら別のキーになる。
        let other = contract_holds(&[("any", any)], b"a").unwrap_err();
        assert_eq!(other.key.2, "INV-16 any ast=false memo=warm");
    });
}

/// 全規則関数 × 全位置（−1..=len）× 通常/AST で、位置・AST の契約（INV-15〜17）がランダム入力でも成り立つ。
/// 固定 14 入力の網羅テスト（`rule_contract_tests.rs`）を入力空間に広げたもの。
#[test]
fn prop_every_rule_satisfies_the_contract_on_random_inputs() {
    use crate::rule_contract_tests::{on_big_stack, RULES};
    on_big_stack(|| {
        let gen = TextGen::new();
        forall(
            "every_rule_satisfies_the_contract_on_random_inputs",
            60,
            move |rng| {
                if rng.chance(25) {
                    let n = rng.range(0, 16);
                    (0..n)
                        .map(|_| *rng.pick(b"aeiouyhbcdfgjklmnprstvxz.' ,AYZ\n0"))
                        .collect()
                } else {
                    gen.text(rng, 5)
                }
            },
            || |s: &[u8]| contract_holds(RULES, s),
        );
    });
}

/// R-4（反証）：「規則関数を位置 0..=len で呼ぶと −1 か pos..=len を返す」は、
/// 解析器の状態（メモ・世代）が別の入力のものだと成り立たない。メモが前の入力の終了位置を返す。
/// 公開 API は解析ごとに新しい世代を始めるので、この状況は内部で規則を直接呼んだときだけ起きる。
/// INV-16 の前提は「状態がその入力の解析で作られた（同じ世代）」こと。
#[test]
fn r4_rule_results_depend_on_the_parse_that_built_the_state() {
    let mut p = Box::new(LojbanParser::new());
    p.parse_bytes(b"mi klama le zarci", StartRule::LojbanText);
    let short = b"mi";
    assert_eq!(p.r_lojban_text(short, 0), 17);
    p.parse_bytes(short, StartRule::LojbanText);
    assert_eq!(p.r_lojban_text(short, 0), 2);
}

// ---------------------------------------------------------------------------
// 有界全数検証：探索でしか確かめていなかった不変条件（INV-7〜14）を、
// 範囲を明記した全入力で検査する。長さは `LOJBAN_EXHAUSTIVE_LEN` で変えられる。
// ---------------------------------------------------------------------------

fn exhaustive_len(default: usize) -> usize {
    std::env::var("LOJBAN_EXHAUSTIVE_LEN")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// `alphabet` からなる長さ `max_len` 以下の全文字列を `f` に渡す。
fn for_all_strings(alphabet: &[u8], max_len: usize, mut f: impl FnMut(&[u8])) -> usize {
    let mut text = Vec::new();
    let mut count = 0;
    for len in 0..=max_len {
        for mut n in 0..alphabet.len().pow(len as u32) {
            text.clear();
            for _ in 0..len {
                text.push(alphabet[n % alphabet.len()]);
                n /= alphabet.len();
            }
            f(&text);
            count += 1;
        }
    }
    count
}

/// 30 記号（小文字 26・`'`・`.`・`,`・空白）。
const SHORT_ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz'., ";

/// INV-7〜12 の有界全数検証：30 記号・長さ L（既定 3、手動で 4）以下の全入力 × 7 開始規則 ×
/// 通常/AST で、次をすべて検査する。
/// - INV-7: 全位置の字句分類はゲート状態に依存しない
/// - INV-8: 各解析の後、メモとトークンキャッシュに現在より新しい世代はない
/// - INV-9: 戻り値は −1 か 0..=len、`max_pos` ≤ len、別の解析器でも同じ結果（決定的）
/// - INV-10: `max_pos` はメモ化の有無に依存しない（上限に達しない場合）
/// - INV-11: 枝刈りの有無で結果・上限・AST が変わらない
/// - INV-12: 上限に達しなければメモ化の有無で結果・AST が変わらない
#[test]
fn exhaustive_parse_invariants_on_short_inputs() {
    use crate::rule_contract_tests::on_big_stack;
    let max_len = exhaustive_len(3);
    let count = on_big_stack(move || {
        const RULES: [StartRule; 7] = [
            StartRule::LojbanText,
            StartRule::Lujvo,
            StartRule::Fuhivla,
            StartRule::Gismu,
            StartRule::Brivla,
            StartRule::Cmevla,
            StartRule::Cmavo,
        ];
        let mut p = Box::new(LojbanParser::new());
        let mut q = Box::new(LojbanParser::new());
        let mut plain = Box::new(LojbanParser::new());
        plain.no_pruning = true;
        let mut bare = Box::new(LojbanParser::new());
        bare.no_memo = 1;
        let mut ga = Box::new(LojbanParser::new());
        let mut gb = Box::new(LojbanParser::new());
        for_all_strings(SHORT_ALPHABET, max_len, |s| {
            let len = s.len() as i32;
            let ctx = String::from_utf8_lossy(s);
            for rule in RULES {
                for ast in [false, true] {
                    let a = run(&mut p, s, rule, ast);
                    // INV-9
                    assert!(
                        a.result == -1 || (0..=len).contains(&a.result),
                        "{ctx:?} {rule:?}"
                    );
                    assert!((0..=len).contains(&p.max_pos()), "{ctx:?} {rule:?} max_pos");
                    let b = run(&mut q, s, rule, ast);
                    assert!(
                        a == b && p.max_pos() == q.max_pos(),
                        "{ctx:?} {rule:?} determinism"
                    );
                    // INV-8
                    assert!(
                        p.cache
                            .iter()
                            .chain(p.costly.slots())
                            .all(|slot| ((slot.key & 0xffff_ffff) >> 10) as u32 <= p.gen),
                        "{ctx:?} memo generation"
                    );
                    assert!(
                        p.tok.iter().all(|&(g, ..)| g <= p.gen),
                        "{ctx:?} token generation"
                    );
                    // INV-11
                    let c = run(&mut plain, s, rule, ast);
                    assert!(
                        a == c,
                        "{ctx:?} {rule:?} ast={ast}: pruning changed {a:?} vs {c:?}"
                    );
                    // INV-10, INV-12
                    let d = run(&mut bare, s, rule, ast);
                    if d.limit.is_none() {
                        assert!(
                            a == d,
                            "{ctx:?} {rule:?} ast={ast}: memo changed {a:?} vs {d:?}"
                        );
                        if !ast {
                            assert_eq!(
                                p.max_pos(),
                                bare.max_pos(),
                                "{ctx:?} {rule:?} max_pos memo"
                            );
                        }
                    }
                }
            }
            // INV-7
            for (parser, value) in [(&mut ga, -1), (&mut gb, i32::MAX)] {
                parser.begin_generation();
                parser.vy_cache.clear();
                gate_states(parser, value);
            }
            for pos in 0..=len {
                assert_eq!(
                    ga.classify_selmao(s, pos),
                    gb.classify_selmao(s, pos),
                    "{ctx:?} at {pos}"
                );
            }
        })
    });
    eprintln!("INV-7..12: checked {count} inputs (length <= {max_len})");
}

fn gate_states(p: &mut LojbanParser, value: i32) {
    p.last_sa = value;
    p.last_si = value;
    p.last_su = value;
    p.last_bahe = value;
    p.last_pre = value;
    p.last_zei = value;
    p.last_bu = value;
    p.last_guard = value;
    p.last_zohu = value;
}

/// INV-13 の有界全数検証：記号 `a A b h H ' ,` からなる長さ 4 以下の全組 (a, b) で、
/// `zoi_delimiters_equal(a, b)` は独立に書いた正規化（コンマ除去・小文字化・h→'）の等号と一致する。
/// 関数の値の等号なので、反射・対称・推移が成り立つ（等価関係）。
#[test]
fn exhaustive_zoi_delimiter_equality_on_short_words() {
    fn reference(w: &[u8]) -> Vec<u8> {
        w.iter()
            .filter(|&&c| c != b',')
            .map(|&c| {
                if c == b'h' || c == b'H' {
                    b'\''
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect()
    }
    let alphabet = b"aAbhH',";
    let mut words = Vec::new();
    for_all_strings(alphabet, exhaustive_len(4), |w| words.push(w.to_vec()));
    let norms: Vec<Vec<u8>> = words.iter().map(|w| reference(w)).collect();
    for (a, na) in words.iter().zip(&norms) {
        for (b, nb) in words.iter().zip(&norms) {
            assert_eq!(
                LojbanParser::zoi_delimiters_equal(a, b),
                na == nb,
                "{a:?} {b:?}"
            );
        }
    }
    eprintln!("INV-13: checked {} pairs", words.len() * words.len());
}

/// INV-14 の有界全数検証：記号 `a i y ' 空白` からなる長さ L（既定 8、手動で 10）以下の全入力で、
/// y・母音列の処理量は 128n + 256 以下（通常/AST、開始規則 text と cmavo）。
/// 漸近的な線形性そのものではなく、この範囲での具体的な上界を示す。長さ 10 以下での
/// 長さごとの最大値は [0, 1, 3, 55, 160, 269, 376, 558, 770, 946, 1196]。
/// 32 未満の母音列は局所 DP で評価するので、短い範囲では 1 バイトあたりの増分が線形より大きい。
#[test]
fn exhaustive_vowel_run_work_bound_on_short_inputs() {
    use crate::rule_contract_tests::on_big_stack;
    let max_len = exhaustive_len(8);
    let count = on_big_stack(move || {
        let mut p = Box::new(LojbanParser::new());
        let mut max_work = vec![0u64; max_len + 1];
        let n = for_all_strings(b"aiy' ", max_len, |s| {
            for rule in [StartRule::LojbanText, StartRule::Cmavo] {
                for ast in [false, true] {
                    run(&mut p, s, rule, ast);
                    let budget = 128 * s.len() as u64 + 256;
                    if let Some(m) = max_work.get_mut(s.len()) {
                        *m = (*m).max(p.vy_cache.work);
                    }
                    assert!(
                        p.vy_cache.work <= budget,
                        "{:?} {rule:?}: work {} > {budget}",
                        String::from_utf8_lossy(s),
                        p.vy_cache.work
                    );
                }
            }
        });
        eprintln!("max work by length: {max_work:?}");
        n
    });
    eprintln!("INV-14: checked {count} inputs");
}

/// トークン分類キャッシュの有無の比較。上限到達は一方向の含意だけを許す：キャッシュありで上限に
/// 達するならなしでも達し、なしで達しない解析は、あり側と結果・上限・AST・切り詰め（`Outcome`）と
/// 診断位置 `max_pos` がすべて一致する（INV-10 のメモ表と同じ範囲）。比較側は `no_memo = 2`：メモ表は
/// 有効のまま、トークンキャッシュだけを無効にするので、差はトークンキャッシュだけに由来する。
/// 枠数は統合前 main と同じ 1（`TOK_SLOTS`）。
fn token_cache_case(
    cached: &mut LojbanParser,
    bare: &mut LojbanParser,
    s: &[u8],
    rule: StartRule,
    ast: bool,
) -> Result<TokenCacheCase, String> {
    let a = run(cached, s, rule, ast);
    let am = cached.max_pos();
    let b = run(bare, s, rule, ast);
    let bm = bare.max_pos();
    match (a.limit.is_some(), b.limit.is_some()) {
        (true, false) => Err(format!(
            "only the token-cached parse hit the limit: {a:?} / {b:?}"
        )),
        (false, true) => Ok(TokenCacheCase::LimitRemoved),
        (true, true) => Ok(TokenCacheCase::BothLimited),
        (false, false) if a != b => Err(format!("result changed: {a:?} != {b:?}")),
        (false, false) if am != bm => Err(format!("max_pos only changed: {am} != {bm}")),
        (false, false) => Ok(TokenCacheCase::Same),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum TokenCacheCase {
    Same,
    BothLimited,
    LimitRemoved,
}

#[test]
fn prop_token_cache_only_removes_recursion_limit_hits() {
    let gen = TextGen::new();
    forall(
        "token_cache_only_removes_recursion_limit_hits",
        1000,
        |rng| {
            let mut v = vec![rng.range(4, 130) as u8];
            v.extend(gen.text(rng, 7));
            v
        },
        || {
            let mut cached = Box::new(LojbanParser::new());
            let mut bare = Box::new(LojbanParser::new());
            bare.no_memo = 2;
            move |input: &[u8]| {
                let Some((&limit, s)) = input.split_first() else {
                    return Ok(());
                };
                cached.set_recursion_limit(limit as usize);
                bare.set_recursion_limit(limit as usize);
                for ast in [false, true] {
                    let r = token_cache_case(&mut cached, &mut bare, s, StartRule::LojbanText, ast);
                    ensure_key!(r.is_ok(), format!("{ast}"), "limit {limit}: {r:?}");
                }
                Ok(())
            }
        },
    );
}

/// 低い上限の行列（上限 1〜40 × 全 7 開始規則 × 通常/AST × 入力）で、トークンキャッシュの有無を
/// 分類する。許されるのは「同一」「両方上限」「キャッシュありだけが上限を避ける」だけで、逆向き・
/// 結果の変化・`max_pos` だけの変化は 0 件でなければならない。
#[test]
fn token_cache_matrix_over_limits_rules_and_modes() {
    const RULES: [StartRule; 7] = [
        StartRule::LojbanText,
        StartRule::Lujvo,
        StartRule::Fuhivla,
        StartRule::Gismu,
        StartRule::Brivla,
        StartRule::Cmevla,
        StartRule::Cmavo,
    ];
    let mut cached = Box::new(LojbanParser::new());
    let mut bare = Box::new(LojbanParser::new());
    bare.no_memo = 2;
    let mut counts = std::collections::HashMap::new();
    for text in [
        &b"lo mu broda"[..],
        b"mi klama le zarci",
        b"lo nu mi klama kei cu barda",
        b"zoi gy. abc .gy cu valsi",
        b"bi'u zei dirba bu ku",
        b"brodrkoja'a",
    ] {
        for limit in 1..=40 {
            cached.set_recursion_limit(limit);
            bare.set_recursion_limit(limit);
            for rule in RULES {
                for ast in [false, true] {
                    let ctx = format!(
                        "{:?} {rule:?} limit={limit} ast={ast}",
                        String::from_utf8_lossy(text)
                    );
                    let case = token_cache_case(&mut cached, &mut bare, text, rule, ast)
                        .unwrap_or_else(|e| panic!("{ctx}: {e}"));
                    *counts.entry(case).or_insert(0usize) += 1;
                }
            }
        }
    }
    eprintln!("token cache matrix: {counts:?}");
    assert_eq!(counts.values().sum::<usize>(), 6 * 40 * 7 * 2);
    assert!(counts.get(&TokenCacheCase::Same).copied().unwrap_or(0) > 0);
}
