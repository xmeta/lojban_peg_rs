# 開発への参加

作業の進め方と、提出前に確かめることをまとめる。守るべき制約と判断の基準は [AGENTS.md](AGENTS.md)、コードの構成は [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)、脆弱性の報告は [SECURITY.md](SECURITY.md) にある。この文書と食い違うときは AGENTS.md に従う。

## 流れ

1. **Issue を立てる。** 目的・非対象・受入条件を書く。誤りの報告と作業にはフォームがあり、必要な項目が空だと投稿できない。最適化にはテンプレートがある。誤字などの軽微な修正では省いてよい。
2. **ブランチで作業する。** 1 つの PR は 1 つの目的に絞る。途中で見つけた別の課題は、別の Issue にする。
3. **PR を出す。** テンプレートの「対象HEAD」に、検証したコミットの SHA を書く。PR の記入は仕組みでは強制されないので、査読で確かめる。目的・非対象・受入条件・検証の証跡・対象 HEAD のどれかがない PR は差し戻す。
4. **独立した査読を受ける。** 実装は xmeta、査読は metasquare-jp が担当する。実装に関わった者は承認できない。同じ者がアカウントを切り替えても、独立した査読にはならない。
5. **指摘に対応し、再査読を受ける。** HEAD を更新すると、前の CI の成功と承認は使えなくなる。
6. **統合する。** 次をすべて確かめてから行う。
   - 対象の HEAD で、必須 CI がすべて成功している
   - その HEAD が独立した査読で承認されている
   - 未解決の指摘がない
   - main との競合がない
7. **main の CI を確かめる。** PR の CI とは別に、統合後のコミットの結果を見る。失敗したら、次の作業より先に直す。確かめてから Issue を更新する。

統合では、確かめた HEAD の SHA を指定する。確認の後に HEAD が変わっていれば、統合は失敗する。

```bash
gh api -X PUT repos/xmeta/lojban_peg_rs/pulls/番号/merge -f sha=確認したSHA -f merge_method=merge
```

## 手元の確認

必要なものは、Rust の stable と Python 3。Wasm の検査には Node と `wasm32-unknown-unknown` ターゲットも使う。

Rust を変えたら、少なくとも次を実行する。

```bash
cargo +stable fmt --check
```

```bash
cargo +stable clippy --all-targets --locked -- -D warnings
```

```bash
cargo +stable test --release --locked
```

変えた場所に応じて、次も実行する。

| 変えたもの | 実行するもの |
|---|---|
| 文法（`grammar/lojban.peg`）や規則関数 | `python3 scripts/audit_text_peg.py`、`python3 scripts/audit_arbitrary_peg.py`、`python3 scripts/rule_coverage.py --check`。下の「生成物」も行う |
| camxes モード | 上の 2 つの監査に `--grammar camxes` を付けたもの、`python3 scripts/test_external_corpus.py` |
| 音韻の規則（`src/phonology.rs`） | `python3 scripts/audit_phonology_peg.py` |
| 生成物（`src/*_generated.rs`）の元 | `generate_selmao.py`・`generate_phonology.py`・`generate_first.py` を実行して作り直し、それぞれ `--check` で確かめる |
| 判定・AST・作業量 | `CONFORMANCE_BLESS=1 cargo +stable test --release --locked --test conformance_tests native_` で期待値を作り直し、差分を PR で説明する |
| Wasm ABI | `cargo +stable build --release --lib --target wasm32-unknown-unknown --locked` の後に `node scripts/test_wasm.mjs` と `node scripts/test_conformance_wasm.mjs`。clippy も `cargo +stable clippy --release --lib --target wasm32-unknown-unknown --locked -- -D warnings` で行う |
| 文書だけ | リンク先と記述が正しいこと |

監査のスクリプトは再帰が深い。スタックが足りずに落ちるときは、同じシェルで先に `ulimit -s unlimited` を実行する。

## CI

必須の検査は [ci.yml](.github/workflows/ci.yml)（Parser tests）にある。ジョブは並列に動く。

| ジョブ | 確かめること |
|---|---|
| `tests` | 書式、clippy、Rust と Wasm のテスト、パッケージ、生成物、ライセンスの記載 |
| `peg-audit` | 判定と AST が独立参照器と一致すること（両方のモード）、文法のカバレッジ |
| `differential` | 以前の版との差分監査、selma'o の分類の監査、母音の計算の作業量 |
| `playground` | Playground と Web Worker（Node と Chromium） |
| `debug-tests` | debug ビルドのテスト |
| `fuzz` | 不変条件のファジング（60 秒） |
| `mutation-controls` | わざと入れた誤りを、テストが検出すること |
| `phonology-peg` | 音韻の規則関数と独立参照器の一致 |
| `peg-aot` | 開発用の AOT 生成器 |
| `kani` | Kani による証明 |
| `performance-gate` | 分岐元と比べた性能予算（[benchmarks/regression.md](benchmarks/regression.md)）。pull request だけ |

`src/`・`Cargo.toml`・`Cargo.lock`・`README.md`・ライセンスの文書・リリース用のスクリプトなどを変えると、[release.yml](.github/workflows/release.yml) の検証（Linux・Windows・macOS の CLI と Wasm）も動く。動いたときは、その成功も統合に必要である。公開はしない（[docs/RELEASE_WORKFLOW.md](docs/RELEASE_WORKFLOW.md)）。

- テストを飛ばす、弱める、隔離するといった方法で CI を通さない。
- 再実行は、ランナーの故障や割り当て待ちの時間切れのように、変更と関係のない失敗に限る。

## 変更ごとの決まり

- **文法**: 既定の peg モードの正本は [grammar/lojban.peg](grammar/lojban.peg)。文法を先に決め、Rust の実装を合わせる。camxes モードについては [docs/EXTERNAL_CORPUS.md](docs/EXTERNAL_CORPUS.md) を見る。
- **不具合の修正**: 修正前に失敗するテストを加える。
- **依存**: 本番の外部クレートは 0、解析中のヒープ確保も 0 を保つ。
- **性能**: 最適化は [docs/OPTIMIZATION_POLICY.md](docs/OPTIMIZATION_POLICY.md) に従い、採用しなかった結果も残す。
- **変更履歴**: 利用者に見える変更は [CHANGELOG.md](CHANGELOG.md) の「未リリース」に書く。

Issue・PR・文書は日本語で書く。既存の英語の文書は英語のまま保つ。
