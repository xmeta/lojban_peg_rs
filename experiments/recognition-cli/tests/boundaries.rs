//! Public API boundary regressions for the surviving native recognition profiles.
#![cfg(not(any(
    feature = "memo-6k",
    feature = "memo-3k",
    feature = "memo-1536",
    feature = "memo-768",
    feature = "memo-zero",
    feature = "memo-trace"
)))]

use lojban_peg_rs::{ParseLimit, RecognitionParser, StartRule, MAX_INPUT_LEN};
use reference::{LojbanParser, StartRule as RefRule};

fn observe(p: &mut RecognitionParser, s: &[u8], id: i32) -> (i32, i32, u8) {
    let end = p.parse_bytes(s, StartRule::from_id(id).unwrap());
    let err = match p.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    assert!(p.ast_slice().is_empty() && !p.ast_truncated());
    (end, p.max_pos(), err)
}

fn oracle(p: &mut LojbanParser, s: &[u8], id: i32) -> (i32, i32, u8) {
    let end = p.parse_bytes(s, RefRule::from_id(id).unwrap());
    let err = match p.limit_error() {
        None => 0,
        Some(reference::ParseLimit::InputTooLong) => 1,
        Some(reference::ParseLimit::RecursionLimit) => 2,
    };
    (end, p.max_pos(), err)
}

fn compare(p: &mut RecognitionParser, r: &mut LojbanParser, s: &[u8], id: i32) -> (i32, i32, u8) {
    let got = observe(p, s, id);
    let want = oracle(r, s, id);
    assert_eq!(got, want, "rule {id}, input length {}", s.len());
    got
}

#[test]
fn public_api_absolute_generation_wrap() {
    // Lexical starts advance exactly once per parse, unlike text starts
    // with the erasure scan and possible additional generation changes.
    // Start from fresh generation 0, never mutate private parser fields.
    const GEN_MAX: usize = 0x003f_ffff;
    let mut p = Box::new(RecognitionParser::new());
    let mut r = Box::new(LojbanParser::new());
    let seed = compare(&mut p, &mut r, b"coi", 6);
    assert_eq!(seed.0, 3);
    // Empty lujvo fails its vowel precheck and should not overwrite
    // the seed's memo slots. Check every operation on both parsers.
    for _ in 1..GEN_MAX {
        assert_eq!(compare(&mut p, &mut r, b"", 1).0, -1);
    }
    // Generation 1 is reached again. A different input at the original
    // position/rule must not inherit the original successful result.
    let got = compare(&mut p, &mut r, b"klama", 6);
    let fresh = observe(&mut RecognitionParser::new(), b"klama", 6);
    assert_eq!(got, fresh);
    assert_ne!(got.0, seed.0);
    for (s, id) in [
        (b"mi klama".as_slice(), 0),
        (b"mi sa do klama".as_slice(), 0),
        (b"coi".as_slice(), 6),
        (b"blari'o".as_slice(), 1),
    ] {
        let got = compare(&mut p, &mut r, s, id);
        assert_eq!(got, observe(&mut RecognitionParser::new(), s, id));
    }
}

#[test]
fn actual_large_positions_and_recovery() {
    // Cover both sides of the 1 MiB epoch representation boundary
    // with a real grammar invocation far into the input, not just a key.
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let mut p = Box::new(RecognitionParser::new());
            let mut r = Box::new(LojbanParser::new());
            for pos in [(1 << 20) - 1, 1 << 20, (1 << 20) + 1] {
                let mut s = b"mi ".to_vec();
                s.resize(pos, b' ');
                s.extend_from_slice(b"klama");
                let accepted = compare(&mut p, &mut r, &s, 0);
                assert_eq!(accepted.0, s.len() as i32);
                assert_eq!(accepted.2, 0);
                // Some punctuation is valid ignored material in Lojban.
                // Use several same-length mutations and require at least
                // one observable change, not a guessed grammar rejection.
                let mut changed = false;
                for replacement in [
                    b"!!!!!",
                    b"klamx",
                    b"na na",
                    b"ku ku",
                    b"li li",
                    b"\xff\x80\0\xff\0",
                ] {
                    s[pos..].copy_from_slice(replacement);
                    let actual = compare(&mut p, &mut r, &s, 0);
                    assert_eq!(actual, observe(&mut RecognitionParser::new(), &s, 0));
                    changed |= actual != accepted;
                }
                assert!(changed, "mutations must include an observable change");
                assert_eq!(compare(&mut p, &mut r, b"mi klama", 0).0, 8);
            }
            // A dense long input exercises repeated memo placements, rather
            // than only a large whitespace offset.
            let mut dense = b"mi klama .i ".repeat(90_000);
            dense.extend_from_slice(b"mi klama");
            assert!(dense.len() > (1 << 20));
            let got = compare(&mut p, &mut r, &dense, 0);
            assert_eq!(got.0, dense.len() as i32);
            assert_eq!(got.2, 0);
            assert_eq!(compare(&mut p, &mut r, b"coi", 6).0, 3);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
#[ignore = "requires an approximately 2 GiB valid allocation; run on a memory-qualified native host"]
fn actual_max_input_length_boundary() {
    assert_eq!(MAX_INPUT_LEN, reference::MAX_INPUT_LEN);
    // A safe, real, zero-initialized allocation; never construct a fake
    // oversized slice. A lexical start avoids scanning the entire buffer.
    let mut data = vec![0u8; MAX_INPUT_LEN + 1];
    data[..6].copy_from_slice(b"klama ");
    let mut p = Box::new(RecognitionParser::new());
    let mut r = Box::new(LojbanParser::new());
    for n in [MAX_INPUT_LEN - 1, MAX_INPUT_LEN, MAX_INPUT_LEN + 1] {
        let got = compare(&mut p, &mut r, &data[..n], 3);
        if n > MAX_INPUT_LEN {
            assert_eq!(got, (-1, 0, 1));
        } else {
            assert_ne!(got.2, 1);
        }
    }
    assert_eq!(compare(&mut p, &mut r, b"klama", 3).0, 5);
}
