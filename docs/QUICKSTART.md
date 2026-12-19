# クイックスタート

[English](QUICKSTART.en.md)

lojban_peg_rs は、ロジバンの文と語を PEG 文法（`grammar/lojban.peg`）で判定する Rust パーサーです。外部クレートに依存せず、ネットワークなしで動きます。ここでは Rust ライブラリ・CLI・WebAssembly・オフライン版の最小の使い方を示します。仕様の詳細は [README](../README.md)、変更履歴は [CHANGELOG](../CHANGELOG.md) を参照してください。

> 現在 crates.io には公開していません（[配布の検討](DISTRIBUTION.md)）。Git の依存か、[GitHub Releases](https://github.com/xmeta/lojban_peg_rs/releases) の配布物を使います。

## Rust ライブラリ

`Cargo.toml` に Git の依存として加えます（タグで版を固定してください）。

<!-- quickstart: tag=v1.1.0 -->
```toml
[dependencies]
lojban_peg_rs = { git = "https://github.com/xmeta/lojban_peg_rs", tag = "v1.1.0" }
```

```rust
use lojban_peg_rs::{LojbanParser, StartRule};

fn main() {
    // 固定容量のキャッシュと AST バッファを含む大きな値なので、ヒープに置く。
    let mut parser = Box::new(LojbanParser::new());

    // 文全体が lojban_text として受理されるか。
    assert!(parser.accepts("mi klama le zarci"));

    // 開始規則を選ぶ。戻り値は消費したバイト数で、失敗は -1。
    // 部分一致を許す規則もあるので、完全一致は入力長と比べる。
    let word = "klama";
    let end = parser.parse(word, StartRule::Gismu);
    assert_eq!(end, word.len() as i32);

    // 拒否のときは、文法による拒否かリソース上限かを区別する。
    if parser.parse("mi klama", StartRule::LojbanText) < 0 {
        match parser.limit_error() {
            None => println!("文法上受理されない"),
            Some(limit) => println!("リソース上限: {limit:?}"),
        }
    }

    // 構文木: 規則名・開始/終了・バイト位置のイベント列。
    let text = "mi klama";
    if parser.parse_bytes_ast(text.as_bytes(), StartRule::LojbanText) == text.len() as i32 {
        for event in parser.ast_events() {
            let kind = if event.is_exit { "exit " } else { "enter" };
            println!("{kind} {} @{}", event.rule_name().unwrap_or("?"), event.pos);
        }
    }
}
```

- 1 つのパーサーを繰り返し使えます。解析ごとに状態は初期化されます。解析中にヒープ確保はしません。
- 入力は最大 `MAX_INPUT_LEN` バイトです。再帰上限（既定 128）は [docs/RESOURCES.md](RESOURCES.md) を参照してください。作業予算は main だけの機能です（下の「未リリースの機能」）。
- `cargo doc --open` でクレートの文書を読めます。

### 未リリースの機能：作業予算（main）

作業予算（`set_work_budget`、`ParseLimit::WorkBudget`）は v1.1.0 にはありません（[CHANGELOG](../CHANGELOG.md) の未リリースの項）。次のリリースより前に使うときは、`main` の特定のリビジョンに固定します。

<!-- quickstart: rev=270cb153cfe99d0231f88ef4363eafa4250271a6 -->
```toml
[dependencies]
lojban_peg_rs = { git = "https://github.com/xmeta/lojban_peg_rs", rev = "270cb153cfe99d0231f88ef4363eafa4250271a6" }
```

```rust
use lojban_peg_rs::{LojbanParser, ParseLimit, StartRule};

fn main() {
    let mut parser = Box::new(LojbanParser::new());
    // 一定量の作業で解析を打ち切る（docs/RESOURCES.md）。
    parser.set_work_budget(Some(10_000));
    let end = parser.parse("mi klama", StartRule::LojbanText);
    match parser.limit_error() {
        Some(ParseLimit::WorkBudget) => println!("作業予算切れ"),
        Some(other) => println!("リソース上限: {other:?}"),
        None => println!("判定: {end}"),
    }
    parser.set_work_budget(None);
}
```

## CLI

Releases の各 OS 向けアーカイブを展開するか、ソースから構築します。

```bash
cargo build --release --locked
./target/release/lojban-parse "mi klama le zarci"          # 受理なら終了コード 0
./target/release/lojban-parse "klama" gismu                # 開始規則を指定
./target/release/lojban-parse --ast "mi klama"             # 構文木を表示
printf 'mi klama\nmi dlama\n' | ./target/release/lojban-parse --stdin   # 行ごとに OK / FAIL / LIMIT
```

終了コードは受理 0、文法拒否 1、引数・リソースのエラー 2 です。

## WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --lib --target wasm32-unknown-unknown --locked
```

Wasm は import を持たず、入力用の固定バッファ（`input_cap()` バイト）に UTF-8 を書き込んでから `parse` を呼びます。

```js
const { instance } = await WebAssembly.instantiate(await (await fetch('lojban_peg_rs.wasm')).arrayBuffer());
const e = instance.exports;
const bytes = new TextEncoder().encode('mi klama');
if (bytes.length > e.input_cap()) throw new Error('input too long');
new Uint8Array(e.memory.buffer, e.input_ptr(), bytes.length).set(bytes);
const end = e.parse(bytes.length, 0);          // 0 = lojban_text
const accepted = end === bytes.length;
const limit = e.parse_error();                 // 0 なら文法による判定、1 = 入力が長すぎる、2 = 再帰上限、3 = 開始規則が不正。main では 4 = 作業予算切れ が加わる
```

単一インスタンス・同期呼び出しが前提です。ブラウザでは Web Worker で動かすと UI を止めません（`web/parser-worker.js`）。

## オフライン版

ネットワークなしで使える単一 HTML のプレイグラウンドを作れます。

```bash
cargo build --release --lib --target wasm32-unknown-unknown --locked
python3 scripts/build_playground.py
# target/playground/lojban_peg_playground.html をブラウザで直接開く
```

## 限界

- 判定は本リポジトリの文法によります。上流 camxes との違いは [docs/EXTERNAL_CORPUS.md](EXTERNAL_CORPUS.md) にあります。構文上の受理は、意味の正しさを意味しません。
- AST・Wasm ABI の互換性方針は README の「ライブラリAPI」「WebAssembly」と [CHANGELOG](../CHANGELOG.md) の記載に従います。
