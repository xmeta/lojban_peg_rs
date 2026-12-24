use lojban_peg_rs::{AstEvent, LojbanParser, Mode, StartRule, AST_CAP};
use std::env;
use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::process;
use std::time::Instant;

const NARRATIVE: &str = "ca lo pu zi nicte lo nixli poi se cmene zoi gy. Alice .gy. cu sanli vi lo rirxe .i lo ractu poi blabi cu bajra klama .i ri cusku lu .oi mi lerci li'u .i la .alis. cu jundi lo nu lo ractu cu nenri lo kevna kei .ije ri klama lo kevna mu'i lo nu facki lo du'u ma fasnu";
const USAGE: &str = "Usage: lojban-parse [--mode M] [--work-budget N] [--ast] <lojban_text> [rule] | [--mode M] [--work-budget N] --stdin [rule] | --bench
  rule: lojban_text (default) | lujvo | fuhivla | gismu | brivla | cmevla | cmavo
  --ast: print the parse tree (rule name, byte span, source text) on success
  --mode M: peg (default) or camxes (follow ilmentufa camxes; in development)
  --work-budget N: stop with a resource limit after N work units (default: unlimited)";

/// AST イベント列を前順のインデント付き木として書き出す。
fn write_ast_tree(out: &mut impl Write, input: &[u8], events: &[AstEvent]) -> io::Result<()> {
    // 開始イベント時点では終了位置が未知のため、終了イベントで埋めてから前順に出力する。
    let mut nodes: Vec<(u32, usize, usize, usize)> = Vec::with_capacity(events.len() / 2);
    let mut stack: Vec<usize> = Vec::new();
    for event in events {
        if event.is_exit {
            let index = stack.pop().expect("balanced AST");
            nodes[index].2 = event.pos as usize;
        } else {
            stack.push(nodes.len());
            nodes.push((
                event.rule_id,
                event.pos as usize,
                event.pos as usize,
                stack.len() - 1,
            ));
        }
    }
    for (rule_id, start, end, depth) in nodes {
        let name = lojban_peg_rs::ast_rule_name(rule_id).unwrap_or("?");
        let text = String::from_utf8_lossy(&input[start..end]);
        writeln!(
            out,
            "{:indent$}{name} [{start}..{end}] {:?}",
            "",
            text.trim_end(),
            indent = depth * 2
        )?;
    }
    Ok(())
}

fn run_benchmark(parser: &mut LojbanParser) {
    let mut big_doc = String::with_capacity(110_000);
    for i in 0..400 {
        if i > 0 {
            big_doc.push_str(" ni'o ");
        }
        big_doc.push_str(NARRATIVE);
    }

    // 検証兼ウォームアップ
    let end = parser.parse(&big_doc, StartRule::LojbanText);
    assert_eq!(
        parser.limit_error(),
        None,
        "benchmark exceeded parser resource limit"
    );
    assert_eq!(
        end,
        big_doc.len() as i32,
        "108 KB benchmark document failed to parse"
    );

    const ITERS: u32 = 20;
    let t0 = Instant::now();
    let mut sink: i64 = 0;
    for _ in 0..ITERS {
        sink += i64::from(parser.parse(black_box(&big_doc), StartRule::LojbanText));
    }
    black_box(sink);
    let avg_ms = t0.elapsed().as_secs_f64() * 1000.0 / f64::from(ITERS);
    let mb_s = (big_doc.len() as f64 / (1024.0 * 1024.0)) / (avg_ms / 1000.0);
    println!(
        "400 paragraphs, {} bytes: {:.3} ms/parse | {:.2} MiB/s | Memo RAM: {:.1} KB (O(1))",
        big_doc.len(),
        avg_ms,
        mb_s,
        parser.memo_bytes() as f64 / 1024.0
    );
}

fn run_stdin(parser: &mut LojbanParser, rule: StartRule) {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        match input.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                eprintln!("Input error: {e}");
                process::exit(2);
            }
        }
        if line.last() == Some(&b'\n') {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        }
        let end = parser.parse_bytes(&line, rule);
        let status = if parser.limit_error().is_some() {
            "LIMIT"
        } else if end >= 0 && end as usize == line.len() {
            "OK"
        } else {
            "FAIL"
        };
        // 対話的なサブプロセス呼び出し向けに 1 行ごとにフラッシュする
        if let Err(e) = writeln!(output, "{status}").and_then(|_| output.flush()) {
            eprintln!("Output error: {e}");
            process::exit(2);
        }
    }
    if let Err(e) = output.flush() {
        eprintln!("Output error: {e}");
        process::exit(2);
    }
}

fn main() {
    let mut parser = Box::new(LojbanParser::new());
    let mut args: Vec<String> = env::args().collect();
    let mut options = false;
    if args.get(1).map(String::as_str) == Some("--mode") {
        let Some(mode) = args.get(2).and_then(|name| Mode::from_name(name)) else {
            eprintln!("--mode needs peg or camxes");
            process::exit(2);
        };
        parser.set_mode(mode);
        args.drain(1..3);
        options = true;
    }
    if args.get(1).map(String::as_str) == Some("--work-budget") {
        let Some(budget) = args
            .get(2)
            .and_then(|n| n.parse::<u64>().ok())
            .filter(|&n| n > 0)
        else {
            eprintln!("--work-budget needs a positive integer");
            process::exit(2);
        };
        parser.set_work_budget(Some(budget));
        args.drain(1..3);
        options = true;
    }
    if options && (args.len() == 1 || args[1] == "--bench") {
        eprintln!("{USAGE}");
        process::exit(2);
    }
    if args.len() == 1 || (args.len() == 2 && matches!(args[1].as_str(), "--help" | "-h")) {
        println!("{USAGE}");
        return;
    }
    if args.len() == 2 && args[1] == "--bench" {
        run_benchmark(&mut parser);
        return;
    }
    let ast = args[1] == "--ast";
    let positional = &args[1 + usize::from(ast)..];
    if positional.is_empty()
        || positional.len() > 2
        || positional[0] == "--bench"
        || (ast && positional[0] == "--stdin")
    {
        eprintln!("{USAGE}");
        process::exit(2);
    }
    let name = positional
        .get(1)
        .map(String::as_str)
        .unwrap_or("lojban_text");
    let Some(rule) = StartRule::from_name(name) else {
        eprintln!("Unknown start rule: {name}");
        process::exit(2);
    };
    if positional[0] == "--stdin" {
        run_stdin(&mut parser, rule);
        return;
    }
    let input = &positional[0];
    let end = if ast {
        parser.parse_bytes_ast(input.as_bytes(), rule)
    } else {
        parser.parse(input, rule)
    };
    if let Some(error) = parser.limit_error() {
        eprintln!("Parse resource limit: {error:?}");
        process::exit(2);
    }
    let ok = end >= 0 && end as usize == input.len();
    if ok {
        println!("VALID ({end}/{})", input.len());
    } else {
        println!("INVALID (max_pos={}/{})", parser.max_pos(), input.len());
    }
    if ok && ast {
        if parser.ast_truncated() {
            eprintln!("AST exceeds fixed capacity ({AST_CAP} u32 entries)");
            process::exit(2);
        }
        let events: Vec<_> = parser.ast_events().collect();
        let stdout = io::stdout();
        if let Err(e) = write_ast_tree(&mut stdout.lock(), input.as_bytes(), &events) {
            eprintln!("Output error: {e}");
            process::exit(2);
        }
    }
    process::exit(if ok { 0 } else { 1 });
}
