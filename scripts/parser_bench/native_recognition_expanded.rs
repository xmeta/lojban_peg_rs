//! Expanded parse-only differential probe. Both fresh and reused calls.
use lojban_peg_rs::{LojbanParser as Parser, ParseLimit, StartRule};
use std::io::{self, BufRead, Write};

fn run(p: &mut Parser, input: &[u8], rule: StartRule, limit: usize) -> [i32; 3] {
    p.set_recursion_limit(limit);
    let end = p.parse_bytes(input, rule);
    let error = match p.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    assert!(p.ast_slice().is_empty() && !p.ast_truncated());
    [end, error, p.max_pos()]
}

fn main() -> io::Result<()> {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| -> io::Result<()> {
            let mut reused = Box::new(Parser::new());
            let mut out = io::BufWriter::new(io::stdout().lock());
            writeln!(
                out,
                r#"{{"memo_bytes":{},"parser_bytes":{}}}"#,
                reused.memo_bytes(),
                std::mem::size_of::<Parser>()
            )?;
            for line in io::stdin().lock().lines() {
                let line = line?;
                let f: Vec<_> = line.split('\t').collect();
                assert_eq!(f.len(), 3);
                let rule = StartRule::from_id(f[0].parse().unwrap()).unwrap();
                let limit = f[1].parse().unwrap();
                assert_eq!(f[2].len() % 2, 0);
                let data: Vec<u8> = f[2]
                    .as_bytes()
                    .chunks_exact(2)
                    .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
                    .collect();
                let a = run(&mut reused, &data, rule, limit);
                let mut fresh = Box::new(Parser::new());
                let b = run(&mut fresh, &data, rule, limit);
                writeln!(out, "[{:?},{:?}]", a, b)?;
            }
            out.flush()
        })?
        .join()
        .unwrap()
}
