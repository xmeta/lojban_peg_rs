# Quick start

[日本語](QUICKSTART.md)

lojban_peg_rs is a Rust parser that checks Lojban text and words against a PEG grammar (`grammar/lojban.peg`). It has no external crates and works offline. This page shows the minimal use of the Rust library, the CLI, WebAssembly and the offline playground. See the [README](../README.md) (Japanese) for details and the [CHANGELOG](../CHANGELOG.md) for changes.

> The crate is not published on crates.io yet ([assessment](DISTRIBUTION.md)). Use a Git dependency or the artifacts on [GitHub Releases](https://github.com/xmeta/lojban_peg_rs/releases).

## Rust library

Add a Git dependency, pinned to a tag:

<!-- quickstart: tag=v1.1.0 -->
```toml
[dependencies]
lojban_peg_rs = { git = "https://github.com/xmeta/lojban_peg_rs", tag = "v1.1.0" }
```

```rust
use lojban_peg_rs::{LojbanParser, StartRule};

fn main() {
    // The parser holds a fixed-size cache and AST buffer; keep it on the heap.
    let mut parser = Box::new(LojbanParser::new());

    // Is the whole string accepted as lojban_text?
    assert!(parser.accepts("mi klama le zarci"));

    // Choose a start rule. The result is the number of bytes consumed, or -1.
    // Some rules accept a prefix, so compare with the input length.
    let word = "klama";
    let end = parser.parse(word, StartRule::Gismu);
    assert_eq!(end, word.len() as i32);

    // On rejection, tell a grammar rejection from a resource limit.
    if parser.parse("mi klama", StartRule::LojbanText) < 0 {
        match parser.limit_error() {
            None => println!("not accepted by the grammar"),
            Some(limit) => println!("resource limit: {limit:?}"),
        }
    }

    // Syntax tree: enter/exit events with rule names and byte positions.
    let text = "mi klama";
    if parser.parse_bytes_ast(text.as_bytes(), StartRule::LojbanText) == text.len() as i32 {
        for event in parser.ast_events() {
            let kind = if event.is_exit { "exit " } else { "enter" };
            println!("{kind} {} @{}", event.rule_name().unwrap_or("?"), event.pos);
        }
    }
}
```

- One parser can be reused; each parse resets its state. Parsing does not allocate on the heap.
- Inputs are limited to `MAX_INPUT_LEN` bytes. For the recursion limit (default 128), see [docs/RESOURCES.md](RESOURCES.md). The work budget exists only on main (see "Unreleased" below).
- `cargo doc --open` shows the crate documentation.

### Unreleased: work budget (main)

The work budget (`set_work_budget`, `ParseLimit::WorkBudget`) is not in v1.1.0 (see the unreleased section of the [CHANGELOG](../CHANGELOG.md)). To use it before the next release, pin a revision of `main`:

<!-- quickstart: rev=270cb153cfe99d0231f88ef4363eafa4250271a6 -->
```toml
[dependencies]
lojban_peg_rs = { git = "https://github.com/xmeta/lojban_peg_rs", rev = "270cb153cfe99d0231f88ef4363eafa4250271a6" }
```

```rust
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};

fn main() {
    let mut parser = Box::new(LojbanParser::new());
    // Stop a parse after a fixed amount of work (docs/RESOURCES.md).
    parser.set_work_budget(Some(10_000));
    let end = parser.parse("mi klama", StartRule::LojbanText);
    match parser.limit_error() {
        Some(ParseLimit::WorkBudget) => println!("work budget exhausted"),
        Some(other) => println!("resource limit: {other:?}"),
        None => println!("verdict: {end}"),
    }
    parser.set_work_budget(None);
}
```

## CLI

Unpack the archive for your OS from Releases, or build from source:

```bash
cargo build --release --locked
./target/release/lojban-parse "mi klama le zarci"          # exit code 0 if accepted
./target/release/lojban-parse "klama" gismu                # choose a start rule
./target/release/lojban-parse --ast "mi klama"             # print the syntax tree
printf 'mi klama\nmi dlama\n' | ./target/release/lojban-parse --stdin   # OK / FAIL / LIMIT per line
```

Exit codes: 0 accepted, 1 rejected by the grammar, 2 argument or resource error.

## WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown --locked
```

The module has no imports. Write UTF-8 into the fixed input buffer (`input_cap()` bytes), then call `parse`:

```js
const { instance } = await WebAssembly.instantiate(await (await fetch('lojban_peg_rs.wasm')).arrayBuffer());
const e = instance.exports;
const bytes = new TextEncoder().encode('mi klama');
if (bytes.length > e.input_cap()) throw new Error('input too long');
new Uint8Array(e.memory.buffer, e.input_ptr(), bytes.length).set(bytes);
const end = e.parse(bytes.length, 0);          // 0 = lojban_text
const accepted = end === bytes.length;
const limit = e.parse_error();                 // 0: grammar verdict, 1: input too long, 2: recursion limit, 3: bad start rule; main adds 4: work budget
```

Use one instance with synchronous calls. In a browser, run it in a Web Worker to keep the UI responsive (`web/parser-worker.js`).

## Offline playground

A single HTML file that works without a network:

```bash
cargo build --release --lib --target wasm32-unknown-unknown --locked
python3 scripts/build_playground.py
# open target/playground/lojban_peg_playground.html in a browser
```

## Limits

- Verdicts follow this repository's grammar; differences from upstream camxes are in [docs/EXTERNAL_CORPUS.md](EXTERNAL_CORPUS.md). Syntactic acceptance says nothing about meaning.
- Compatibility of the AST and the Wasm ABI follows the README sections on the library API and WebAssembly and the [CHANGELOG](../CHANGELOG.md).
