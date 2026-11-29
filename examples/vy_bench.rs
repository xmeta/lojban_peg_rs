//! Manual timing only; CI uses deterministic work counters instead.
use lojban_peg_rs::{LojbanParser, StartRule};
use std::{hint::black_box, time::Instant};

fn main() {
    let mut parser = Box::new(LojbanParser::new());
    for n in [1024, 4096, 16384, 65536, 262144] {
        for pattern in [b"y".as_slice(), b"aiy".as_slice(), b"yya".as_slice()] {
            let input: Vec<u8> = (0..n).map(|i| pattern[i % pattern.len()]).collect();
            for rule in [StartRule::Cmavo, StartRule::LojbanText] {
                for ast in [false, true] {
                    let mut times = [0u128; 5];
                    for elapsed in &mut times {
                        let start = Instant::now();
                        let end = if ast {
                            parser.parse_bytes_ast(black_box(&input), rule)
                        } else {
                            parser.parse_bytes(black_box(&input), rule)
                        };
                        black_box(end);
                        *elapsed = start.elapsed().as_nanos();
                    }
                    times.sort_unstable();
                    println!(
                        "n={n}, pattern={}, rule={rule:?}, ast={ast}, median_ns={}",
                        std::str::from_utf8(pattern).unwrap(),
                        times[2]
                    );
                }
            }
        }
    }
}
