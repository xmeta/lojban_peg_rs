# 他のプロジェクトからの利用契約（#53）

[lojban-lexigen](https://github.com/xmeta/lojban-lexigen) のように語を作るプログラムが、語形と文の検証に本パーサーを使うときの約束を定める。
結果・AST・JSON の形式と版の上げ方は [PUBLIC_CONTRACT.md](PUBLIC_CONTRACT.md)、資源の上限は [RESOURCES.md](RESOURCES.md) に書き、ここでは繰り返さない。

**lojban-lexigen には、まだ組み込んでいない。** 相手側の変更は、相手のリポジトリで別に承認と査読を受ける。

## 分かることと、分からないこと

| 問い | 答えるもの |
|---|---|
| 文字列の全体が、1 つの gismu・lujvo・fu'ivla・cmevla の形か | 本パーサー（語の開始規則） |
| 文が文法に合うか | 本パーサー（`lojban_text`） |
| lujvo が、CLL の作り方どおりの形（余分なハイフンがない）か | 利用側。本パーサーは区別しない |
| rafsi・gismu が辞書にあるか、どの語から作ったか | 利用側。本パーサーは辞書を持たない |
| 語の意味、項構造、点数 | 利用側 |

受理は「語形が文法に合う」ことだけを表す。語が実在することや、意味・項構造が正しいことの根拠にしない。

## 語の検証

語には、語の開始規則（`Lujvo`・`Gismu`・`Fuhivla`・`Brivla`・`Cmevla`）を使い、入力の全体が受理されたときだけ合格とする。

```rust
match parser.parse_outcome(word, StartRule::Lujvo) {
    Outcome::Accepted { .. } => Check::Pass,
    Outcome::Partial { .. } | Outcome::Rejected => Check::Fail,
    Outcome::ResourceLimit(limit) => Check::Unknown(limit),
}
```

- **部分一致は不合格**: `melnau mi` は、先頭の `melnau` だけを受理して `Partial` になる。
- **資源の上限は「不明」**: 不合格として扱わない。
- **`lojban_text` で語を調べない**: `tosmabru` は 1 語ではないが、文としては `to smabru` の 2 語で受理される。
- **前後の空白とピリオドは取り除いてから渡す**: `.melnau` と `melnau ` は、語としては受理しない。
- **種類を知りたいとき**: `Brivla` を `parse_ast_outcome` で解析すると、根の規則名が `gismu`・`lujvo`・`fuhivla` のどれかになる。
- **モード**: 既定の peg モードを使う。camxes モードは開発中で、判定が変わりうる。

次の形も受理する。語を登録したり比べたりする前に、利用側で決まった形にそろえる。

| 受理する形 | そろえた形 | 理由 |
|---|---|---|
| `babyzda`・`bairtce` | `babzda`・`baitce` | 要らないハイフン。CLL 4.11 では作らない形だが、文法は区別しない（上流の ilmentufa も受理する） |
| `gehuzda` | `ge'uzda` | アポストロフィの代わりの `h`（大文字の `H` も） |
| `mel,nau` | `melnau` | 音節の区切りのカンマ |
| `MELnau` | `melnau` | 強勢を示す大文字 |

## 導入と制約

- **呼び出し方**: Rust のプログラムからはライブラリを使う。ほかの言語からは CLI の `--json --stdin`（1 行に 1 語）か Wasm を使う。
- **版の固定**: crates.io では公開していないので、Git の依存を `rev` か `tag` で固定する。`parse_outcome`・`set_work_budget`・`--json` は最新のリリース v1.1.0 にない。v1.1.0 では、`parse` の戻り値を入力の長さと比べ、負のときに `limit_error()` を見る。
- **版の更新**: 文法の修正で判定が変わることがある（マイナー版）。更新するときは、利用側の語の一覧で判定の差を調べる。
- **依存**: 本番の外部クレートは 0。解析中にヒープを確保せず、ファイルもネットワークも使わない。
- **資源**: `LojbanParser` は大きな値なので `Box` に置き、語ごとに作らず使い回す。外部から来た文字列には、長さの上限か `set_work_budget` を設定する。
- **ライセンス**: 本体は MIT。文法は ilmentufa（MIT）から派生しているので、再配布するときは `LICENSE` と `THIRD_PARTY_NOTICES.md` を含める。lojban-lexigen も MIT で、コードの組み合わせに支障はない。辞書データの権利は別の問題で、本リポジトリは辞書を含まない。

## 確かめたこと

- `tests/word_check_tests.rs` は、公開 API だけを使って `tests/integration/words.tsv` の 36 件を調べる。期待値は CLL の規則と例から決めた。CI で毎回実行する。
- 1 回だけの比較（2026-12-24）: lojban-lexigen `4953d50` の lujvo の組み立て（`src/morph.rs` の `join_multi`）が作る語を、`lujvo` で判定した。本パーサーの判定は 12ffb54 のもの。相手のコードは CLL 4.11 を別に実装したもので、本パーサーの文法とは独立している。

| 対象 | 件数 | 受理 | 拒否 |
|---|---:|---:|---:|
| 3 文字の rafsi と CV'V の 2 つの組（全件） | 1,596,474 | 1,594,774 | 1,700 |
| 2〜6 個の rafsi の乱数の組 | 4,000,000 | 3,994,539 | 5,461 |

乱数の組は、シード 20261224 の xorshift64 で、個数、各位置の形の種類（最後以外の位置では CVC の重みを 2 倍）、その形の rafsi の順に選んだ。拒否の割合は選び方で変わる。

拒否した 7,161 件は、すべて `ndj`・`ndz`・`ntc`・`nts` のどれかを含む。CLL 3.7 はこの 4 つを禁じているので、本パーサーの拒否が正しい。lojban-lexigen の組み立ては、この規則を調べていない（`ban` + `tcu` から `bantcu` を作る）。CLL 4.11 の手順には 3 連についての指示がない。この rafsi の組で 3.7 を守るには、`banytcu` のように y を入れる必要がある。

この比較は形だけを調べたもので、辞書にある語だけの比較や、CLL の全規則の証明ではない。
