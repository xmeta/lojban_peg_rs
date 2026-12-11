use super::*;

fn full(parser: &mut LojbanParser, input: &[u8], rule: StartRule) -> bool {
    let end = parser.parse_bytes(input, rule);
    end >= 0 && end as usize == input.len()
}

fn check_ast(events: &[u32], input_len: usize) {
    assert_eq!(events.len() % 2, 0);
    let mut stack = Vec::new();
    for event in events.as_chunks::<2>().0.iter() {
        let id = event[0] >> 1;
        let pos = event[1] as usize;
        assert!(pos <= input_len);
        if event[0] & 1 == 0 {
            if let Some(&(_, parent_start)) = stack.last() {
                assert!(pos >= parent_start);
            }
            stack.push((id, pos));
        } else {
            let (open_id, start) = stack.pop().expect("unmatched exit");
            assert_eq!(id, open_id);
            assert!(pos >= start);
        }
    }
    assert!(stack.is_empty(), "unmatched enter");
}

#[test]
fn basic_text_and_ast_agree() {
    let mut p = LojbanParser::new();
    for input in [
        "",
        "mi klama",
        "mi tavla do",
        "le mlatu cu citka",
        "mi y klama",
        "coi do",
    ] {
        assert_eq!(
            p.parse(input, StartRule::LojbanText),
            input.len() as i32,
            "{input}"
        );
        assert_eq!(
            p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText),
            input.len() as i32,
            "{input}"
        );
        assert!(!p.ast_truncated());
        check_ast(p.ast_slice(), input.len());
    }
}

#[test]
fn repeated_parse_and_invalid_input_clear_ast() {
    let mut p = LojbanParser::new();
    let good = b"mi klama";
    assert_eq!(
        p.parse_bytes_ast(good, StartRule::LojbanText),
        good.len() as i32
    );
    let expected = p.ast_slice().to_vec();
    assert!(!expected.is_empty());
    assert_eq!(
        p.parse_bytes_ast(b"zoi gy hello xy", StartRule::LojbanText),
        -1
    );
    assert!(p.ast_slice().is_empty());
    assert!(!p.ast_truncated());
    assert_eq!(
        p.parse_bytes(good, StartRule::LojbanText),
        good.len() as i32
    );
    assert!(p.ast_slice().is_empty());
    assert_eq!(
        p.parse_bytes_ast(good, StartRule::LojbanText),
        good.len() as i32
    );
    assert_eq!(p.ast_slice(), expected.as_slice());
}

#[test]
fn quote_delimiter_is_not_truncated() {
    let mut p = LojbanParser::new();
    let a = format!("{}b", "ba".repeat(128));
    let b = format!("{}d", "ba".repeat(128));
    assert!(p.accepts(&format!("zoi {a} hi {a}")));
    assert!(!p.accepts(&format!("zoi {a} hi {b}")));
    assert!(p.accepts(&format!("zoi {a} hi {b} {a}")));
    assert!(!LojbanParser::zoi_delimiters_equal(
        a.as_bytes(),
        b.as_bytes()
    ));
}

#[test]
fn quote_delimiter_normalization_and_spacing() {
    let mut p = LojbanParser::new();
    for input in [
        "zoi gy hello GY",
        "zoi gy y hello gy",
        "zoi gy hello gy y",
        "zoi gy 日本語 gy",
        "zoi gy hello gy .i zoi xy world xy",
    ] {
        assert!(p.accepts(input), "{input}");
        assert_eq!(
            p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText),
            input.len() as i32
        );
        check_ast(p.ast_slice(), input.len());
    }
    assert!(!p.accepts("zoi gy hello xy"));
    assert!(LojbanParser::zoi_delimiters_equal(b"B,aH,a", b"ba'a"));
}

#[test]
fn zoi_word_does_not_reuse_result_for_another_delimiter() {
    let mut p = LojbanParser::new();
    let input = b"gy ";
    p.parse_bytes(input, StartRule::Cmavo);
    assert_eq!(p.r_zoi_word(input, 0, b"gy"), -1);
    assert_eq!(p.r_zoi_word(input, 0, b"xy"), input.len() as i32);
    assert_eq!(p.r_zoi_word(input, 0, b"gy"), -1);
}

#[test]
fn erase_scan_does_not_reject_unspaced_cluster() {
    let mut p = LojbanParser::new();
    for input in ["mi siklama", "mi si klama", "mi suklama", "mi su klama"] {
        assert!(p.accepts(input), "{input}");
    }
}

#[test]
fn ast_records_y_clause_even_after_lookahead() {
    let mut p = LojbanParser::new();
    let input = b"mi y klama";
    assert_eq!(
        p.parse_bytes_ast(input, StartRule::LojbanText),
        input.len() as i32
    );
    assert!(p
        .ast_slice()
        .as_chunks::<2>()
        .0
        .iter()
        .any(|e| e[0] == (115 << 1) && e[1] == 3));
    check_ast(p.ast_slice(), input.len());
}

#[test]
fn ast_overflow_rolls_back_with_failed_branch() {
    let mut p = LojbanParser::new();
    p.ast_len = AST_CAP - 2;
    let mark = p.ast_checkpoint();
    p.ast_push_leaf(1, 0, 1);
    assert!(p.ast_truncated());
    p.ast_restore(mark);
    assert!(!p.ast_truncated());
    p.ast_push_enter(1, 0);
    assert_eq!(p.ast_len, AST_CAP);
}

#[test]
fn ast_overflow_never_exposes_unbalanced_tree() {
    let mut p = LojbanParser::new();
    let input = format!("mi klama{}", " .i mi klama".repeat(600));
    assert_eq!(
        p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText),
        input.len() as i32
    );
    assert!(p.ast_truncated());
    assert!(p.ast_slice().is_empty());
    assert!(p.accepts("mi klama"));
    assert!(!p.ast_truncated());
}

#[test]
fn resource_limit_is_distinct_and_parser_is_reusable() {
    let mut p = LojbanParser::new();
    p.set_recursion_limit(1);
    assert_eq!(p.parse("mi klama", StartRule::LojbanText), -1);
    assert_eq!(p.limit_error(), Some(ParseLimit::RecursionLimit));
    assert!(p.ast_slice().is_empty());
    p.set_recursion_limit(DEFAULT_RECURSION_LIMIT);
    assert!(p.accepts("mi klama"));
    assert_eq!(p.limit_error(), None);
}

#[test]
fn start_rule_names_and_memo_capacity() {
    let mut p = LojbanParser::new();
    for (name, rule) in [
        ("brivla", StartRule::Brivla),
        ("BRIVLA", StartRule::Brivla),
        ("cmevla", StartRule::Cmevla),
        ("CMAVO", StartRule::Cmavo),
    ] {
        assert_eq!(StartRule::from_name(name), Some(rule));
        assert_eq!(StartRule::from_id(rule as i32), Some(rule));
    }
    assert!(StartRule::from_name("typo").is_none());
    #[cfg(feature = "compact-memo-tag")]
    assert_eq!(p.memo_bytes(), 16 * 1024);
    #[cfg(not(any(
        feature = "compact-memo",
        feature = "compact-memo-packed",
        feature = "compact-memo-tag"
    )))]
    assert_eq!(p.memo_bytes(), 32 * 1024);
    #[cfg(all(
        any(feature = "compact-memo", feature = "compact-memo-packed"),
        not(feature = "compact-memo-tag")
    ))]
    assert_eq!(
        p.memo_bytes(),
        if cfg!(all(
            feature = "compact-memo-half",
            not(feature = "compact-memo")
        )) {
            12 * 1024
        } else {
            24 * 1024
        }
    );
    assert!(full(&mut p, b"klama", StartRule::Gismu));
    assert!(full(&mut p, b"klama", StartRule::Brivla));
    assert!(full(&mut p, b"mi", StartRule::Cmavo));
}

#[test]
fn flat_paragraphs_do_not_consume_recursion_budget() {
    let mut p = Box::new(LojbanParser::new());
    let input = format!("mi klama{}", " ni'o mi klama".repeat(399));
    assert!(p.accepts(&input));
    assert_eq!(p.limit_error(), None);
    let short = "mi klama ni'o do cadzu ni'o mi tavla";
    assert_eq!(
        p.parse_bytes_ast(short.as_bytes(), StartRule::LojbanText),
        short.len() as i32
    );
    assert!(!p.ast_truncated());
    check_ast(p.ast_slice(), short.len());
    let enters = p
        .ast_slice()
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|e| e[0] == 154 << 1)
        .count();
    let exits = p
        .ast_slice()
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|e| e[0] == (154 << 1 | 1))
        .count();
    assert_eq!((enters, exits), (3, 3));
}

// The event stream must contain one adjacent enter/exit pair per atomic
// lexical node, even when the recognizer uses a previously memoized result.
fn assert_atomic_nodes(events: &[u32]) {
    const ATOMIC: [u32; 8] = [16, 126, 132, 137, 147, 184, 185, 186];
    for (i, event) in events.as_chunks::<2>().0.iter().enumerate() {
        if event[0] & 1 == 0 && ATOMIC.contains(&(event[0] >> 1)) {
            assert_eq!(
                events.get(i * 2 + 2),
                Some(&(event[0] | 1)),
                "atomic node {} has a child",
                event[0] >> 1
            );
        }
    }
}

fn has_leaf(events: &[u32], id: u32, start: usize, end: usize) -> bool {
    events.as_chunks::<2>().0.iter().enumerate().any(|(i, _)| {
        events.get(i * 2..i * 2 + 4)
            == Some(&[id << 1, start as u32, (id << 1) | 1, end as u32][..])
    })
}

#[test]
fn atomic_lexical_start_rules_cover_the_entire_word() {
    let mut p = Box::new(LojbanParser::new());
    for (word, rule, id) in [
        ("blanygerku", StartRule::Lujvo, 147),
        ("rinsybakni", StartRule::Lujvo, 147),
        ("nuntavla", StartRule::Lujvo, 147),
        ("xagzmadu", StartRule::Lujvo, 147),
        ("klama", StartRule::Gismu, 137),
        ("cidjrspageti", StartRule::Fuhivla, 132),
        ("djan", StartRule::Cmevla, 16),
    ] {
        assert_eq!(p.parse(word, rule), word.len() as i32, "{word}");
        assert_eq!(
            p.parse_bytes_ast(word.as_bytes(), rule),
            word.len() as i32,
            "{word}"
        );
        assert_eq!(
            p.ast_slice(),
            &[id << 1, 0, (id << 1) | 1, word.len() as u32]
        );
        assert!(!p.ast_truncated());
    }
}

#[test]
fn lujvo_leaves_inside_sentences_keep_all_rafsi() {
    let mut p = Box::new(LojbanParser::new());
    for word in ["blanygerku", "rinsybakni", "nuntavla", "xagzmadu"] {
        let input = format!("mi {word}");
        assert!(p.accepts(&input));
        assert_eq!(
            p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText),
            input.len() as i32
        );
        check_ast(p.ast_slice(), input.len());
        assert_atomic_nodes(p.ast_slice());
        assert!(has_leaf(p.ast_slice(), 147, 3, input.len()), "{input}");
    }
}

#[test]
fn zo_quotes_hesitation_instead_of_skipping_it() {
    let mut p = Box::new(LojbanParser::new());
    for (input, start, end) in [
        ("zo y cu cmavo", 3, 5),
        ("zo yy cu cmavo", 3, 6),
        ("zo .Y. cu cmavo", 4, 7),
        ("zo y", 3, 4),
        ("zo klama cu valsi", 3, 9),
    ] {
        assert!(p.accepts(input), "{input}");
        assert_eq!(
            p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText),
            input.len() as i32
        );
        assert_atomic_nodes(p.ast_slice());
        assert!(
            has_leaf(p.ast_slice(), 126, start, end),
            "{input}: {:?}",
            p.ast_slice()
        );
    }
    assert!(!p.accepts("zo"));
    // Erasure uses a second ZO production; the entire quotation is one unit.
    assert!(p.accepts("zo y si mi klama"));
    assert!(p.accepts("zo yy su mi klama"));
}

#[test]
fn atomic_zoi_preserves_delimiter_and_utf8_body_spans() {
    let mut p = Box::new(LojbanParser::new());
    let input = "zoi blanygerku 日本語 blanygerku";
    let body = input.find("日本語").unwrap();
    let close = input.rfind("blanygerku").unwrap();
    assert!(p.accepts(input));
    assert_eq!(
        p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText),
        input.len() as i32
    );
    check_ast(p.ast_slice(), input.len());
    assert_atomic_nodes(p.ast_slice());
    assert!(has_leaf(p.ast_slice(), 185, 4, body));
    assert!(has_leaf(p.ast_slice(), 186, body, close));
    assert!(has_leaf(p.ast_slice(), 184, close, input.len()));
    assert!(!p.accepts("zoi blanygerku 日本語 rinsybakni"));
}

#[test]
fn atomic_leaf_is_emitted_on_cache_hit_and_overflow_is_transactional() {
    let mut p = Box::new(LojbanParser::new());
    let input = b"blanygerku";
    assert_eq!(p.parse_bytes(input, StartRule::Lujvo), input.len() as i32);
    p.ast_mode = true;
    assert_eq!(p.r_lujvo(input, 0), input.len() as i32);
    assert_eq!(
        p.ast_slice(),
        &[147 << 1, 0, 147 << 1 | 1, input.len() as u32]
    );
    p.ast_len = AST_CAP - 2;
    let mark = p.ast_checkpoint();
    assert_eq!(p.r_lujvo(input, 0), input.len() as i32);
    assert!(p.ast_truncated());
    assert_eq!(p.ast_len, AST_CAP - 2);
    p.ast_restore(mark);
    assert!(!p.ast_truncated());
    assert!(p.ast_mode);
}

#[test]
fn token_cache_is_invalidated_on_generation_wrap() {
    let mut p = Box::new(LojbanParser::new());
    p.gen = 0;
    p.begin_generation();
    let (old, _) = p.classify_selmao(b"mi", 0);
    assert_ne!(old, 0);
    p.gen = LojbanParser::GEN_MAX;
    p.begin_generation();
    assert_eq!(p.gen, 1);
    assert!(p.tok.iter().all(|&(g, ..)| g != p.gen));
    let (new, end) = p.classify_selmao(b"klama", 0);
    assert_eq!((new, end), (0, -1));
}

#[test]
fn y_fast_path_matches_suffix_dp() {
    use crate::tables::eval_vy_run;
    let mut p = Box::new(LojbanParser::new());
    let mut oracle = crate::vy_cache::VyRunCache::new();
    // Exhaustively check all vowel/y suffixes up to length six.
    let alphabet = b"aeiouyY";
    for len in 1..=6u32 {
        for mut code in 0..alphabet.len().pow(len) {
            let mut input = [0u8; 6];
            for byte in &mut input[..len as usize] {
                *byte = alphabet[code % alphabet.len()];
                code /= alphabet.len();
            }
            let input = &input[..len as usize];
            if (input[0] | 32) == b'y' {
                assert_eq!(
                    p.r_y(input, 0) >= 0,
                    eval_vy_run(input, 0, &mut oracle).1,
                    "{input:?}"
                );
            }
        }
    }
    let input = vec![b'y'; 256 * 1024];
    assert_eq!(p.parse_bytes(&input, StartRule::Cmavo), input.len() as i32);
    assert_eq!(p.limit_error(), None);
}

fn assert_root_span(events: &[u32], len: usize) {
    assert!(events.len() >= 4);
    assert_eq!(&events[..2], &[180 << 1, 0]);
    assert_eq!(&events[events.len() - 2..], &[180 << 1 | 1, len as u32]);
    check_ast(events, len);
}

#[test]
fn recursion_limits_preserve_parser_reusability_and_ast_integrity() {
    // Debug builds retain larger recursive frames than release builds. Give this
    // deliberately deep recursion test its own stack without changing parser limits.
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(recursion_limits_preserve_parser_reusability_and_ast_integrity_inner)
        .expect("spawn recursion test")
        .join()
        .expect("recursion test failed");
}

fn recursion_limits_preserve_parser_reusability_and_ast_integrity_inner() {
    let mut p = Box::new(LojbanParser::new());
    let shallow = b"lu mi klama li'u";
    let deep = format!("{}mi klama{}", "lu ".repeat(64), " li'u".repeat(64));
    p.set_recursion_limit(DEFAULT_RECURSION_LIMIT);
    assert_eq!(
        p.parse_bytes(shallow, StartRule::LojbanText),
        shallow.len() as i32
    );
    assert_eq!(p.limit_error(), None);
    assert_eq!(
        p.parse_bytes_ast(shallow, StartRule::LojbanText),
        shallow.len() as i32
    );
    assert_eq!(p.limit_error(), None);
    let expected = p.ast_slice().to_vec();
    assert_root_span(&expected, shallow.len());
    p.set_recursion_limit(8);
    assert_eq!(p.parse_bytes(deep.as_bytes(), StartRule::LojbanText), -1);
    assert_eq!(p.limit_error(), Some(ParseLimit::RecursionLimit));
    assert_eq!(
        p.parse_bytes_ast(deep.as_bytes(), StartRule::LojbanText),
        -1
    );
    assert_eq!(p.limit_error(), Some(ParseLimit::RecursionLimit));
    assert!(p.ast_slice().is_empty());
    assert!(!p.ast_truncated());

    let mut asymmetry = 0;
    let mut successes = [0; 2];
    let mut exhausted = [0; 2];
    for limit in [8, 16, 32, 64, 128] {
        p.set_recursion_limit(limit);
        for depth in [1, 2, 4, 8, 16, 32, 64] {
            let input = format!("{}mi klama{}", "lu ".repeat(depth), " li'u".repeat(depth));
            let plain = p.parse_bytes(input.as_bytes(), StartRule::LojbanText);
            let plain_limit = p.limit_error();
            let ast = p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText);
            let ast_limit = p.limit_error();
            for (mode, (result, error)) in [(plain, plain_limit), (ast, ast_limit)]
                .into_iter()
                .enumerate()
            {
                if error == Some(ParseLimit::RecursionLimit) {
                    exhausted[mode] += 1;
                } else if error.is_none() && result == input.len() as i32 {
                    successes[mode] += 1;
                }
            }
            if plain_limit != ast_limit {
                asymmetry += 1;
                eprintln!("limit={limit}, depth={depth}: plain={plain_limit:?}, AST={ast_limit:?}");
            }
            if plain_limit.is_none() && ast_limit.is_none() {
                assert_eq!(plain, ast, "limit={limit} depth={depth}");
            }
            if plain_limit.is_some() {
                assert_eq!(plain, -1);
            }
            if ast_limit.is_some() {
                assert_eq!(ast, -1);
            }
            if ast < 0 || p.ast_truncated() {
                assert!(p.ast_slice().is_empty());
            } else {
                assert_eq!(ast, input.len() as i32);
                assert_root_span(p.ast_slice(), input.len());
            }
            assert_eq!(p.recursion_depth, 0);
        }
        p.set_recursion_limit(DEFAULT_RECURSION_LIMIT);
        assert_eq!(
            p.parse_bytes_ast(shallow, StartRule::LojbanText),
            shallow.len() as i32
        );
        assert_eq!(p.limit_error(), None);
        assert!(!p.ast_truncated());
        assert_eq!(p.ast_slice(), expected.as_slice());
        assert!(p.accepts("mi klama"));
        assert_eq!(p.limit_error(), None);
    }
    assert!(successes.iter().all(|&n| n >= 1), "{successes:?}");
    assert!(exhausted.iter().all(|&n| n >= 1), "{exhausted:?}");
    eprintln!("Recursion limit audit: 35 cases, {asymmetry} asymmetric limits; successes={successes:?}, exhausted={exhausted:?}");
}

#[test]
fn vowel_run_checkpoints_match_uncached_dp() {
    use crate::tables::eval_vy_run;
    use crate::vy_cache::VyRunCache;
    let mut cache = VyRunCache::new();
    let mut oracle = VyRunCache::new();
    let alphabet = b"aeiouyAEIOUY";
    let mut seed = 42u32;
    for len in [32, 255, 256, 257, 511, 1025] {
        for _ in 0..4 {
            let mut input = vec![b' '; 3];
            for _ in 0..len {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                input.push(alphabet[seed as usize % alphabet.len()]);
            }
            input.extend_from_slice(b" klama");
            cache.clear();
            for pos in (3..3 + len).chain((3..3 + len).rev()) {
                assert_eq!(
                    cache.eval(&input, pos),
                    eval_vy_run(&input, pos, &mut oracle),
                    "len={len}, pos={pos}"
                );
            }
        }
    }
    // Last checkpoint, block boundaries, and the native wider-block path.
    for len in [256 * 1024, 256 * 1024 + 17] {
        let input: Vec<u8> = (0..len).map(|i| alphabet[i % alphabet.len()]).collect();
        cache.clear();
        for pos in [0, 255, 256, 257, 1023, len / 2, len - 257, len - 1] {
            assert_eq!(
                cache.eval(&input, pos),
                eval_vy_run(&input, pos, &mut oracle)
            );
        }
    }
    cache.clear();
    let input = vec![b'y'; 1025];
    for pos in 0..input.len() {
        assert_eq!(
            cache.eval(&input, pos),
            eval_vy_run(&input, pos, &mut oracle)
        );
    }
}

#[test]
fn public_vowel_run_work_is_bounded() {
    let mut p = Box::new(LojbanParser::new());
    for n in [1024, 4096, 16384, 65536, 262144] {
        for pattern in [b"y".as_slice(), b"aiy".as_slice(), b"yya".as_slice()] {
            let input: Vec<u8> = (0..n).map(|i| pattern[i % pattern.len()]).collect();
            for rule in [StartRule::Cmavo, StartRule::LojbanText] {
                let plain = p.parse_bytes(&input, rule);
                let plain_error = p.limit_error();
                let plain_work = p.vy_cache.work;
                let plain_builds = p.vy_cache.builds;
                let ast = p.parse_bytes_ast(&input, rule);
                let ast_error = p.limit_error();
                let ast_work = p.vy_cache.work;
                let ast_builds = p.vy_cache.builds;
                assert_eq!(
                    (plain, plain_error),
                    (ast, ast_error),
                    "n={n}, {pattern:?}, {rule:?}"
                );
                if pattern == b"y" && rule == StartRule::Cmavo {
                    assert_eq!(plain, n as i32);
                    assert_eq!(plain_error, None);
                }
                // Count only vowel/y work, not whole-parser operations. A single
                // contiguous run fits the fixed checkpoint layout at these sizes.
                let budget = 1024 * n as u64 + 4096;
                for (work, builds) in [(plain_work, plain_builds), (ast_work, ast_builds)] {
                    assert!(
                        work > 0 && work <= budget,
                        "n={n}, {pattern:?}, {rule:?}, work={work}"
                    );
                    assert!(builds <= 1, "n={n}, {pattern:?}, {rule:?}, builds={builds}");
                    if pattern != b"y" {
                        assert_eq!(builds, 1, "mixed input must exercise long-run cache");
                    }
                }
                eprintln!("vowel work n={n} pattern={pattern:?} rule={rule:?}: plain={plain_work} ast={ast_work}");
            }
        }
    }
}

#[test]
fn uncached_vowel_dp_work_counts_actual_iterations() {
    use crate::tables::eval_vy_run;
    use crate::vy_cache::VyRunCache;
    let mut audit = VyRunCache::new();
    // Exactly one forward scan and one backward DP transition per byte.
    let input = vec![b'y'; 4096];
    for pos in [0, 1, 255, 4095, 4096] {
        audit.clear();
        let _ = eval_vy_run(&input, pos, &mut audit);
        assert_eq!(audit.work, 2 * (input.len() - pos) as u64);
    }
    audit.clear();
    // Negative control: bypassing the cache and rescanning every suffix
    // must exceed the same budget that the public API regression uses.
    for pos in 0..input.len() {
        assert!(eval_vy_run(&input, pos, &mut audit).1);
    }
    let n = input.len() as u64;
    assert_eq!(audit.work, n * (n + 1));
    assert!(audit.work > 1024 * n + 4096);
}

#[test]
fn vowel_cache_full_traversal_and_block_switch_work_is_bounded() {
    use crate::tables::eval_vy_run;
    use crate::vy_cache::VyRunCache;
    let mut cache = VyRunCache::new();
    let mut oracle = VyRunCache::new();
    for n in [1024, 4096, 16384, 65536, 262144] {
        for pattern in [b"y".as_slice(), b"aiy".as_slice(), b"yya".as_slice()] {
            let input: Vec<u8> = (0..n).map(|i| pattern[i % pattern.len()]).collect();
            cache.clear();
            // Force all suffix queries, rather than relying on a public parse
            // to happen to visit them. Retain results for the reverse pass.
            let forward: Vec<_> = (0..n).map(|pos| cache.eval(&input, pos)).collect();
            for pos in (0..n).rev() {
                assert_eq!(cache.eval(&input, pos), forward[pos]);
            }
            assert_eq!(cache.builds, 1);
            // 2n queries + (2n-1) initial run scan/DP + <=2n
            // block refills + 32-byte probe. No quadratic rescans.
            assert!(
                cache.work <= 6 * n as u64 + 32,
                "n={n} pattern={pattern:?} work={}",
                cache.work
            );
            for pos in [0, 255, 256, n / 2, n - 1] {
                assert_eq!(forward[pos], eval_vy_run(&input, pos, &mut oracle));
            }

            // Force alternating queries to two distant full blocks in a
            // single run. Each miss requires exactly 256 DP transitions
            // plus one query; the run must never be rebuilt.
            cache.clear();
            assert_eq!(cache.eval(&input, 0), forward[0]);
            let before = cache.work;
            let queries = 2048u64;
            for i in 0..queries {
                let pos = if i % 2 == 0 { n - 1 } else { 0 };
                assert_eq!(cache.eval(&input, pos), forward[pos]);
            }
            assert_eq!(cache.builds, 1);
            assert_eq!(
                cache.work - before,
                queries * 257,
                "n={n} pattern={pattern:?}"
            );
        }
    }
}

#[test]
fn vowel_cache_promotes_once_across_many_runs() {
    use crate::tables::{eval_vy_run, CHAR_FLAGS, F_VY};
    use crate::vy_cache::VyRunCache;
    let mut cache = VyRunCache::new();
    let mut oracle = VyRunCache::new();
    // Mixed case, punctuation, h, apostrophe, NUL, non-UTF8, whitespace,
    // and separators on both sides of global checkpoint boundaries.
    let separators = [b' ', b',', b'h', b'\'', b'\0', 0xff, b'\n', b'k'];
    let alphabet = b"aeiouyAEIOUY";
    for (runs, run_len) in [(2, 32767), (8, 4095), (128, 1023), (4, 262143)] {
        let mut input = vec![b' '; 3];
        let mut starts = Vec::new();
        for i in 0..runs {
            starts.push(input.len());
            for j in 0..run_len {
                input.push(alphabet[(i + j) % alphabet.len()]);
            }
            input.push(separators[i % separators.len()]);
        }
        let n = input.len();
        let stride = 256.max(n.div_ceil(1024));
        cache.clear();
        // A single long run is local even when the input is very large.
        assert_eq!(
            cache.eval(&input, starts[0]),
            eval_vy_run(&input, starts[0], &mut oracle)
        );
        assert_eq!(cache.builds, 1);
        let first = cache.work;
        assert!(first <= 2 * run_len as u64 + 289);
        // A short tail in another run does not force promotion.
        let tail = starts[1] + run_len - 1;
        assert_eq!(
            cache.eval(&input, tail),
            eval_vy_run(&input, tail, &mut oracle)
        );
        assert_eq!(cache.builds, 1);
        // Force distinct-run misses until the rent threshold is reached.
        // Check every warmup result; once promoted, the build count is frozen.
        for i in 0..(runs + 3) {
            let pos = starts[(i + 1) % runs];
            assert_eq!(
                cache.eval(&input, pos),
                eval_vy_run(&input, pos, &mut oracle)
            );
            if cache.promoted() {
                break;
            }
        }
        assert!(cache.promoted(), "n={n}");
        let builds = cache.builds;
        let after_promotion = cache.work;
        assert!(after_promotion <= 4 * n as u64 + (runs + 4) as u64 * (stride as u64 + 40));
        let queries = 4096u64;
        for i in 0..queries as usize {
            let run = if i % 2 == 0 {
                i / 2 % runs
            } else {
                runs - 1 - (i / 2 % runs)
            };
            let pos = starts[run] + (i * 127 % run_len);
            let result = cache.eval(&input, pos);
            // Keep the slow oracle sampled on large runs.
            if i % 64 <= 1 {
                assert_eq!(
                    result,
                    eval_vy_run(&input, pos, &mut oracle),
                    "n={n}, pos={pos}"
                );
            }
        }
        assert_eq!(cache.builds, builds);
        assert!(cache.work - after_promotion <= queries * (stride as u64 + 33));

        // Test all positions around every separator, including raw bytes,
        // and both sides of aligned block edges.
        for &start in &starts {
            for pos in start.saturating_sub(2)..(start + 4).min(n) {
                assert_eq!(
                    cache.eval(&input, pos),
                    eval_vy_run(&input, pos, &mut oracle)
                );
            }
            let end = start + run_len;
            for pos in end - 4..(end + 3).min(n) {
                assert_eq!(
                    cache.eval(&input, pos),
                    eval_vy_run(&input, pos, &mut oracle)
                );
            }
        }
        for pos in (stride..n).step_by(stride) {
            for q in [pos - 1, pos] {
                // Sample each boundary on Wasm-sized data; limit oracle
                // work for huge runs without skipping separator checks.
                if n <= 256 * 1024 || pos % (stride * 16) == 0 {
                    assert_eq!(cache.eval(&input, q), eval_vy_run(&input, q, &mut oracle));
                }
            }
        }
        assert_eq!(cache.builds, builds);
        // New input must never reuse the old input-wide index.
        cache.clear();
        let new = b"YyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYy";
        for pos in 0..new.len() {
            assert_eq!(cache.eval(new, pos), eval_vy_run(new, pos, &mut oracle));
        }
        assert_eq!(cache.builds, 1);
    }

    // Exhaustive position comparisons in a compact, deliberately mixed
    // input (short runs, long runs, separators and all boundary states).
    let mut input = Vec::new();
    let mut seed = 0x1a2b3c4du32;
    for i in 0..12 {
        for _ in 0..(31 + i * 7) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            input.push(alphabet[seed as usize % alphabet.len()]);
        }
        input.push(separators[i % separators.len()]);
    }
    cache.clear();
    // Enough distinct long runs eventually trigger promotion.
    for pos in (0..input.len()).chain((0..input.len()).rev()) {
        let expected = eval_vy_run(&input, pos, &mut oracle);
        assert_eq!(cache.eval(&input, pos), expected, "mixed pos={pos}");
        if CHAR_FLAGS[input[pos] as usize] & F_VY == 0 {
            assert_eq!(expected, (false, false, false, false, 0, false));
        }
    }
    assert!(cache.promoted());
}

#[test]
fn vowel_cache_sparse_long_run_does_not_scan_entire_input() {
    use crate::tables::eval_vy_run;
    use crate::vy_cache::VyRunCache;
    let mut cache = VyRunCache::new();
    let mut oracle = VyRunCache::new();
    let mut input = vec![b'k'; 1024 * 1024];
    input[12345..12409].fill(b'y');
    assert_eq!(
        cache.eval(&input, 12345),
        eval_vy_run(&input, 12345, &mut oracle)
    );
    assert_eq!(cache.builds, 1);
    assert!(cache.work <= 3 * 64 + 32);
    assert_eq!(
        cache.eval(&input, 900000),
        eval_vy_run(&input, 900000, &mut oracle)
    );
    assert_eq!(cache.builds, 1);
}

#[test]
fn sparse_runs_rent_until_promotion_and_short_misses_stay_cheap() {
    use crate::tables::eval_vy_run;
    use crate::vy_cache::VyRunCache;
    let mut cache = VyRunCache::new();
    let mut oracle = VyRunCache::new();
    for n in [256 * 1024, 1024 * 1024] {
        let mut input = vec![b'k'; n];
        let a = 0;
        let b = 64;
        input[a..a + 32].fill(b'y');
        input[b..b + 32].fill(b'a');
        for p in (2048..n - 3).step_by(2048) {
            input[p..p + 3].copy_from_slice(b"aiy");
        }
        // Two small runs do not justify walking the whole sparse input.
        for pos in [a, b] {
            assert_eq!(
                cache.eval(&input, pos),
                eval_vy_run(&input, pos, &mut oracle)
            );
        }
        assert_eq!(cache.builds, 2);
        assert!(!cache.promoted());
        assert!(cache.work <= 2 * (3 * 32 + 32));
        // Many alternating revisits should eventually justify promotion,
        // even though the two long runs occupy very little of the input.
        for i in 0..(n / 64 + 2) {
            let p = if i % 2 == 0 { a } else { b };
            assert_eq!(cache.eval(&input, p), eval_vy_run(&input, p, &mut oracle));
            if cache.promoted() {
                break;
            }
        }
        assert!(cache.promoted());
        let builds = cache.builds;
        let before = cache.work;
        let mut q = 0;
        for p in (2048..n - 3).step_by(2048) {
            assert_eq!(cache.eval(&input, p), eval_vy_run(&input, p, &mut oracle));
            q += 1;
        }
        // 1 query + 3 probe iterations + 2*3 old DP iterations.
        assert!(cache.work - before <= 10 * q);
        assert_eq!(cache.builds, builds);
        cache.clear();
        assert!(!cache.promoted());
    }
}

#[test]
fn public_multirun_promotion_witnesses() {
    let mut parser = Box::new(LojbanParser::new());
    let mut witnesses = 0;
    for input in include_str!("../scripts/vy_public_cases.txt").lines() {
        let bytes = input.as_bytes();
        let plain = parser.parse_bytes(bytes, StartRule::LojbanText);
        let plain_limit = parser.limit_error();
        let plain_promoted = parser.vy_cache.promoted();
        assert!(parser.vy_cache.work <= 1024 * bytes.len() as u64 + 4096);
        let ast = parser.parse_bytes_ast(bytes, StartRule::LojbanText);
        assert_eq!((ast, parser.limit_error()), (plain, plain_limit));
        assert!(parser.vy_cache.work <= 1024 * bytes.len() as u64 + 4096);
        if plain_promoted && parser.vy_cache.promoted() && plain == bytes.len() as i32 {
            assert_eq!(plain_limit, None);
            assert!(!parser.ast_truncated());
            assert_root_span(parser.ast_slice(), bytes.len());
            witnesses += 1;
        }
        eprintln!(
            "public multi-run n={} result={plain} plain_promoted={plain_promoted} ast_promoted={}",
            bytes.len(),
            parser.vy_cache.promoted()
        );
    }
    assert!(witnesses > 0, "no fully consumed public promotion witness");
}

/// 生成済みコード中の AST ID リテラルを走査し、規則名表と一致することを検査する。
/// 生成器の再実行や手修正で ID 割り当てがずれた場合の回帰検出用。
#[test]
fn ast_rule_names_match_generated_code() {
    fn digits(s: &str) -> Option<u32> {
        let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        s[..end].parse().ok()
    }
    let mut seen = [false; AST_RULE_COUNT];
    for source in [include_str!("grammar.rs"), include_str!("phonology.rs")] {
        let mut current_fn = "";
        for line in source.lines() {
            if let Some(i) = line.find("fn r_") {
                let rest = &line[i + 5..];
                let end = rest.find(['(', '<']).unwrap();
                current_fn = &rest[..end];
            }
            for push in [
                "ast_push_enter(",
                "ast_push_exit(",
                "ast_push_leaf(",
                "ast_begin(",
                "ast_finish(",
            ] {
                let Some(i) = line.find(push) else { continue };
                let Some(id) = digits(&line[i + push.len()..]) else {
                    continue;
                };
                let mut name = current_fn;
                for suffix in ["_recognize", "_impl", "_fslow", "_slow"] {
                    name = name.strip_suffix(suffix).unwrap_or(name);
                }
                assert_eq!(ast_rule_name(id), Some(name), "r_{current_fn} pushes {id}");
                seen[id as usize] = true;
            }
            for call in [
                "eval_selmao_clause(s, pos, SELMAO_",
                "eval_selmao(s, pos, SELMAO_",
            ] {
                let Some(i) = line.find(call) else { continue };
                let (selmao, rest) = line[i + call.len()..].split_once(", ").unwrap();
                let id = digits(rest).unwrap();
                assert_eq!(ast_rule_name(id), Some(selmao), "SELMAO_{selmao}");
                seen[id as usize] = true;
            }
        }
    }
    let missing: Vec<_> = (0..AST_RULE_COUNT as u32)
        .filter(|&id| !seen[id as usize])
        .map(|id| AST_RULE_NAMES[id as usize])
        .collect();
    assert!(missing.is_empty(), "unreferenced AST names: {missing:?}");
    // 生成器は ASCII 順で ID を割り当てるため、表は厳密昇順でなければならない。
    assert!(AST_RULE_NAMES.windows(2).all(|w| w[0] < w[1]));
    for (id, name) in AST_RULE_NAMES.iter().enumerate() {
        assert_eq!(ast_rule_id(name), Some(id as u32));
    }
    assert_eq!(ast_rule_name(AST_RULE_COUNT as u32), None);
    assert_eq!(ast_rule_id("no_such_rule"), None);
}

#[test]
fn ast_events_decode_names_for_simple_sentence() {
    let mut p = Box::new(LojbanParser::new());
    let input = "mi klama le zarci";
    assert_eq!(
        p.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText),
        input.len() as i32
    );
    let events: Vec<_> = p.ast_events().collect();
    assert_eq!(events.len() * 2, p.ast_slice().len());
    let first = events.first().unwrap();
    let last = events.last().unwrap();
    assert_eq!(
        (first.rule_name(), first.is_exit, first.pos),
        (Some("text"), false, 0)
    );
    assert_eq!(
        (last.rule_name(), last.is_exit, last.pos),
        (Some("text"), true, input.len() as u32)
    );
    let leaf = |name: &str, start: u32| {
        events.windows(2).any(|w| {
            w[0].rule_name() == Some(name)
                && !w[0].is_exit
                && w[0].pos == start
                && w[1].rule_name() == Some(name)
                && w[1].is_exit
        })
    };
    assert!(leaf("KOhA", 0), "mi");
    assert!(leaf("gismu", 3), "klama");
    assert!(leaf("LE", 9), "le");
    assert!(leaf("gismu", 12), "zarci");
    assert!(events.iter().all(|e| e.rule_name().is_some()));
}

#[test]
fn selmao_ordered_choice_does_not_backtrack_after_boundary_failure() {
    use crate::tables::selmao::*;
    let mut p = Box::new(LojbanParser::new());
    for (bad, long, short, sid) in [
        ("deiy", "dei", "de", SELMAO_KOhA),
        ("faiy", "fai", "fa", SELMAO_FA),
        ("laiy", "lai", "la", SELMAO_LA),
        ("leiy", "lei", "le", SELMAO_LE),
        ("paiy", "pai", "pa", SELMAO_PA),
    ] {
        for input in [bad.to_string(), bad.to_ascii_uppercase(), format!("{bad} ")] {
            p.begin_generation();
            p.vy_cache.clear();
            p.limit_error = None;
            assert_eq!(p.classify_selmao(input.as_bytes(), 0), (0, -1), "{input}");
            assert_eq!(p.limit_error(), None);
        }
        for good in [long, short] {
            p.begin_generation();
            p.vy_cache.clear();
            assert_eq!(
                p.classify_selmao(good.as_bytes(), 0),
                (sid, good.len() as i32),
                "{good}"
            );
        }
    }
}

#[test]
fn gate_probe_keeps_limited_candidates_and_invalidates_memo_once() {
    let mut parser = Box::new(LojbanParser::new());
    let generation = parser.gen;
    assert!(!parser.keep_gate_probe(-1));
    assert!(parser.keep_gate_probe(0));
    assert_eq!(parser.gen, generation);

    for end in [-1, 0] {
        let generation = parser.gen;
        parser.limit_error = Some(ParseLimit::RecursionLimit);
        assert!(parser.keep_gate_probe(end));
        assert_eq!(parser.limit_error(), None);
        assert_eq!(parser.gen, generation + 1);
        assert!(!parser.keep_gate_probe(-1));
        assert_eq!(parser.gen, generation + 1);
    }
}

#[test]
fn isolated_vowel_shortcut_agrees_with_gate_classifier() {
    use crate::tables::selmao::*;
    let mut parser = Box::new(LojbanParser::new());
    for (gate, id) in [
        (b"sA", SELMAO_SA),
        (b"Si", SELMAO_SI),
        (b"SU", SELMAO_SU),
        (b"bu", SELMAO_BU),
    ] {
        for vowel in b"aeiouAEIOU" {
            for boundary in [b"".as_slice(), b" ", b".", b"?", b"!", b"\t", b"\r", b"\n"] {
                let input = [gate.as_slice(), &[*vowel], boundary].concat();
                assert!(LojbanParser::isolated_vowel(&input[2..]));
                parser.begin_generation();
                parser.vy_cache.clear();
                assert_ne!(parser.classify_selmao(&input, 0).0, id, "{input:?}");
                assert_eq!(parser.limit_error(), None);
            }
        }
        for suffix in [b"Iy".as_slice(), b"iu", b"i,", b",i", b""] {
            assert!(!LojbanParser::isolated_vowel(suffix), "{suffix:?}");
        }
        let witness = [gate.as_slice(), b"Iy"].concat();
        parser.begin_generation();
        parser.vy_cache.clear();
        assert_eq!(parser.classify_selmao(&witness, 0), (id, 2));
    }
}

#[test]
fn erasure_scan_is_conservative_against_all_position_classifier() {
    use crate::tables::selmao::*;
    let mut scanner = Box::new(LojbanParser::new());
    let mut reference = Box::new(LojbanParser::new());
    let mut cases = Vec::new();
    let alphabet = b"aeiouyAEIOUYhH',. bklsz\0\xff";
    for gate in [
        "sa", "si", "su", "bu", "zei", "ba'e", "za'e", "zo'u", "BAhE", "ZAhE", "ZOhU", "ba,'e",
        "za,H e", "zo,hu",
    ] {
        for prefix in ["", "mi ", "zo ", "klama"] {
            let stem = format!("{prefix}{gate}").into_bytes();
            cases.push(stem.clone());
            for &a in alphabet {
                let mut value = stem.clone();
                value.push(a);
                cases.push(value.clone());
                for &b in alphabet {
                    let mut pair = value.clone();
                    pair.push(b);
                    cases.push(pair);
                }
            }
        }
    }
    for input in [
        b"mi si do sa mi su ba'e zo y bu zei zo'u".as_slice(),
        b"SA SI SU BU ZEI BAHE ZAHE ZOHU",
        b"zoi gy sa si su bu zei ba'e zo'u gy",
        b"mi klama",
    ] {
        cases.push(input.to_vec());
    }
    let ids = [
        SELMAO_SA,
        SELMAO_SI,
        SELMAO_SU,
        SELMAO_BAhE,
        SELMAO_BU,
        SELMAO_ZEI,
        SELMAO_ZOhU,
    ];
    let mut failures = Vec::new();
    for value in &cases {
        reference.begin_generation();
        reference.vy_cache.clear();
        reference.limit_error = None;
        reference.recursion_depth = 0;
        let mut last = [-1; 7];
        for pos in 0..value.len() {
            let (sid, _) = reference.classify_selmao(value, pos as i32);
            assert_eq!(reference.limit_error(), None, "reference limit: {value:?}");
            if let Some(i) = ids.iter().position(|&id| id == sid) {
                last[i] = pos as i32;
            }
        }
        scanner.begin_generation();
        scanner.vy_cache.clear();
        scanner.limit_error = None;
        scanner.recursion_depth = 0;
        scanner.last_sa = -1;
        scanner.last_si = -1;
        scanner.last_su = -1;
        scanner.last_bahe = -1;
        scanner.last_bu = -1;
        scanner.last_zei = -1;
        scanner.last_zohu = -1;
        scanner.scan_erasures(value);
        let got = [
            scanner.last_sa,
            scanner.last_si,
            scanner.last_su,
            scanner.last_bahe,
            scanner.last_bu,
            scanner.last_zei,
            scanner.last_zohu,
        ];
        if got.iter().zip(last).any(|(&a, b)| a < b) && failures.len() < 20 {
            failures.push((value.clone(), got, last));
        }
        assert_eq!(scanner.last_pre, got[0].max(got[1]).max(got[3]));
        assert_eq!(scanner.last_guard, scanner.last_pre.max(got[4]).max(got[5]));
    }
    eprintln!("Erasure scan audit: {} inputs", cases.len());
    assert!(
        failures.is_empty(),
        "scanner false negatives (first 20): {failures:?}"
    );
}

#[test]
fn memo_layout_preserves_full_keys_and_ast_policy() {
    let mut p = LojbanParser::new();
    p.begin_generation();
    let rule = 475;
    let pos = 9;
    let idx = LojbanParser::memo_idx(pos, rule);
    let key = p.memo_key(pos, rule);
    assert_eq!(p.memo_get_pure(idx, key), None);
    p.memo_set(idx, key, i32::MAX);
    assert_eq!(p.memo_get(idx, key), Some(i32::MAX));
    p.ast_mode = true;
    assert_eq!(p.memo_get(idx, key), None);
    assert_eq!(p.memo_get_pure(idx, key), Some(i32::MAX));
    p.memo_set(idx, key, -1);
    assert_eq!(p.memo_get(idx, key), Some(-1));

    // Same hash bucket, distinct full position: overwrite, never false hit.
    let other_pos = pos + LojbanParser::CACHE_SLOTS as i32;
    assert_eq!(idx, LojbanParser::memo_idx(other_pos, rule));
    let other = p.memo_key(other_pos, rule);
    p.memo_set(idx, other, other_pos);
    assert_eq!(p.memo_get_pure(idx, key), None);
    assert_eq!(p.memo_get_pure(idx, other), Some(other_pos));

    // On rollover generation 1 is reused; old generation-1 keys must disappear.
    p.gen = LojbanParser::GEN_MAX;
    p.begin_generation();
    assert_eq!(p.memo_key(other_pos, rule), other);
    assert_eq!(p.memo_get_pure(idx, other), None);
}

#[cfg(all(
    feature = "compact-memo-packed",
    not(any(feature = "compact-memo", feature = "compact-memo-tag"))
))]
#[test]
fn packed_memo_slot_has_expected_layout() {
    assert_eq!(core::mem::size_of::<super::Slot>(), 12);
    assert_eq!(core::mem::align_of::<super::Slot>(), 4);
    assert_eq!(core::mem::offset_of!(super::Slot, key), 0);
    assert_eq!(core::mem::offset_of!(super::Slot, val), 8);
}

#[cfg(feature = "compact-memo-tag")]
#[test]
fn compact_tag_layout_and_epoch_contract() {
    assert_eq!(core::mem::size_of::<super::TagSlot>(), 8);
    let mut p = Box::new(LojbanParser::new());
    assert_eq!(p.memo_bytes(), 16384);
    // All bits of i32, including internal negative positions, are
    // represented before configure_tag narrows the input class.
    p.begin_generation();
    for pos in [i32::MIN, -1, 0, 2047, 2048, i32::MAX] {
        let key = p.memo_key(pos, 1023);
        let idx = LojbanParser::memo_idx(pos, 1023);
        p.memo_set(idx, key, pos);
        assert_eq!(p.memo_get_pure(idx, key), Some(pos));
    }
    // Short-input class has all 22 generation bits.
    p.configure_tag(2047);
    p.begin_generation();
    let idx = LojbanParser::memo_idx(0, 0);
    let key = p.memo_key(0, 0);
    p.memo_set(idx, key, 123);
    assert_eq!(p.memo_get_pure(idx, key), Some(123));
    // Outside the current tag class must not evict or falsely hit.
    let large = p.memo_key(2048, 0);
    assert_eq!(p.memo_get_pure(idx, large), None);
    p.memo_set(idx, large, 456);
    assert_eq!(p.memo_get_pure(idx, key), Some(123));
    // Class change changes tag encoding and invalidates all slots.
    p.configure_tag(i32::MAX as usize);
    p.begin_generation();
    assert_eq!(p.memo_get_pure(idx, p.memo_key(0, 0)), None);
    // Large class has two epoch bits. A low-epoch rollover clears
    // before reuse, and epoch zero neither reads nor writes.
    p.gen = 4;
    p.begin_generation();
    let one = p.memo_key(0, 0);
    p.memo_set(idx, one, 789);
    assert_eq!(p.memo_get_pure(idx, one), Some(789));
    for _ in 0..3 {
        p.begin_generation();
    }
    let zero = p.memo_key(0, 0);
    p.memo_set(idx, zero, 999);
    assert_eq!(p.memo_get_pure(idx, zero), None);
    p.begin_generation();
    assert_eq!(p.memo_get_pure(idx, p.memo_key(0, 0)), None);
    // A stale logical key cannot be inserted or read.
    p.memo_set(idx, one, 987);
    assert_eq!(p.memo_get_pure(idx, one), None);
    assert_eq!(p.memo_get_pure(idx, p.memo_key(0, 0)), None);
}

#[cfg(feature = "compact-memo-tag")]
#[test]
fn compact_tag_hash_bucket_is_injective_for_fixed_rule_and_high_bits() {
    // Exhaust the low position bits for every representable rule.
    for rule in 0..1024 {
        let mut seen = [false; 2048];
        for low in 0..2048 {
            let idx = LojbanParser::memo_idx(low, rule);
            assert!(!seen[idx]);
            seen[idx] = true;
        }
    }
}

#[cfg(feature = "compact-memo-tag")]
#[test]
fn compact_tag_reused_parser_matches_fresh_across_length_classes() {
    let mut reused = Box::new(LojbanParser::new());
    let mut fresh = Box::new(LojbanParser::new());
    for len in [0, 17, 2047, 2048, 4095, 4096, 17, 0] {
        let text = vec![b' '; len];
        for rule in 0..7 {
            let rule = StartRule::from_id(rule).unwrap();
            for ast in [false, true] {
                *fresh = LojbanParser::new();
                let a = if ast {
                    reused.parse_bytes_ast(&text, rule)
                } else {
                    reused.parse_bytes(&text, rule)
                };
                let b = if ast {
                    fresh.parse_bytes_ast(&text, rule)
                } else {
                    fresh.parse_bytes(&text, rule)
                };
                assert_eq!(
                    (
                        a,
                        reused.limit_error(),
                        reused.max_pos(),
                        reused.ast_truncated(),
                        reused.ast_slice()
                    ),
                    (
                        b,
                        fresh.limit_error(),
                        fresh.max_pos(),
                        fresh.ast_truncated(),
                        fresh.ast_slice()
                    )
                );
            }
        }
    }
}

#[cfg(feature = "compact-memo-tag-precomputed")]
#[test]
fn precomputed_tag_context_rejects_stale_writes_and_reads() {
    let mut p = Box::new(LojbanParser::new());
    p.configure_tag(2047);
    p.begin_generation();
    let idx = LojbanParser::memo_idx(23, 17);
    let old = p.memo_key(23, 17);
    p.memo_set(idx, old, 11);
    assert_eq!(p.memo_get_pure(idx, old), Some(11));
    p.begin_generation();
    let current = p.memo_key(23, 17);
    p.memo_set(idx, current, 22);
    p.memo_set(idx, old, 33);
    assert_eq!(p.memo_get_pure(idx, old), None);
    assert_eq!(p.memo_get_pure(idx, current), Some(22));

    // Invalidation also happens before the next generation begins.
    p.configure_tag(2048);
    p.memo_set(idx, current, 44);
    assert_eq!(p.memo_get_pure(idx, current), None);
    p.begin_generation();
    let changed = p.memo_key(23, 17);
    p.memo_set(idx, changed, 55);
    p.memo_set(idx, current, 66);
    assert_eq!(p.memo_get_pure(idx, changed), Some(55));
    assert_eq!(p.memo_get_pure(idx, current), None);
    // Ineligible positions never insert a zero tag, even when the table
    // contains an invalid zero slot.
    let invalid = p.memo_key(-1, 17);
    assert_eq!(invalid, 0);
    p.memo_set(idx, invalid, 77);
    assert_eq!(p.memo_get_pure(idx, invalid), None);
    assert_eq!(p.memo_get_pure(idx, changed), Some(55));
}

#[cfg(all(
    feature = "compact-memo-half",
    not(any(feature = "compact-memo", feature = "compact-memo-tag"))
))]
#[test]
fn half_cache_full_key_and_index_contract() {
    assert_eq!(LojbanParser::CACHE_SLOTS, 1024);
    let mut p = Box::new(LojbanParser::new());
    assert_eq!(p.memo_bytes(), 12_288);
    p.begin_generation();
    for rule in 0..1024 {
        let mut seen = [false; 1024];
        for pos in 0..1024 {
            let idx = LojbanParser::memo_idx(pos, rule);
            assert!(!seen[idx]);
            seen[idx] = true;
        }
    }
    let a = p.memo_key(0, 17);
    let b = p.memo_key(1024, 17);
    let idx = LojbanParser::memo_idx(0, 17);
    assert_eq!(idx, LojbanParser::memo_idx(1024, 17));
    p.memo_set(idx, a, 3);
    assert_eq!(p.memo_get_pure(idx, b), None);
    p.memo_set(idx, b, 7);
    assert_eq!(p.memo_get_pure(idx, a), None);
    assert_eq!(p.memo_get_pure(idx, b), Some(7));
    p.begin_generation();
    assert_eq!(p.memo_get_pure(idx, p.memo_key(1024, 17)), None);
}
