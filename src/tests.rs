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
    assert_eq!(p.memo_bytes(), 32 * 1024);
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
    assert_ne!(p.tok_gen, p.gen);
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
            for push in ["ast_push_enter(", "ast_push_exit(", "ast_push_leaf("] {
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
