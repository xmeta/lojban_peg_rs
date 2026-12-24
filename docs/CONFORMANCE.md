# Native・Wasm・CLI の適合性契約（#46）

同じ入力バイト列と開始規則に対して、Native ライブラリ、Wasm ABI、CLI が返す結果の対応を定める。共通コーパスは `tests/conformance/cases.txt`、期待値は `tests/conformance/expected.tsv`。

## 照合の仕組み

- `expected.tsv` は Native ライブラリの結果で、`CONFORMANCE_BLESS=1 cargo test --release --test conformance_tests native_` が生成元のコーパスから作る。手で編集しない。行は `cases.txt` の展開順で、行番号・開始規則・入力長が一致しなければ古いとして失敗する。
- Native（`tests/conformance_tests.rs`）：毎回新しいパーサーと、全ケースを順に解析し続けるパーサーの両方が期待値と一致すること。後者は資源制限に達した後の再利用も含む。
- Wasm（`scripts/test_conformance_wasm.mjs`）：release と wasm-size の両プロファイルで、1つのインスタンスを全ケースで使い回す。
- CLI（`tests/conformance_tests.rs`）：引数モード、`--ast` モード、`--stdin` モード（開始規則ごとに1プロセス）。
- これは標本による照合で、全入力についての等価性の証明ではない。
- JSON 出力と Wasm のイベント列の一致は、`scripts/test_contract.mjs` が同じコーパスで確かめる（[PUBLIC_CONTRACT.md](PUBLIC_CONTRACT.md)）。

## コーパスの書式

- 1行1件：開始規則（カンマ区切りの名前、または全7規則を表す `*`）、タブ、入力。空行と `#` で始まる行は無視する。
- 入力のエスケープ：`\\` `\t` `\n` `\r` `\xHH`。`\(単位\)*N` は単位を N 回繰り返す（入れ子は不可）。
- `@file:パス` は回帰コーパス（`tests/corpus/regression/*.bin`、区切りバイト `0x1e`）の各ケースを取り込む。
- コーパスの開始規則名は大小文字を区別しない。CLI に渡すのは正規の名前（`lojban_text` `lujvo` `fuhivla` `gismu` `BRIVLA` `CMEVLA` `CMAVO`）で、CLI 自身は `StartRule::from_name` の綴り（この7つと `brivla` `cmevla` `cmavo`）だけを受け付ける。

## 観測値の対応

| 観測値 | Native | Wasm ABI | CLI |
|---|---|---|---|
| 消費位置 | `parse_bytes` / `parse_bytes_ast` の戻り値（失敗は -1） | `parse` / `parse_ast` の戻り値 | 完全一致なら `VALID (end/len)`、それ以外は `INVALID (max_pos=M/len)` |
| 最遠到達位置 | `max_pos()` | `max_pos()` | `INVALID` 行の `M`（そのモードの解析のもの） |
| 資源制限 | `limit_error()`：`None` / `InputTooLong` / `RecursionLimit` / `WorkBudget` | `parse_error()`：0 / 1 / 2 / 4 | 終了コード 2、stdout は空、stderr に `Parse resource limit`。`--stdin` では `LIMIT` |
| 作業量（#45） | `work_used()` | `work_used()`（`u64`） | 出力しない |
| AST | `ast_slice()` の `u32` 列 | `ast_ptr()`・`ast_len()` の同じ列 | `--ast` の木表示（ノードごとに1行、`ast_len / 4` 行） |
| AST 容量超過 | `ast_truncated()` が真、`ast_slice()` は空 | `ast_truncated()` が 1、`ast_len()` は 0 | 完全一致なら `VALID` 行の後に stderr へ容量超過、終了コード 2。部分一致・拒否では通常どおり `INVALID` 行で終了コード 1 |
| 受理 | 消費位置が入力長に等しい | 同じ | 終了コード 0（`--stdin` では `OK`、部分一致と拒否は `FAIL`） |

作業量は既定（予算なし）での値を `expected.tsv` の `work`・`ast_work` 列に記録し、Wasm でも一致することを確かめる。Wasm ではさらに先頭200件について、予算をその値にすると結果が変わらず、1少なくすると `parse_error() == 4` になることを確かめる（予算の意味は [RESOURCES.md](RESOURCES.md)）。

AST なしの解析では AST の列は常に空で、`ast_truncated` は偽になる（Native と Wasm の両方で検査する）。

`lojban_text` は `text EOF` なので、完全一致か拒否のどちらかで部分一致はない。現在のコーパスで資源制限（再帰上限）に達するのは `lojban_text` の入力だけである（観測）。

## 経路ごとに扱えない入力（仕様）

- **Wasm**：入力バッファは 256 KiB（`input_cap()`）。これを超える長さは解析前に `-1` を返し、`parse_error() == 1` とし、AST・最遠位置を消去する。Native の `InputTooLong` は `MAX_INPUT_LEN`（約 2 GiB）を超える場合だけなので、256 KiB を超え 2 GiB 以下の入力では Native は解析し、Wasm は拒否する。コーパスは境界の前後（262,144 / 262,145 バイト）を含む。
- **CLI の引数モード**：入力は1つのコマンドライン引数なので、UTF-8 で NUL を含まないこと（NUL は OS の引数に入らず、不正な UTF-8 は `std::env::args` が受け付けない）。OS の引数長の上限があるため、試験は 100,000 バイト以下に限る。入力が `--mode` `--work-budget` `--ast` `--json` `--stdin` `--bench` に等しい場合は CLI のオプションとして解釈される（開始規則を明示すれば `-h` と `--help` は入力として扱う）。
- **CLI の `--stdin`**：入力は行単位で、改行を含めない。行末の `\n` と、その直前の `\r` は1つずつ取り除く。不正な UTF-8 は扱える。AST は `--json` を付けたときだけ出力する。

## 変更の扱い

意図的に結果を変える変更では、`expected.tsv` を再生成し、差分を PR で説明する。経路間の差を新たに許す場合は、この文書の「扱えない入力」に追記する。
