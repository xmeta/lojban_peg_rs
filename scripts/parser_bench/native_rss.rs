//! Development-only fresh-process RSS runner. No performance counters.
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::hint::black_box;
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().expect("mode");
    if mode == "calibrate" {
        let bytes: usize = args.next().unwrap().parse().unwrap();
        assert!(bytes == 0 || bytes == 8 * 1024 * 1024);
        let mut data = vec![0u8; bytes];
        for i in (0..bytes).step_by(4096) {
            data[i] = 1;
        }
        black_box(&data);
        println!("{{\"touched_bytes\":{bytes}}}");
        return Ok(());
    }
    assert!(mode == "parse" || mode == "ast");
    let rule = StartRule::from_id(args.next().unwrap().parse().unwrap()).unwrap();
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut parser = LojbanParser::new();
    let mut parse = || {
        let bytes = black_box(input.as_slice());
        if mode == "ast" {
            parser.parse_bytes_ast(bytes, rule)
        } else {
            parser.parse_bytes(bytes, rule)
        }
    };
    let end = parse();
    for _ in 1..8 {
        assert_eq!(black_box(parse()), end);
    }
    let error = match parser.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    println!(
        r#"{{"end":{end},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"memo_bytes":{},"parser_bytes":{}}}"#,
        parser.max_pos(), parser.ast_truncated(), parser.ast_slice(),
        parser.memo_bytes(), core::mem::size_of::<LojbanParser>()
    );
    Ok(())
}
