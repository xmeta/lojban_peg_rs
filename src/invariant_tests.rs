//! 暗黙の不変条件の検証（docs/INVARIANTS.md と対応）。
//!
//! 有限の構造（Trie 表、生成コード中の規則 ID、再帰ガードの形）は全数検査で証明し、
//! 入力空間に依存する性質はプロパティテストで反例を探索する。コンパイル時に決まる
//! 算術的性質は `lib.rs` の `const` アサーションで証明している。

use super::*;
use crate::prop_tests::{
    reference_selmao_for_tests, scaled, selmao_id, selmao_rules, Rng, TextGen,
};
use crate::tables::{TRIE_NODES, TRIE_ROOT, TRIE_SYM};

fn digits(s: &str) -> u32 {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    s[..end].parse().unwrap()
}

/// 規則関数のソース。
const SOURCES: [&str; 3] = [
    include_str!("grammar.rs"),
    include_str!("erasure.rs"),
    include_str!("phonology.rs"),
];

/// INV-1: メモ化キーは (位置, 世代, 規則) について単射。
/// キー = pos << 32 | (gen << 10 | rule_id)。gen ≤ GEN_MAX は const で証明済み。
/// 残る前提「全メモ規則 ID が相異なり 1024 未満」を生成コード全体の走査で証明する。
#[test]
fn inv1_memo_rule_ids_are_unique_and_below_1024() {
    let mut ids: Vec<(u32, String)> = Vec::new();
    for source in SOURCES {
        let mut current = String::new();
        for line in source.lines() {
            if let Some(i) = line.find("fn r_") {
                current = line[i + 3..line[i..].find('(').unwrap() + i].to_string();
            }
            for site in [
                "memo_key(pos, ",
                "memo_lookup!(self, pos, ",
                "memo_lookup_pure!(self, pos, ",
            ] {
                if let Some(i) = line.find(site) {
                    let rest = &line[i + site.len()..];
                    if rest.starts_with(|c: char| c.is_ascii_digit()) {
                        ids.push((digits(rest), current.clone()));
                    }
                }
            }
            // `eval_selmao_clause(s, pos, SELMAO_X, ast_id, memo_rid)` の第 5 引数
            if let Some(i) = line.find("eval_selmao_clause(s, pos, SELMAO_") {
                let args: Vec<&str> = line[i..].split([',', ')']).collect();
                ids.push((digits(args[4].trim()), current.clone()));
            }
        }
    }
    // `X_sa` のメモの番号は `Sa` の種類から計算する。
    ids.extend(crate::erasure::SA_MEMO_IDS.map(|id| (id, "sa_erased".to_string())));
    assert!(ids.len() > 200, "too few memo sites found: {}", ids.len());
    let mut sorted = ids.clone();
    sorted.sort();
    for w in sorted.windows(2) {
        assert_ne!(
            w[0].0, w[1].0,
            "memo id shared by {} and {}",
            w[0].1, w[1].1
        );
    }
    let max = sorted.last().unwrap().0;
    assert!(max < 1024, "memo id {max} overlaps the generation bits");
    eprintln!("memo ids: {} sites, max {max}", ids.len());
}

/// INV-2: 空きスロット（key = 0）は生存中の検索と一致しない。
/// 解析中の世代は常に 1 以上なので、検索キーの下位 32 ビットは 1024 以上。
#[test]
fn inv2_live_generation_is_never_zero() {
    let mut p = Box::new(LojbanParser::new());
    for gen in [0, 1, LojbanParser::GEN_MAX - 1, LojbanParser::GEN_MAX] {
        p.gen = gen;
        p.begin_generation();
        assert!(p.gen >= 1 && p.gen <= LojbanParser::GEN_MAX);
        assert!(p.memo_key(0, 0) & 0xffff_ffff >= 1024);
    }
}

/// INV-3: selma'o Trie は木（各ノードに到達経路は 1 つ）で、全添字は範囲内。
/// 任意の経路上の候補（selma'o 付きノード）は高々 8 個で、`classify_selmao` の
/// 固定長配列 `cands: [_; 8]` は溢れない。全ノードの深さ優先探索による証明。
#[test]
fn inv3_trie_is_a_tree_and_candidate_buffer_cannot_overflow() {
    let mut visited = vec![false; TRIE_NODES.len()];
    let mut max_candidates = 0;
    let mut max_depth = 0;
    let mut stack: Vec<(usize, usize, usize)> = Vec::new();
    let mut roots: Vec<usize> = TRIE_ROOT
        .iter()
        .map(|&r| r as usize)
        .filter(|&r| r != 0)
        .collect();
    roots.sort();
    roots.dedup();
    for root in roots {
        stack.push((root, 0, 1));
    }
    while let Some((node, cands, depth)) = stack.pop() {
        assert!(node < TRIE_NODES.len(), "node index {node} out of range");
        assert!(!visited[node], "node {node} reachable twice: not a tree");
        visited[node] = true;
        let n = &TRIE_NODES[node];
        let cands = cands + usize::from(n.selmao != 0);
        max_candidates = max_candidates.max(cands);
        max_depth = max_depth.max(depth);
        assert_eq!(
            n.has_child != 0,
            n.next.iter().any(|&c| c != 0),
            "has_child of {node}"
        );
        for &child in &n.next {
            if child != 0 {
                stack.push((child as usize, cands, depth + 1));
            }
        }
    }
    assert!(
        max_candidates <= 8,
        "a Trie path has {max_candidates} candidates"
    );
    assert!(visited[1..].iter().all(|&v| v), "unreachable Trie nodes");
    // 記号表は 0..=7 のみ（7 = 遷移なし）
    assert!(TRIE_SYM.iter().all(|&s| s <= 7));
    eprintln!(
        "Trie: {} nodes, max depth {max_depth}, max candidates per path {max_candidates}",
        TRIE_NODES.len() - 1
    );
}

/// INV-4: 再帰深さは解析ごとに 0 へ戻る。全 41 箇所の再帰ガードが
/// `if !enter { return -1; } let res = f(s, pos); depth -= 1; res` の形で、ガード通過後に
/// 早期 return がないことを生成コードの走査で証明する（関数は panic しない前提）。
#[test]
fn inv4_every_recursion_guard_is_balanced() {
    let mut sites = 0;
    for source in SOURCES {
        let lines: Vec<&str> = source.lines().map(str::trim).collect();
        for (i, line) in lines.iter().enumerate() {
            if *line != "if !self.enter_recursive_rule() {" {
                continue;
            }
            sites += 1;
            assert_eq!(lines[i + 1], "return -1;", "line {i}");
            assert_eq!(lines[i + 2], "}", "line {i}");
            assert!(
                lines[i + 3].starts_with("let res = self.r_")
                    && lines[i + 3].ends_with("(s, pos);"),
                "guarded call at line {i}: {}",
                lines[i + 3]
            );
            assert_eq!(lines[i + 4], "self.recursion_depth -= 1;", "line {i}");
            assert_eq!(lines[i + 5], "res", "line {i}");
            assert_eq!(lines[i + 6], "}", "line {i}");
        }
    }
    let enters = SOURCES
        .iter()
        .map(|s| s.matches("enter_recursive_rule()").count())
        .sum::<usize>();
    assert_eq!(sites, enters, "a recursion guard has an unexpected shape");
    assert_eq!(sites, 45);
}

/// INV-5: 同一位置で成立する selma'o は高々 1 つで、Trie 分類はその唯一の解と一致する。
/// 全 597 綴り × 接尾辞族 × 大小文字の全数（有界）検査。`classify_selmao` が最長候補を
/// 返す最適化は、この排他性があって初めて PEG の各句の個別評価と等価になる。
#[test]
fn inv5_selmao_classes_are_mutually_exclusive_on_all_spellings() {
    let rules = selmao_rules();
    let with_ids: Vec<_> = rules.iter().map(|r| (selmao_id(&r.name), r)).collect();
    let mut words: Vec<String> = rules
        .iter()
        .flat_map(|r| r.cmavo.iter().chain(&r.gismu).cloned())
        .collect();
    words.sort();
    words.dedup();
    assert_eq!(words.len(), 597 + 5, "597 cmavo + broda..brodu");
    let suffixes = [
        "", " ", ".", ",", "y", "iy", "uy", "ay", "'y", "hy", ",y", "a", "i", "u", "'u", "'", "n",
        "mi", "klama", "nu", "Y", "\u{ff}", " klama",
    ];
    let mut trie = Box::new(LojbanParser::new());
    let mut peg = Box::new(LojbanParser::new());
    let mut cases = 0;
    for word in &words {
        let spellings = [
            word.replace('h', "'"),
            word.replace('h', "'").to_ascii_uppercase(),
        ];
        for spelling in &spellings {
            for suffix in suffixes {
                let s = format!("{spelling}{suffix}").into_bytes();
                trie.begin_generation();
                trie.vy_cache.clear();
                let got = trie.classify_selmao(&s, 0);
                peg.begin_generation();
                peg.vy_cache.clear();
                let hits = reference_selmao_for_tests(&mut peg, &with_ids, &s);
                assert!(
                    hits.len() <= 1,
                    "{:?}: several classes {hits:?}",
                    String::from_utf8_lossy(&s)
                );
                assert_eq!(
                    got,
                    hits.first().copied().unwrap_or((0, -1)),
                    "{:?}",
                    String::from_utf8_lossy(&s)
                );
                cases += 1;
            }
        }
    }
    eprintln!("selma'o exclusivity: {cases} inputs");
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

/// INV-6: 字句分類（`classify_selmao`）はゲート状態に依存しない。
/// `scan_erasures` は走査中（ゲート未確定の状態）に分類を呼ぶため、この独立性が
/// 走査結果の正しさの前提になる。
#[test]
fn inv6_classification_does_not_depend_on_gate_state() {
    let gen = TextGen::new();
    let mut a = Box::new(LojbanParser::new());
    let mut b = Box::new(LojbanParser::new());
    let mut rng = Rng::new(6);
    for _ in 0..1500 {
        let s = gen.text(&mut rng, 10);
        a.begin_generation();
        a.vy_cache.clear();
        b.begin_generation();
        b.vy_cache.clear();
        gate_states(&mut a, -1);
        gate_states(&mut b, i32::MAX);
        for pos in 0..s.len() as i32 {
            assert_eq!(
                a.classify_selmao(&s, pos),
                b.classify_selmao(&s, pos),
                "{:?} at {pos}",
                String::from_utf8_lossy(&s)
            );
        }
    }
}

/// INV-7: 公開 API のどの操作列の後でも、全メモスロットとトークンキャッシュの世代は
/// 現在の世代以下（未来の世代のエントリは存在しない）。これが周回時の全消去と合わせて
/// 「古いエントリが現在の世代と一致しない」ことを保証する。
#[test]
fn inv7_cache_entries_never_carry_a_future_generation() {
    let gen = TextGen::new();
    let mut rng = Rng::new(7);
    let mut p = Box::new(LojbanParser::new());
    p.gen = LojbanParser::GEN_MAX - 40; // 周回を含む操作列
    let rules = [
        StartRule::LojbanText,
        StartRule::Cmavo,
        StartRule::Lujvo,
        StartRule::Gismu,
    ];
    for step in 0..400 {
        let s = gen.text(&mut rng, 8);
        let rule = *rng.pick(&rules);
        // 作業予算切れ（投機中の中断を含む）の後も同じ不変条件が成り立つ。
        let budget = rng.range(1, 400) as u64;
        p.set_work_budget(rng.chance(50).then_some(budget));
        if rng.chance(50) {
            p.parse_bytes(&s, rule);
        } else {
            p.parse_bytes_ast(&s, rule);
        }
        for slot in p.cache.iter().chain(p.costly.slots()) {
            let slot_gen = ((slot.key & 0xffff_ffff) >> 10) as u32;
            assert!(
                slot_gen <= p.gen,
                "step {step}: slot gen {slot_gen} > {}",
                p.gen
            );
        }
        assert!(
            p.tok.iter().all(|&(g, ..)| g <= p.gen),
            "step {step}: token gen"
        );
        assert_eq!(p.recursion_depth, 0, "step {step}: depth");
    }
}

/// INV-8: 戻り値は -1 か 0..=len、`max_pos` は len 以下、解析は決定的。
#[test]
fn inv8_results_are_bounded_and_deterministic() {
    let gen = TextGen::new();
    let mut rng = Rng::new(8);
    let mut p = Box::new(LojbanParser::new());
    let mut q = Box::new(LojbanParser::new());
    for _ in 0..2000 {
        let mut s = gen.text(&mut rng, 12);
        if rng.chance(10) {
            s = (0..rng.range(0, 40))
                .map(|_| rng.below(256) as u8)
                .collect();
        }
        for ast in [false, true] {
            let r = if ast {
                p.parse_bytes_ast(&s, StartRule::LojbanText)
            } else {
                p.parse_bytes(&s, StartRule::LojbanText)
            };
            assert!(r == -1 || (0..=s.len() as i32).contains(&r), "result {r}");
            assert!(
                (0..=s.len() as i32).contains(&p.max_pos()),
                "max_pos {} > {}",
                p.max_pos(),
                s.len()
            );
            let r2 = if ast {
                q.parse_bytes_ast(&s, StartRule::LojbanText)
            } else {
                q.parse_bytes(&s, StartRule::LojbanText)
            };
            assert_eq!(
                (r, p.max_pos(), p.ast_slice()),
                (r2, q.max_pos(), q.ast_slice())
            );
        }
    }
}

/// INV-9（反証）: 「再帰上限に達するかは (入力, 上限) だけで決まる」は偽。
/// メモ化のヒットは再降下を省くため、同じ入力・上限でもメモ化の有無で結果が変わる。
#[test]
fn inv9_refuted_recursion_limit_depends_on_memo_state() {
    let mut memo = Box::new(LojbanParser::new());
    let mut bare = Box::new(LojbanParser::new());
    bare.no_memo = 1;
    memo.set_recursion_limit(15);
    bare.set_recursion_limit(15);
    assert_eq!(memo.parse("aaa", StartRule::LojbanText), -1);
    assert_eq!(memo.limit_error(), None);
    assert_eq!(bare.parse("aaa", StartRule::LojbanText), -1);
    assert_eq!(bare.limit_error(), Some(ParseLimit::RecursionLimit));
}

/// R-5（反証、#81）: 「ゲートによる枝刈りは再帰上限に達するかを変えない」は偽。
/// ゲートが閉じていると、起こりえない分岐を評価しないぶん再降下が浅くなる。
/// 反例：上限 15 の "mi klama .i buiu" は、ゲートありで受理、ゲートを開くと上限到達。
/// 成立する弱い性質（INV-11）：枝刈りなしで上限に達しなければ、結果・上限・AST は一致する。
#[test]
fn r5_refuted_pruning_can_avoid_the_recursion_limit() {
    for text in ["mi klama .i buiu", "mi klama .i BUiu"] {
        let mut gated = Box::new(LojbanParser::new());
        let mut open = Box::new(LojbanParser::new());
        open.no_pruning = true;
        gated.set_recursion_limit(15);
        open.set_recursion_limit(15);
        assert_eq!(
            gated.parse(text, StartRule::LojbanText),
            text.len() as i32,
            "{text}"
        );
        assert_eq!(gated.limit_error(), None, "{text}");
        assert_eq!(open.parse(text, StartRule::LojbanText), -1, "{text}");
        assert_eq!(
            open.limit_error(),
            Some(ParseLimit::RecursionLimit),
            "{text}"
        );
    }
}

/// INV-10: `max_pos` はメモ化の有無に依存しない（メモヒットは同世代で既に評価済みの
/// 結果を返すため、そのときの最遠位置は既に反映されている）。
#[test]
fn inv10_max_pos_does_not_depend_on_memoization() {
    let gen = TextGen::new();
    let mut rng = Rng::new(10);
    let mut memo = Box::new(LojbanParser::new());
    let mut bare = Box::new(LojbanParser::new());
    bare.no_memo = 1;
    for _ in 0..scaled(800) {
        let s = gen.text(&mut rng, 7);
        let a = memo.parse_bytes(&s, StartRule::LojbanText);
        let b = bare.parse_bytes(&s, StartRule::LojbanText);
        if bare.limit_error().is_some() {
            continue;
        }
        assert_eq!(
            (a, memo.max_pos()),
            (b, bare.max_pos()),
            "{:?}",
            String::from_utf8_lossy(&s)
        );
    }
}

/// R-2（反証。旧番号 INV-11）: 「通常解析と AST 解析は同じ上限で同じ上限エラーになる」は偽。
/// AST ノードを持たない規則では、AST モードはメモ化した成功を再利用せず、再降下が深くなる。
/// 反例：上限 12 の "je valsi" は通常解析で受理、AST 解析で上限到達。
/// 既定上限 128 では入れ子のランダム入力 60,000 件で非対称は観測されていない。
/// 成立する弱い性質「両モードとも上限に達しなければ戻り値が一致する」を検査する。
#[test]
fn inv11_refuted_ast_mode_can_hit_the_limit_alone() {
    // デバッグビルドでは深い再帰に既定のテストスレッドのスタックが足りないため、大きなスタックで実行する。
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(inv11_body)
        .unwrap()
        .join()
        .unwrap();
}

fn inv11_body() {
    let mut q = Box::new(LojbanParser::new());
    q.set_recursion_limit(12);
    assert_eq!(q.parse("je valsi", StartRule::LojbanText), 8);
    assert_eq!(q.limit_error(), None);
    assert_eq!(q.parse_bytes_ast(b"je valsi", StartRule::LojbanText), -1);
    assert_eq!(q.limit_error(), Some(ParseLimit::RecursionLimit));

    let gen = TextGen::new();
    let mut rng = Rng::new(11);
    let mut p = Box::new(LojbanParser::new());
    for _ in 0..scaled(1500) {
        let s = gen.text(&mut rng, 10);
        const WRAP: &[(&[u8], &[u8])] = &[
            (b"lu ", b" li'u"),
            (b"lo nu ", b" kei"),
            (b"to ", b" toi"),
            (b"ke ", b" ke'e"),
            (b"li vei ", b" ve'o"),
        ];
        let (open, close) = *rng.pick(WRAP);
        let depth = rng.range(0, 30);
        let s = [open.repeat(depth), s, close.repeat(depth)].concat();
        p.set_recursion_limit(rng.range(1, 140));
        let plain = (p.parse_bytes(&s, StartRule::LojbanText), p.limit_error());
        let ast = (
            p.parse_bytes_ast(&s, StartRule::LojbanText),
            p.limit_error(),
        );
        if plain.1.is_none() && ast.1.is_none() {
            assert_eq!(plain.0, ast.0, "{:?}", String::from_utf8_lossy(&s));
        }
        // AST モードの呼び出し木は通常モードを含むので、通常モードだけが上限に達することはない
        if plain.1.is_some() {
            assert!(
                ast.1.is_some(),
                "{:?}: only plain mode hit the limit",
                String::from_utf8_lossy(&s)
            );
        }
    }
}

/// INV-19: ネイティブビルドに `unsafe` は一切ない。保証の本体は `lib.rs` の
/// `forbid(unsafe_code)`（コンパイラが検査し、内側の `allow` でも解除できない）で、この試験は
/// その属性が外されていないことと、`unsafe` が Wasm エクスポート（`wasm.rs`）以外にないことを確かめる。
/// メモ表は `get(idx & CACHE_MASK)` で読み書きするので、添字の出どころによらず範囲外にならない。
#[test]
fn inv19_native_build_forbids_unsafe_code() {
    let dir = format!("{}/src", env!("CARGO_MANIFEST_DIR"));
    let lib = std::fs::read_to_string(format!("{dir}/lib.rs")).unwrap();
    assert!(lib.contains("#![cfg_attr(not(target_arch = \"wasm32\"), forbid(unsafe_code))]"));
    let mut files = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        // この試験自身の文字列は除外（本ファイルもコンパイラの forbid の対象）。
        if !name.ends_with(".rs") || name == "wasm.rs" || name == "invariant_tests.rs" {
            continue;
        }
        files += 1;
        let src = std::fs::read_to_string(&path).unwrap();
        let hits = src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .filter(|l| {
                ["unsafe {", "unsafe fn", "unsafe impl", "get_unchecked"]
                    .iter()
                    .any(|k| l.contains(k))
            })
            .count();
        assert_eq!(hits, 0, "{name}: `unsafe` outside wasm.rs");
    }
    assert!(files >= 10, "files={files}");
}

mod incremental_lexical;
