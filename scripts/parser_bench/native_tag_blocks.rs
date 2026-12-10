//! Fresh-process block benchmark; one parser reused for the fixed row sequence.
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::hint::black_box;
use std::io::{self, BufRead};
use std::time::Instant;

fn main() {
    let mut parser = Box::new(LojbanParser::new());
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let rule = StartRule::from_id(fields[0].parse().unwrap()).unwrap();
        let ast = fields[1] == "ast";
        assert!(ast || fields[1] == "parse");
        let batch: usize = fields[2].parse().unwrap();
        assert!((8..=4096).contains(&batch));
        assert_eq!(fields[3].len() % 2, 0);
        let input: Vec<u8> = fields[3]
            .as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect();
        let mut parse = || {
            if ast {
                parser.parse_bytes_ast(black_box(input.as_slice()), rule)
            } else {
                parser.parse_bytes(black_box(input.as_slice()), rule)
            }
        };
        let expected = parse();
        let mut batches = Vec::new();
        for sample in 0..10 {
            let start = Instant::now();
            for _ in 0..batch {
                assert_eq!(black_box(parse()), expected);
            }
            if sample >= 3 {
                batches.push(start.elapsed().as_nanos());
            }
        }
        let mut individual = Vec::new();
        for _ in 0..64 {
            let start = Instant::now();
            assert_eq!(black_box(parse()), expected);
            individual.push(start.elapsed().as_nanos());
        }
        let error = match parser.limit_error() {
            None => 0,
            Some(ParseLimit::InputTooLong) => 1,
            Some(ParseLimit::RecursionLimit) => 2,
        };
        println!(
            r#"{{"elapsed_ns":{batches:?},"individual_ns":{individual:?},"end":{expected},"error":{error},"max_pos":{},"truncated":{},"ast":{:?},"memo_bytes":{},"parser_bytes":{}}}"#,
            parser.max_pos(),
            parser.ast_truncated(),
            parser.ast_slice(),
            parser.memo_bytes(),
            core::mem::size_of::<LojbanParser>()
        );
    }
}
