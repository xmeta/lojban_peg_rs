# 構成

パーサーの部品と、1 回の解析の流れを示す。数値の上限は [RESOURCES.md](RESOURCES.md)、前提にしている性質は [INVARIANTS.md](INVARIANTS.md) にある。

## 全体

文法（PEG）の多くの規則は、Rust の 1 つの関数（`r_規則名`）に対応する。selma'o（cmavo の品詞）の規則の多くは関数を持たず、生成した Trie の表でまとめて判定する。文字の規則の多くも、生成した表や共通の処理で判定する。関数は入力と開始位置を受け取り、終了位置か、失敗の -1 を返す。解析器を実行時に組み立てることはない。

```
grammar/lojban.peg ──（生成器）──→ src/*_generated.rs ─┐
        │                                             ├─→ ライブラリ ─→ CLI・Wasm・Playground
        └──（人が対応づけて保守）──→ src/grammar.rs など ─┘
        │
        └──（独立参照器 scripts/peg_oracle.py）──→ 判定と AST を Rust と照合
```

`src/grammar.rs` と `src/phonology.rs` は、全体が自動生成されるわけではない。文法を変えたら、対応する関数も直す。両者の一致は、文法を直接解釈する独立参照器との照合で確かめる。

## ソース

| ファイル | 役割 |
|---|---|
| `src/lib.rs` | 公開 API、パーサーの状態、メモ表、AST の記録、作業予算、事前走査 |
| `src/grammar.rs` | 構文と形態素の規則関数、peg モードの消去（SI・SA・SU）、引用 |
| `src/erasure.rs` | camxes モードの消去（SI・SA・SU） |
| `src/phonology.rs` | 音韻の規則関数、selma'o の分類、句の共通処理 |
| `src/selmao_generated.rs`・`src/phonology_generated.rs`・`src/first_generated.rs` | 文法から生成した表（語彙の Trie、文字の分類、先頭に来うる selma'o） |
| `src/tables.rs` | 文字の判定に使う表と関数 |
| `src/outcome.rs` | 結果を型で区別する公開 API（`parse_outcome`・`parse_ast_outcome`） |
| `src/costly.rs`・`src/landmarks.rs`・`src/vy_cache.rs` | 同じ計算の繰り返しを防ぐ、固定長の補助の表 |
| `src/ast_names.rs` | AST の番号と規則名の対応 |
| `src/main.rs`・`src/wasm.rs` | CLI と Wasm の入り口 |
| `src/*_tests.rs`・`src/tests.rs`・`src/kani_proofs.rs` | テストと証明 |
| `tests/` | 公開 API・CLI のテストと、共通のコーパス |
| `scripts/` | 生成器、独立参照器、監査、リリースの検査（開発用で、本番には入らない） |

## 1 回の解析

入り口は `parse_internal`（`src/lib.rs`）である。

1. **状態を戻す。** メモ表は消さずに世代番号を進め、前の解析の結果を無効にする。長すぎる入力はここで断る。
2. **事前に走査する。** 開始規則が `lojban_text` のときだけ、消去の語（SI・SA・SU）、BAhE、ZEI、BU などが最後に現れる位置を求める。それより後ろでは、これらの語を調べる処理を省ける。
3. **開始規則を呼ぶ。** 選択肢は書かれた順に試し、最初に成功したものに決める（PEG の順序付き選択）。結果はメモ表に残し、同じ規則と位置の評価し直しを減らす。
4. **AST を仕上げる。** AST を記録する解析では、成功と分かっている部分木に印だけを置いておき、最後に展開する。

戻り値は消費したバイト数である。入力全体が正しいかどうかは、戻り値が入力の長さと等しいかで決まる（`accepts` はこれを調べる）。

## 固定した資源

解析中にヒープを使わない。メモ表と AST の領域は、大きさを固定してパーサーの値の中に持つ。

- **メモ表**は枠が足りなければ上書きする。評価し直すだけで、判定は変わらない。
- **AST** が領域に収まらないときは空にして、`ast_truncated()` を真にする。判定は返す。
- **再帰と作業量**が上限に達したら解析を止め、文法上の拒否とは別の結果（`limit_error()`）にする。

## 2 つのモード

- **peg モード**（既定）は、`grammar/lojban.peg` のとおりに判定する。
- **camxes モード**は、参照パーサー ilmentufa の camxes に判定を合わせる（開発中）。同じ規則関数の中で、違うところだけを切り替える。目標にする文法は、上流の写しの `grammar/camxes.peg` である。

合わせた差と残る差は [EXTERNAL_CORPUS.md](EXTERNAL_CORPUS.md) にある。

## 検証の組み合わせ

| 手段 | 見つけるもの |
|---|---|
| 独立参照器との監査 | 文法と Rust の判定・AST の食い違い |
| 規則関数の契約テスト | どの規則・どの位置から呼んでも守るべき性質の破れ |
| 不変条件のテスト、Kani | 前提の破れ。証明した範囲は表に明記する |
| ファジング | 想定していない入力での異常 |
| 適合性コーパス（[CONFORMANCE.md](CONFORMANCE.md)） | Native・Wasm・CLI の結果の違い |
| 変異テスト | テスト自体の見落とし |
| 外部コーパスとの比較 | camxes との差 |
