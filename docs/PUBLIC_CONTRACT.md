# 公開契約（#49）

利用者が頼ってよい形式と動作を定める。対象は、AST のイベント列、JSON 出力、Wasm ABI、CLI、Rust の公開 API。
同じ入力に対する経路ごとの結果の対応は [CONFORMANCE.md](CONFORMANCE.md)、資源の上限の意味は [RESOURCES.md](RESOURCES.md) に書く。

契約のうち機械で確かめられる部分は、CI で確かめる（下の「検証」）。

最新のリリース v1.1.0 にないもの（次のリリースから使える）: Rust の `parse_outcome`・`parse_ast_outcome`・診断・作業予算・モード（全体は [CHANGELOG.md](../CHANGELOG.md)）、CLI の `--json`・`--diagnose`・`--mode`・`--work-budget`、Wasm の `diagnose`・`diagnosis_ptr`・`set_mode`・`set_work_budget`・`work_used` と、`parse_error()` の 4。リリースするときに、この段落を消す。

## AST のイベント列

`parse_bytes_ast` の `ast_slice()` と、Wasm の `ast_ptr()`・`ast_len()` は、同じ `u32` の列を返す。2 要素で 1 つのイベントになる。

| 要素 | 内容 |
|---|---|
| 1 つ目 | `規則ID * 2 + 終了ビット`（0 = 開始、1 = 終了） |
| 2 つ目 | バイト位置（開始イベントでは開始位置、終了イベントでは終了位置） |

- **規則 ID**: 今は 0〜186。名前は `ast_rule_name(id)`、Wasm では `ast_rule_name_ptr`・`ast_rule_name_len` で得る。全 ID と名前は `tests/contract/ast_rules.tsv` に固定してある。文法の全 479 規則のうち、この 187 規則だけを記録する。
- **順序**: 開始と終了は正しく入れ子になり、終了イベントの規則は、開いている最も内側の規則と一致する。子は入力の順に並び、重ならない。
- **範囲**: 位置は入力の先頭からのバイト数で、文字数でも UTF-16 の単位でもない。範囲は `[開始, 終了)`。子の範囲は親の範囲に含まれる。範囲は、後ろの空白や休止を含むことがある。長さ 0 の節もある。
- **葉**: `any_word`・`CMEVLA`・`gismu`・`lujvo`・`fuhivla`・`zoi_open`・`zoi_word`・`zoi_close` と、selma'o の名前の規則（大文字で始まり `_clause` で終わらないもの。`KOhA` など）は、子を持たない。
- **根**: 根の数は決めない。`lojban_text` で受理した入力の根は `text` の 1 つだが、開始規則が `CMAVO` のときは、受理してもイベントが 0 件になる。
- **部分一致**: 開始規則によっては、先頭だけを受理して終わる。そのときのイベントは、受理した範囲のもの。

どの規則がどう入れ子になるかは文法で決まり、文法の修正で変わりうる（「版と互換性」）。

### 失敗と容量

| 状態 | 終了位置 | イベント | 見分け方 |
|---|---|---|---|
| 受理・部分一致 | 0 以上 | あり（0 件のこともある） | `limit_error()` は `None`、`ast_truncated()` は偽 |
| 受理・部分一致、構文木が容量を超えた | 0 以上 | 空 | `ast_truncated()` が真 |
| 文法による拒否 | -1 | 空 | `limit_error()` は `None` |
| 資源の上限 | -1 | 空 | `limit_error()` が `Some`。受理・拒否は分からない |

- イベントの容量は `AST_CAP`（32,768 要素、16,384 イベント）で固定。容量は後の版で増えることがある。
- `max_pos()` は投機的な先読みを含む最遠の位置で、エラーの位置ではない。値は契約に含めない。
- Rust では、この 4 つを型で区別する `parse_outcome`・`parse_ast_outcome` がある。

## JSON 出力（版 1）

`lojban-parse --json <text> [rule]` は、1 つの結果を 1 行で標準出力に書く。`--json --stdin [rule]` は、入力の 1 行ごとに 1 行を書く（JSON Lines）。スキーマは [parse-result-v1.schema.json](parse-result-v1.schema.json)。

```json
{"format":"lojban-peg-parse","version":1,"mode":"peg","start_rule":"gismu","input_bytes":8,"result":"partial","end":5,"limit":null,"ast_truncated":false,"nodes":[{"rule":"gismu","start":0,"end":5,"parent":null}]}
```

| 項目 | 内容 |
|---|---|
| `format`・`version` | 常に `"lojban-peg-parse"` と `1` |
| `mode` | `"peg"` か `"camxes"` |
| `start_rule` | `lojban_text`・`lujvo`・`fuhivla`・`gismu`・`BRIVLA`・`CMEVLA`・`CMAVO` |
| `input_bytes` | 入力のバイト数 |
| `result` | `"accepted"`（全体を受理）・`"partial"`（先頭だけ受理）・`"rejected"`（文法による拒否）・`"limit"`（資源の上限） |
| `end` | 受理した範囲の終わり。受理していなければ `null` |
| `limit` | `result` が `"limit"` のときだけ、`"input_too_long"`・`"recursion_limit"`・`"work_budget"`。それ以外は `null` |
| `ast_truncated` | 受理したが、構文木が容量を超えたら `true` |
| `nodes` | 構文木の節を前順に並べた配列。受理していないか、容量を超えたら `null` |
| `diagnosis` | `--diagnose` を付けたときだけある。拒否の原因と位置（[DIAGNOSTICS.md](DIAGNOSTICS.md)）。拒否でないか、資源の上限で調べきれなければ `null` |

節は `rule`（規則名）・`start`・`end`（バイト位置）・`parent`（親の番号。根は `null`）を持つ。前順なので、親の番号は必ず自分より小さい。

- **入れ子にしない理由**: 関係節が 3 段の文でも、節を入れ子にすると JSON の深さは約 100 になる。深さを 128 などに制限する JSON ライブラリがあり、少し複雑な文が読めなくなる。
- **符号化**: UTF-8。版 1 の出力は ASCII の文字だけを使う。数は整数だけ。項目の順序と空白に意味はない。
- **入力の文字列は含まない**: 入力は UTF-8 とは限らないため。語を取り出すには、入力のバイト列を `start` と `end` で切る。JavaScript では `TextEncoder` でバイト列にしてから切る。
- **終了コード**: `accepted` は 0、`partial` と `rejected` は 1、`limit` と `ast_truncated` が `true` のときは 2。`--stdin` では、入出力の失敗がなければ 0。入出力の失敗は 2。引数の誤りは 2 で、標準出力には何も書かない。
- **入力**: 引数は UTF-8 に限る。UTF-8 でない引数は、引数の誤りになる。`--stdin` は任意のバイト列を行ごとに読み、行末の `\n` と、その直前の `\r` を 1 つずつ取り除く。`input_bytes` と位置は、取り除いた後の行で数える。改行を含む入力は `--stdin` では渡せない。
- Playground の「AST JSON」は、空でない入力の全体を受理し、構文木が容量に収まったときに、同じ JSON を書き出す（読みやすいように改行を入れる）。空の入力、部分一致、拒否、資源の上限、構文木の容量超過では書き出さない。

## CLI のその他の出力

次のものは契約に含む: オプションの意味、終了コード（受理は 0、部分一致と拒否は 1、資源の上限・構文木の容量超過・引数の誤り・入出力の失敗は 2）、`--stdin` の 1 行ごとの `OK`・`FAIL`・`LIMIT`。
`VALID`・`INVALID`・`DIAGNOSIS` の行と `--ast` の木は、人が読むためのもので、書式は契約に含めない。プログラムから読むときは `--json` を使う。標準エラー出力の文言も含めない。

## Wasm ABI

`wasm32-unknown-unknown` の成果物は、線形メモリ `memory` と次の関数を公開する。インポートはない。1 つのインスタンスを同時に複数の処理から使わないこと。

| 関数 | 内容 |
|---|---|
| `input_ptr() -> i32`、`input_cap() -> i32` | 入力を書く場所と、その大きさ（256 KiB） |
| `parse(len: i32, start: i32) -> i32`、`parse_ast(len: i32, start: i32) -> i32` | 解析。終了位置か -1 を返す。`parse_ast` は AST も記録する |
| `parse_error() -> i32` | 直前の解析の状態: 0 = 上限なし、1 = 入力長が不正か大きすぎる、2 = 再帰上限、3 = 不明な開始規則、4 = 作業予算切れ |
| `max_pos() -> i32` | 最遠の位置（上の説明のとおり） |
| `ast_ptr() -> i32`、`ast_len() -> i32`、`ast_truncated() -> i32` | AST のイベント列の場所、`u32` の要素数、容量超過（0 か 1） |
| `ast_rule_count() -> i32`、`ast_rule_name_ptr(id: i32) -> i32`、`ast_rule_name_len(id: i32) -> i32` | 規則の数と名前（ASCII）。範囲外の ID では 0 と -1 |
| `set_mode(mode: i32) -> i32` | モード（0 = peg、1 = camxes）。設定できれば 1、不明な値なら何も変えずに 0 |
| `set_work_budget(units: i64)`、`work_used() -> i64` | 作業予算（0 = 無制限）と、直前の解析の作業量。値は符号なし 64 ビット |
| `diagnose(len: i32) -> i32`、`diagnosis_ptr() -> i32` | 拒否の原因の番号と、位置 3 つの場所（[DIAGNOSTICS.md](DIAGNOSTICS.md)） |
| `memo_bytes() -> i32` | メモ化の表の大きさ。診断用で、値は契約に含めない |

- 開始規則の番号は、0 = `lojban_text`、1 = `lujvo`、2 = `fuhivla`、3 = `gismu`、4 = `BRIVLA`、5 = `CMEVLA`、6 = `CMAVO`。
- AST と規則名の場所は、次の解析までだけ使う。残すときは写しを取る。
- `audit_` で始まる関数は `audit-work` 機能つきの診断用ビルドだけにあり、契約に含めない。

## 版と互換性

版番号は [Semantic Versioning](https://semver.org/lang/ja/) に従う。

| 変更 | 扱い |
|---|---|
| 規則 ID の番号や名前の変更・再利用、イベントの形式の変更 | メジャー版 |
| Wasm の関数の削除、引数・戻り値・エラー番号の意味の変更 | メジャー版 |
| Rust の公開 API・CLI のオプション・終了コードを壊す変更 | メジャー版 |
| JSON の項目の削除・改名・意味の変更、`mode`・`start_rule`・`result` の値の追加 | JSON の `version` を上げ、メジャー版にする |
| Rust の `StartRule`・`Mode`・`Outcome`・`Ast` の種別の追加 | メジャー版 |
| 規則 ID・Wasm の関数・エラー番号・JSON の項目・`limit` と `cause` の名前・`ParseLimit` と `Cause` の種別の追加 | マイナー版 |
| 文法の修正による判定や AST の変化 | マイナー版。`CHANGELOG.md` に書く |

- 利用者は、知らない規則 ID と規則名を読めるようにし、知らない JSON の項目を無視し、知らない `limit` の名前、`ParseLimit` の種別、`parse_error()` の番号を、資源の上限か引数の誤りとして扱う。
- 規則 ID は後ろに加えるだけで、使わなくなった ID も再利用しない。名前の順に並ぶとは限らない。
- `AST_RULE_COUNT`・`AST_CAP` の値と `AST_RULE_NAMES` の長さは増えることがあり、値は契約に含めない。`AST_RULE_NAMES` は、長さを型に書かず、スライスとして使う。
- 壊す変更をするときは、`CHANGELOG.md` に、変わる点と移行の手順を書く。JSON の版を上げるときは、古いスキーマを残す。
- camxes モードは開発中で、判定と AST は版によらず変わりうる。イベントと JSON の形式は、上の契約に従う。

## 検証

`node scripts/test_contract.mjs`（リリースビルドの CLI と Wasm が必要）は、次のことを確かめる。

- 規則 ID と名前が `tests/contract/ast_rules.tsv` と、Wasm の関数の名前・引数の数・戻り値の種類が記録と一致する。
- `tests/contract/json_cases.json` の引数に対する CLI の出力が、`tests/contract/json_expected.jsonl` と 1 バイトも違わない。
- 共通コーパスの入力（改行を含むものと、Wasm のバッファを超えるものを除く）を、両方のモードと全開始規則の組で解析し、CLI の JSON と、Wasm のイベント列から作った JSON が一致する。
- すべての JSON が、スキーマと上の規則（入れ子、順序、範囲、葉、`null` になる条件）に従う。わざと壊した JSON は拒否される。

形式を意図して変えるときは、`CONTRACT_BLESS=1 node scripts/test_contract.mjs` で記録を作り直し、差分を PR で説明する。
