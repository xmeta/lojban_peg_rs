# lojban_peg_rs

475規則のロジバンPEG文法（`grammar/lojban.peg`）を事前コンパイル（AOT）した、ゼロ依存・パレート最適設計の Rust パーサープロジェクトです。ネイティブ CLI・ライブラリおよび **`#![no_std]` / アロケータ不要の WebAssembly (`wasm32-unknown-unknown`)** の両方を単一クレートからビルドできます。

## 主な最適化
- **固定 32 KB O(1) L1常駐キャッシュ**: `2,048 × 16バイト`（`#[repr(C, align(16))]`）のダイレクトマップキャッシュにより、入力サイズに依存せず常に 32 KB の定数メモリで動作します。
- **256バイト LUT & O(1) `match` トライ**: 全文字クラス判定を `[bool; 256]` テーブル参照（1命令）へ、全119種の `selma'o` を先頭1バイト `match` トライへ展開しています。
- **ゼロアロケーション & `no_std` Wasm**: `zoi` デリミタ比較も含め解析中のヒープ確保が一切発生せず、`wasm32-unknown-unknown` ではアロケータを含まない極小バイナリを生成します。
- **語境界 `sa` / `si` / `su` 事前スキャン**: `sanli` や `viska` 等の誤発火を防ぎつつ、不要な消去判定を O(1) で枝刈りします。

## ビルド・テスト・ベンチマーク

```bash
# 全283テスト + 108 KB (400段落) テストを実行
cargo test --release

# ネイティブ CLI ビルド & 108 KB ベンチマーク実行
cargo run --release -- --bench

# 単文解析 / 標準入力一括解析
cargo run --release -- "mi klama le zarci"
printf "mi klama le zarci\nmi dlama\n" | cargo run --release -- --stdin
```

## WebAssembly (`wasm32-unknown-unknown`) ビルド

```bash
rustup target add wasm32-unknown-unknown

# 速度最優先（LLVM -O3 + Fat LTO）
cargo build --release --target wasm32-unknown-unknown

# サイズ最優先（opt-level = "z"）
cargo build --profile wasm-size --target wasm32-unknown-unknown

# ブラウザデモ起動
python3 -m http.server 8000
# -> http://localhost:8000/web/index.html を開く
```
