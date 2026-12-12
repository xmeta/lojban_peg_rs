//! Paired mixed-document workload and retained-pool probe.
use lojban_peg_rs::{LojbanParser as Parser, ParseLimit, StartRule};
use std::{
    hint::black_box,
    io::{self, BufRead},
    time::Instant,
};

type Row = (StartRule, Vec<u8>);
fn run(p: &mut Parser, row: &Row) -> [i32; 3] {
    let end = p.parse_bytes(black_box(row.1.as_slice()), row.0);
    let error = match p.limit_error() {
        None => 0,
        Some(ParseLimit::InputTooLong) => 1,
        Some(ParseLimit::RecursionLimit) => 2,
    };
    assert!(p.ast_slice().is_empty() && !p.ast_truncated());
    [end, error, p.max_pos()]
}

fn snapshot() -> [u64; 3] {
    let text = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap();
    ["Rss:", "Anonymous:", "Pss:"].map(|key| {
        let mut words = text
            .lines()
            .find(|l| l.starts_with(key))
            .unwrap()
            .split_whitespace();
        assert_eq!(words.next(), Some(key));
        let n: u64 = words.next().unwrap().parse().unwrap();
        assert_eq!(words.next(), Some("kB"));
        n * 1024
    })
}

fn main() {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let mut groups: Vec<Vec<Row>> = vec![Vec::new(); 4];
            for line in io::stdin().lock().lines() {
                let line = line.unwrap();
                let f: Vec<_> = line.split('\t').collect();
                assert_eq!(f.len(), 3);
                let group: usize = f[0].parse().unwrap();
                let rule = StartRule::from_id(f[1].parse().unwrap()).unwrap();
                assert_eq!(f[2].len() % 2, 0);
                let bytes = f[2]
                    .as_bytes()
                    .chunks_exact(2)
                    .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
                    .collect();
                groups[group].push((rule, bytes));
            }
            assert!(groups.iter().all(|g| !g.is_empty()));
            let mut p = Box::new(Parser::new());
            println!(
                r#"{{"memo_bytes":{},"parser_bytes":{}}}"#,
                p.memo_bytes(),
                std::mem::size_of::<Parser>()
            );
            let mode = std::env::args().nth(1).unwrap();
            if mode == "pool" {
                let rows: Vec<_> = groups.iter().flatten().collect();
                let mut pool: Vec<Box<Parser>> = Vec::with_capacity(1024);
                println!("{:?}", snapshot());
                for count in [64, 256, 1024] {
                    while pool.len() < count {
                        let mut fresh = Box::new(Parser::new());
                        let v = run(&mut fresh, rows[pool.len() % rows.len()]);
                        black_box(v);
                        pool.push(fresh);
                    }
                    black_box(&pool);
                    println!("{:?}", snapshot());
                }
                let sem: Vec<_> = pool
                    .iter_mut()
                    .enumerate()
                    .map(|(i, p)| run(p, rows[(i + 1) % rows.len()]))
                    .collect();
                println!("{sem:?}");
                black_box(pool);
                return;
            }
            assert!(mode == "reference" || mode == "timing");
            // Both new and reused results are recorded before any timing.
            let mut expected = Vec::new();
            for rows in &groups {
                let reused: Vec<_> = rows.iter().map(|r| run(&mut p, r)).collect();
                let fresh: Vec<_> = rows
                    .iter()
                    .map(|r| run(&mut Box::new(Parser::new()), r))
                    .collect();
                assert_eq!(reused, fresh);
                expected.push(reused);
            }
            println!("{expected:?}");
            if mode == "reference" {
                return;
            }
            // Construct/drop includes heap allocation, not process start.
            let mut samples = Vec::new();
            for sample in 0..10 {
                let start = Instant::now();
                for _ in 0..1024 {
                    let fresh = Box::new(Parser::new());
                    black_box(&fresh);
                    drop(fresh);
                }
                if sample >= 3 {
                    samples.push(start.elapsed().as_nanos());
                }
            }
            println!("{samples:?}");
            for (rows, want) in groups.iter().zip(&expected) {
                for fresh in [false, true] {
                    let mut samples = Vec::new();
                    for sample in 0..10 {
                        let start = Instant::now();
                        for _ in 0..4 {
                            for (row, expected) in rows.iter().zip(want) {
                                let value = if fresh {
                                    run(&mut Box::new(Parser::new()), row)
                                } else {
                                    run(&mut p, row)
                                };
                                assert_eq!(black_box(value), *expected);
                            }
                        }
                        if sample >= 3 {
                            samples.push(start.elapsed().as_nanos());
                        }
                    }
                    println!("{samples:?}");
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
