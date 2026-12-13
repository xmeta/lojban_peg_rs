use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::hint::black_box;
use std::io::{self, Read};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let ast = args.next().unwrap() == "ast";
    let batch: u32 = args.next().unwrap().parse().unwrap();
    let samples: usize = args.next().unwrap().parse().unwrap();
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut parser = LojbanParser::new();
    let mut parse = || {
        let bytes = black_box(input.as_slice());
        if ast {
            parser.parse_bytes_ast(bytes, StartRule::LojbanText)
        } else {
            parser.parse_bytes(bytes, StartRule::LojbanText)
        }
    };
    let expected = parse();
    let mut times = Vec::new();
    for sample in 0..samples + 3 {
        let start = Instant::now();
        for _ in 0..batch {
            assert_eq!(black_box(parse()), expected);
        }
        if sample >= 3 {
            times.push(start.elapsed().as_nanos());
        }
    }
    // The runner builds older revisions too, whose ParseLimit has fewer variants.
    #[allow(unreachable_patterns)]
    let error = match parser.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
        Some(_) => 4,
    };
    println!(
        r#"{{"elapsed_ns":{times:?},"end":{expected},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"memo_bytes":{}}}"#,
        parser.max_pos(),
        parser.ast_truncated(),
        parser.ast_slice(),
        parser.memo_bytes()
    );
}
