//! Native runner for scripts/regression_bench.py (#51). Development-only.
//!
//! `native MODE CALLS WARMUP` reads one input on stdin, parses it with
//! `StartRule::LojbanText` (MODE `parse` or `ast`), and prints one JSON line:
//! the result, the work used, and CALLS individually timed calls after
//! WARMUP untimed ones. CALLS = 0 prints the result without timing (used for
//! instruction counts, where the runner is run with 1 and 2 calls).
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};
use std::hint::black_box;
use std::io::{self, Read};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let ast = args.next().unwrap() == "ast";
    let calls: usize = args.next().unwrap().parse().unwrap();
    let warmup: usize = args.next().unwrap().parse().unwrap();
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut parser = Box::new(LojbanParser::new());
    let parse = |p: &mut LojbanParser| {
        let bytes = black_box(input.as_slice());
        if ast {
            p.parse_bytes_ast(bytes, StartRule::LojbanText)
        } else {
            p.parse_bytes(bytes, StartRule::LojbanText)
        }
    };
    let expected = parse(&mut parser);
    let work = parser.work_used();
    for _ in 0..warmup {
        assert_eq!(black_box(parse(&mut parser)), expected);
    }
    let mut times = Vec::with_capacity(calls);
    for _ in 0..calls {
        let start = Instant::now();
        let end = black_box(parse(&mut parser));
        times.push(start.elapsed().as_nanos());
        assert_eq!(end, expected);
    }
    assert_eq!(parser.work_used(), work, "work differs between calls");
    let error = parser.limit_error().map_or("none", ParseLimit::name);
    // VmHWM starts afresh at exec; ru_maxrss seen by the parent would include
    // the parent's own memory. Linux only.
    let peak_rss = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            let line = s.lines().find(|l| l.starts_with("VmHWM:"))?;
            line.split_whitespace().nth(1)?.parse::<u64>().ok()
        })
        .map_or("null".to_string(), |kib| kib.to_string());
    println!(
        r#"{{"elapsed_ns":{times:?},"end":{expected},"error":"{error}","work":{work},"max_pos":{},"truncated":{},"ast":{:?},"memo_bytes":{},"peak_rss_kib":{peak_rss}}}"#,
        parser.max_pos(),
        parser.ast_truncated(),
        parser.ast_slice(),
        parser.memo_bytes()
    );
}
