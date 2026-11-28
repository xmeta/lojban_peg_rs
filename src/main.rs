use lojban_peg_rs::{LojbanParser, StartRule};
use std::env;
use std::io::{self, BufRead};
use std::time::Instant;

const NARRATIVE: &str = "ca lo pu zi nicte lo nixli poi se cmene zoi gy. Alice .gy. cu sanli vi lo rirxe .i lo ractu poi blabi cu bajra klama .i ri cusku lu .oi mi lerci li'u .i la .alis. cu jundi lo nu lo ractu cu nenri lo kevna kei .ije ri klama lo kevna mu'i lo nu facki lo du'u ma fasnu";

fn run_benchmark(parser: &mut LojbanParser) {
    let mut big_doc = String::with_capacity(110_000);
    for i in 0..400 {
        if i > 0 {
            big_doc.push_str(" ni'o ");
        }
        big_doc.push_str(NARRATIVE);
    }

    // Verify & warmup
    let end = parser.parse(&big_doc, StartRule::LojbanText);
    assert_eq!(end, big_doc.len() as i32, "108 KB benchmark document failed to parse");

    const ITERS: u32 = 20;
    let t0 = Instant::now();
    let mut sink: i64 = 0;
    for _ in 0..ITERS {
        sink += parser.parse(&big_doc, StartRule::LojbanText) as i64;
    }
    let avg_ms = t0.elapsed().as_secs_f64() * 1000.0 / (ITERS as f64);
    let mb_s = (big_doc.len() as f64 / (1024.0 * 1024.0)) / (avg_ms / 1000.0);
    if sink == -1 {
        println!("sink");
    }
    println!(
        "108 KB (400 paragraphs, {} bytes): {:.3} ms/parse | {:.2} MB/s | Memo RAM: {:.1} KB (O(1))",
        big_doc.len(),
        avg_ms,
        mb_s,
        parser.memo_bytes() as f64 / 1024.0
    );
}

fn main() {
    // Heap-box the 32 KB parser struct on native so stack usage stays tiny
    let mut parser = Box::new(LojbanParser::new());
    let args: Vec<String> = env::args().collect();

    if args.len() >= 2 && args[1] == "--bench" {
        run_benchmark(&mut parser);
        return;
    }

    if args.len() >= 2 && args[1] == "--stdin" {
        let stdin = io::stdin();
        for line in stdin.lock().lines().flatten() {
            println!("{}", if parser.accepts(&line) { "OK" } else { "FAIL" });
        }
        return;
    }

    if args.len() >= 2 {
        let s = &args[1];
        let rule = if args.len() >= 3 {
            StartRule::from_name(&args[2]).unwrap_or(StartRule::LojbanText)
        } else {
            StartRule::LojbanText
        };
        let end = parser.parse(s, rule);
        let ok = end == s.len() as i32;
        if ok {
            println!("VALID ({}/{})", end, s.len());
            std::process::exit(0);
        } else {
            println!("INVALID (max_pos={}/{})", parser.max_pos(), s.len());
            std::process::exit(1);
        }
    }

    println!("Usage:");
    println!("  lojban-parse \"mi klama le zarci\" [lojban_text|BRIVLA|gismu|lujvo|fuhivla|CMEVLA|CMAVO]");
    println!("  lojban-parse --stdin");
    println!("  lojban-parse --bench");
}
