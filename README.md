# lojban_peg_rs 1.1.0

479規則のロジバンPEG文法（`grammar/lojban.peg`）を事前コンパイルした Rust パーサーです。外部クレートに依存せず、ネイティブ CLI・ライブラリと `no_std` WebAssembly ライブラリを提供します。

- はじめての方: [クイックスタート](docs/QUICKSTART.md)（[English](docs/QUICKSTART.en.md)）
- 目標と残りの作業: [ロードマップ](docs/ROADMAP.md)
- 変更履歴: [CHANGELOG.md](CHANGELOG.md)
- 配布物: [GitHub Releases](https://github.com/xmeta/lojban_peg_rs/releases)。crates.io には未公開です（[配布の検討](docs/DISTRIBUTION.md)）。

## 外部パーサーとの比較

[外部比較ベンチマーク](benchmarks/external-parsers.md)の実測（2026-12-29、
GitHub Actions、AMD EPYC 9V74、Rust 1.100.0、Native AST API）では、jbotci と
gencmu の Rust 実装を同一ホスト・同一入力で比較しました。各ケースは3プロセス×40標本、
初期化・入出力・直列化を除いた個別解析時間の中央値（p50）です。

| ケース | lojban_peg_rs | jbotci | gencmu |
|---|---:|---:|---:|
| 単純文 | 1.833 µs | 8.119 ms | 12.228 ms |
| 関係節 | 2.624 µs | 9.275 ms | 19.229 ms |
| 抽象節 | 2.684 µs | 10.386 ms | 18.909 ms |
| 接続表現 | 1.623 µs | 7.696 ms | 12.910 ms |
| 8文連結 | 13.100 µs | 34.971 ms | 86.230 ms |

22入力中、作業上の正例で全3実装が全反復に受理した10ケースのみを速度比較対象としました。
32文・128文連結などでは外部実装にタイムアウト、深い入れ子では本実装に上限到達があり、
異なる文法・構文木・診断処理を含むため等価な処理や一般的な優越性を保証しません。
パイロット結果であり、独立査読・全283ケース比較は未完了です。既存の内部回帰測定とは別です。
[全結果・生データ・再現手順](benchmarks/external-parsers.md) / [測定CI](https://github.com/xmeta/lojban_peg_rs/actions/runs/52506711098)。
2026-12-09 の初回より本実装の AST 解析が遅いのは、主に AST 作業量の指数的な増加を止めた変更（#129）の影響です。

内部の回帰測定は別に、固定コーパスの Native/Wasm・通常/AST を継続して測ります
（[benchmarks/regression.md](benchmarks/regression.md)、#51）。時間では CI を落としません。

## 設計と変更点

- 2,048 × 16バイトの固定32 KiBダイレクトマップ・メモ化キャッシュ。キャッシュ容量は定数ですが、実行時間の線形性やL1常駐を保証するものではありません。
- 評価に手間がかかった結果だけを残す、固定256枠（4 KiB）の表。長い文で、入れ子の段ごとに評価をやり直すのを防ぎます。
- 128 KiB固定ASTバッファ。失敗した探索経路は記録長・容量超過フラグを両方復元し、容量超過時に不完全なASTを公開しません。
- ZOI引用の区切り語は入力スライスとして比較し、256バイト制限・共有可変区切り状態を廃止しました。
- SA/SI/SUの枝刈りには、生成済み字句規則による事前探索を用います。探索中のリソース上限に達した候補は保守的に保持します。
- 再帰循環に上限（既定128ガード通過）を設定し、段落列の直接末尾再帰と SI の範囲の探索を反復化しました。入れ子のAST形式は維持します。再帰上限はスタックサイズの保証ではありません。
- パーサー本体の解析中にはヒープ確保を行いません。CLI・呼び出し側の入力管理には割り当てがあり得ます。固定キャッシュ以外にもAST・状態・呼び出しスタックを使用します。

### v1.1.0 の変更点

- AST の規則 ID を規則名に変換する公開APIを追加しました（`AST_RULE_NAMES`, `ast_rule_name`, `ast_rule_id`, `AstEvent`, `LojbanParser::ast_events`）。ID は生成器の割り当て（AST を記録する187規則の名前の ASCII 順）をそのまま使い、既存の AST 形式・ID は変更しません。生成済みコード中の全 ID リテラルと表の一致をテストで検査します。
- CLI に `--ast` を追加しました。受理時に構文木を規則名・バイト範囲・原文付きで出力します。
- Wasm に `ast_rule_count`, `ast_rule_name_ptr`, `ast_rule_name_len` を追加し、Webデモで「構文木を表示」を選ぶと構文木を表示します。
- 多機能プレイグラウンド `web/playground.html` と単一ファイル版生成スクリプト `scripts/build_playground.py` を追加しました。旧 ABI の Wasm を埋め込んだ版で起きていた深い入れ子でのフリーズは、再帰上限付きの現行ビルドでは発生しません。
- `cargo test` 時の出力ファイル名衝突警告（cargo#6313）を解消するため、release プロファイルの `panic = "abort"` を外しました。Wasm 出力は同一です。CI に `cargo fmt --check` と clippy（native・Wasm）を追加しました。

### v1.0.2 の修正

- `lujvo`, `gismu`, `fuhivla`, `CMEVLA`, `any_word`, `zoi_open`, `zoi_word`, `zoi_close` は不可分のASTリーフになりました。内部認識ではASTを停止し、成功時に元の規則IDで開始・終了の2イベントを記録します。メモ化キャッシュのヒットでも同じイベントが生成されます。
- `ZO_clause` と `erasable_clause` の `ZO` 直後は `initial_spaces?` とし、ためらい音 `y` を引用対象の前から読み飛ばしません。`any_word` に休止で終わる `y+` の明示的な代替を追加しました。
- ASTのイベント形式・規則ID・Wasm ABIは変更しません。ただし、上記8規則の子ノードはなくなります。`any_word` および `zoi_*` の範囲は既存規則の消費範囲（後続の休止・空白等を含むことがあります）であり、語そのものの厳密な形態素分解ではありません。

## CI（GitHub-hosted runner）

リポジトリの公開に伴い、GitHub Actions の Parser tests と Publish playground は
GitHub-hosted の `ubuntu-24.04` で実行する（旧 WSL ランナーと同じ OS。`ubuntu-latest` は 26.04 で、Playwright 1.51.0 が未対応）。公開リポジトリでは計算時間枠を消費しない。
特定の PC や WSL の稼働状態に依存しない。

- Chromium は Playwright 1.51.0 の `playwright install --with-deps chromium` で、OS 依存関係と一緒に導入する。
- フォーク由来の PR も、読み取り専用トークンと隔離された hosted runner でテストする。シークレットは渡らない。
- 差分監査とパッケージの試験には Git 履歴全体が必要なので、checkout で `fetch-depth: 0` を指定する。
- 旧 `lojban-peg-ci` セルフホストランナーは使わない。公開リポジトリでは任意コード実行の経路になるため、
  Settings → Actions → Runners から登録を解除してよい。

このリポジトリの Parser tests は Actions から手動実行もできる。
Publish playground の公開は従来通り main への push または main の手動実行に限り、
ビルド・ブラウザ検証成功後に既存の公開先限定トークンを使用する。

## ビルド・テスト

開発の手順は [CONTRIBUTING.md](CONTRIBUTING.md)、構成は [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) にあります。

```bash
cargo test --release --locked
cargo run --release -- --bench
cargo run --release -- "mi klama le zarci"
cargo run --release -- "klama" gismu
cargo run --release -- --ast "mi klama le zarci"
cargo run --release -- --json "mi klama le zarci"  # 1行のJSON（docs/PUBLIC_CONTRACT.md）
printf 'mi klama le zarci\nmi dlama\n' | cargo run --release -- --stdin
printf 'klama\nmi\n' | cargo run --release -- --stdin gismu
```

既存の283入力ケース、108,394バイトの400段落テスト、既存の回帰テストを維持しています。ライブラリ単体テスト（プロパティベーステストと不変条件・規則契約テストを含む）、統合テスト、CLIテスト、Wasm ABIテストを収録しています。

CLI単文モードの終了コードは受理=0、文法拒否=1、引数・リソースエラー=2です。`--ast`・`--json` で構文木が固定AST容量を超えた場合も 2 です。標準入力モードは行ごとに `OK` / `FAIL` / `LIMIT` を返します。先頭に `--work-budget N` を付けると作業予算を設定でき、予算切れはリソースエラー（終了コード 2、`--stdin` では `LIMIT`）になります（[docs/RESOURCES.md](docs/RESOURCES.md)）。`--stdin [rule]` で開始規則を指定できます。文法拒否とリソース制限を区別してください。

## ライブラリAPI

```rust
use lojban_peg_rs::{LojbanParser, StartRule};
let mut parser = Box::new(LojbanParser::new());
let input = "mi klama";
let end = parser.parse(input, StartRule::LojbanText);
assert_eq!(parser.limit_error(), None);
assert_eq!(end, input.len() as i32);
let end = parser.parse_bytes_ast(input.as_bytes(), StartRule::LojbanText);
assert_eq!(end, input.len() as i32);
assert!(!parser.ast_truncated());
let events = parser.ast_slice();
assert!(!events.is_empty());
// 規則名付きで復号する
let root = parser.ast_events().next().unwrap();
assert_eq!(root.rule_name(), Some("text"));
assert!(!root.is_exit);
assert_eq!(lojban_peg_rs::ast_rule_id("gismu"), Some(137));
```

結果を型で区別するには `parse_outcome`・`parse_ast_outcome` を使います（未リリース。v1.1.0 にはありません）。

```rust
use lojban_peg_rs::{Ast, LojbanParser, Outcome, StartRule};
let mut parser = Box::new(LojbanParser::new());
match parser.parse_ast_outcome("mi klama", StartRule::LojbanText) {
    Outcome::Accepted { ast: Ast::Events(events) } => println!("受理: {} イベント", events.len()),
    Outcome::Accepted { ast: Ast::Truncated } => println!("受理。構文木は固定容量を超えた"),
    Outcome::Partial { end, .. } => println!("先頭の {end} バイトだけ受理"),
    Outcome::Rejected => println!("文法上受理されない"),
    Outcome::ResourceLimit(limit) => println!("資源の上限（受理・拒否は不明）: {limit:?}"),
}
```

- `parse` / `parse_bytes` / `parse_bytes_ast` は消費したバイト位置を返し、失敗時は -1 です。部分一致が許される開始規則もあるため、完全一致は `end >= 0 && end as usize == input.len()` で確認してください。
- `limit_error()` が `Some` の場合は文法拒否ではなくリソース制限です。`set_recursion_limit()` は十分なスタックを確保した呼び出し側でのみ変更してください。深い入力では正しい文でも制限に達し得ます。
- `max_pos()` は投機的な規則を含む最遠成功位置であり、厳密なエラー箇所とは限りません。拒否の原因と位置は `diagnose()`（CLI は `--diagnose`）で調べます（[docs/DIAGNOSTICS.md](docs/DIAGNOSTICS.md)）。
- ASTは `(rule_id << 1 | exit_bit, byte_position)` の `u32` ペア列です。`exit_bit=0` が開始、`1` が終了です。`ast_events()` は同じ列を `AstEvent` として返し、`ast_rule_name(id)` で規則名（0〜186）を得られます。大文字の selma'o 名（`KOhA` など）は該当 cmavo 語のリーフです。`ast_truncated()` が真なら構文解析自体は成功していても `ast_slice()` は空です。次の解析で状態はリセットされます。
- イベント列、JSON 出力、Wasm ABI の仕様と互換性の方針は [docs/PUBLIC_CONTRACT.md](docs/PUBLIC_CONTRACT.md) にあります。
- 他のプログラムから語形の検証に使うときの約束は [docs/INTEGRATION.md](docs/INTEGRATION.md) にあります。

## WebAssembly (`wasm32-unknown-unknown`)

```bash
rustup target add wasm32-unknown-unknown
# CLIを含めずno_stdライブラリだけをビルド
cargo build --release --lib --target wasm32-unknown-unknown --locked
node scripts/test_wasm.mjs
cargo build --profile wasm-size --lib --target wasm32-unknown-unknown --locked
node scripts/test_wasm.mjs target/wasm32-unknown-unknown/wasm-size/lojban_peg_rs.wasm
# Native・CLI と同じ共通コーパスで照合（docs/CONFORMANCE.md）
node scripts/test_conformance_wasm.mjs
node scripts/test_conformance_wasm.mjs target/wasm32-unknown-unknown/wasm-size/lojban_peg_rs.wasm
python3 -m http.server 8000
# http://localhost:8000/web/index.html
# http://localhost:8000/web/playground.html
```

`web/playground.html` は AST・カッコ構造・形態素分解・JSON・一括検証を備えた多機能プレイグラウンドです。外部通信は行いません（CSS は Tailwind 3.4.17 で生成した `web/playground.css`。HTML のクラスを変えたら `npx tailwindcss@3.4.17 --content web/playground.html -o web/playground.css --minify` で再生成）。HTTP 経由ではビルド済みの `target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm` を読み込み、規則名は Wasm の `ast_rule_name_*` から取得します。`parse_error()` によりリソース上限（再帰上限・入力上限・AST容量超過）を文法エラーと区別して表示します。サーバ不要の単一ファイル版（Wasm と CSS を埋め込み、オフラインで動作）は次で生成します（`--wasm` で wasm-size ビルドも指定可）。

```bash
cargo build --release --lib --target wasm32-unknown-unknown --locked
python3 scripts/build_playground.py
# target/playground/lojban_peg_playground.html をブラウザで直接開く
```

プレイグラウンドの解析（エディタ・一括検証・ベンチマーク）は Web Worker で実行し、UI スレッドを止めません。Worker 本体は `web/index.html` と共通の `web/parser-worker.js` です（`op` 付きメッセージがプレイグラウンド用）。単一ファイル版はこのファイルを埋め込み、Blob Worker として起動します。Wasm はページで一度だけコンパイルし、Worker に渡します。

- エディタ用と一括検証・ベンチマーク用で Worker を分けています。入力を続けても一括検証は中断されません。
- 新しい入力は実行中の解析を取り消します（同期実行中の Wasm は止められないため、Worker を terminate して次の要求で作り直します）。古い応答は破棄します。
- 時間上限はエディタ10秒、一括検証・ベンチマーク30秒です。超えると Worker を破棄し、`TIMEOUT` として文法エラーと区別して表示します。一括検証とベンチマークはボタンで中止できます。

### GitHub Pages（公開専用リポジトリ）

公開先: [Playground](https://xmeta.github.io/lojban-playground/)（[/web/playground.html](https://xmeta.github.io/lojban-playground/web/playground.html) も同じ内容）。

Playground は専用の公開リポジトリ `xmeta/lojban-playground` から配信する（この開発リポジトリも公開している）。公開先の Settings → Pages → Source を **Deploy from a branch**、Branch を **main /docs** に設定する。

初回のみ、GitHub の fine-grained personal access token を発行する（対象は `xmeta/lojban-playground` のみ、Contents: Read and write、その他は既定の最小権限）。この開発リポジトリの Settings → Secrets and variables → Actions に `PLAYGROUND_PUBLISH_TOKEN` として保存する。トークンを公開リポジトリやソースに記載しない。

main への push または Actions の **Publish playground** の main での手動実行により、release Wasm の ABI テスト、既存の Chromium Playground テストを実行し、合格した自己完結 HTML のみを公開先の `docs/index.html` と `docs/web/playground.html` に転送する。PR ではビルド・テストのみ行い、公開用トークンは使用しない。公開側の Pages は更新コミットから配信される。Rust ソース・Git 履歴・文法ファイル・認証情報は転送しない。公開 Wasm は解析・逆コンパイル可能であることに注意する。ローカル版およびオフライン版の手順は従来どおり。

既存のWasmエクスポート `input_ptr`, `input_cap`, `memo_bytes`, `max_pos`, `ast_ptr`, `ast_len`, `ast_truncated`, `parse`, `parse_ast` を維持しました。新しい `parse_error()` は 0=なし、1=入力長不正、2=再帰上限、3=不明な開始規則、4=作業予算切れを返します。`set_work_budget(u64)`（0 は無制限、既定）と `work_used()` で作業予算を扱えます。予算を設定しない限り 4 は返りません。`set_mode(0|1)` で文法のモード（0=peg（既定）、1=camxes（開発中））を選べます（不明な値では何も変えずに 0 を返します）。`ast_rule_count()`・`ast_rule_name_ptr(id)`・`ast_rule_name_len(id)` で規則名（ASCII）を読めます（範囲外の ID では 0 / -1）。文法拒否は `parse_error()==0` かつ解析結果が不一致です。`ast_len` の単位は `u32` 要素数、`input_cap` と位置の単位はバイトです。

入力コピー前に必ず `input_cap()`（256 KiB）を確認してください。Wasm側は単一インスタンス・同期呼び出しを前提とし、解析中の入力書き換えや並行実行は非対応です。

## ライセンスと出典

本リポジトリ独自のコードは [MIT License](LICENSE)（権利者表記: the lojban_peg_rs contributors）。`grammar/lojban.peg` とそこから生成した構文解析コードは [ilmentufa](https://github.com/lojban/ilmentufa) の `camxes.peg`（MIT、Copyright (c) 2013, 2014 Masato Hagiwara / (c) 2014 lagleki, ilmen, and other contributors）からの派生物である。`grammar/camxes.peg` は同じ `camxes.peg` の変更なしの写しである。確認したrevision・blob・通知全文を [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) に記録する。CLI配布アーカイブとリリースのWasm資産には `LICENSE` と `THIRD_PARTY_NOTICES.md` を同梱し、Playgroundは画面下部に同じ通知を表示する。CLLは挙動・診断の参照先であり本文は複製していない。

## 検証状況と保守上の注意

詳細は `VALIDATION.md` を参照してください。上流 camxes との文法差と外部コーパスでの適合性は [docs/EXTERNAL_CORPUS.md](docs/EXTERNAL_CORPUS.md) にまとめています。提供ZIPに元のコード生成器は含まれていないため、今回の修正は生成済み `src/lib.rs` に適用しています。v1.0.2 では `grammar/lojban.peg` も修正しました。将来の再生成時には、変更を生成器へ移植して回帰試験を実施してください。


## 最適化の回帰監査

- 長い母音・`y` の連続列には、固定容量の suffix-DP チェックポイント（データ配列 1,280 バイト＋管理情報）を使用します。通常の短い列は従来の DP を使用し、連続する `y` は直接判定します。解析ごとにキャッシュを無効化します。
- 長い連続列は局所索引から始め、累積局所構築長が入力長の半分以上に達した後の別runの長いsuffix問い合わせで、一度だけ全入力索引へ昇格します。短いsuffixは昇格を誘発せず、昇格後のブロックミスでも短いsuffixには旧DPを優先します。Wasm上限内では昇格後の長いsuffix再計算は最大256位置＋32位置のprobeです。巨大native入力ではブロック幅が広がります。パーサー全体の線形時間を保証するものではありません。
- 再帰上限は実際のガード通過深さを制限するものです。AST記録の有無によってメモ化の利用が異なるため、深い入力ではリソース上限への到達状況が異なり得ます。両モードでリソース上限に達しない場合には解析結果が一致することを検証します。
- Webデモは専用Web Worker内でWasmを実行し、150msのデバウンス、10秒のタイムアウト、古い応答の破棄を行います。タイムアウト後は次の入力時に新しいWorkerを起動します。

開発用差分検証（Python 3、Rust、旧コミットを含むGit履歴が必要。本番ライブラリに依存クレートを追加しません）:

```bash
python3 scripts/differential_audit.py --mode legacy
python3 scripts/differential_audit.py --mode unpruned
node scripts/test_worker.mjs
```

旧コミットとの比較は回帰検出用であり、PEG文法への完全な準拠を証明するものではありません。旧コミット以後に意図して変えた文法による差は、査読済みの台帳 `tests/corpus/legacy_grammar_changes.tsv`（Issue、入力の16進表記、旧・現の判定、出力全体のハッシュ、読める形の入力）に載せたものだけを、独立PEGインタプリタとの一致を確かめたうえで除きます。台帳は全7開始規則の差を載せられます（#81 で語の開始規則に広げました）。台帳にない差、判定・上限・ASTのどれかが台帳と違う差、台帳にあるのに差がなくなった入力は失敗します（負の対照は `--self-test`。台帳が `--record-ledger` の書く形と1バイトでも違う場合も失敗します）。台帳の誤りだけで失敗するときは、その誤りだけを表示します。台帳の行は差を生む変更と同じPRで `--record-ledger '#番号'` により追加し、査読を受けます。`--mode gate-limits`（ゲートの導入前のコミットと8つの再帰上限で比べる）の入力も台帳の比較に含めます。gate-limits で導入前と違う結果は、次の2つの場合だけ認め、そのうえで同じ入力・上限でゲートを開いた現行版と一致することを確かめます（ゲートを開いた版が再帰上限で止まる場合を除く）。1つは入力の変化が台帳にある場合、もう1つは導入前の版だけが再帰上限で止まった場合です。導入前と同じ結果も含めた全件を、ゲートを開いた現行版と比べます（INV-11。開いた版だけが再帰上限で止まる場合は R-5 として認めます。負の対照は `--self-test`）。枝刈り無効版は一時コピーでゲートを開いた同じ実装です。Trieや音韻規則自体は無効化しません。比較対象は通常解析とAST解析の消費位置、リソース制限、ASTイベント全体です。Web Workerの回帰テストは実WasmとNode上のUIスケジューラ模擬環境を利用します。


### PR #9 レビュー後の追加検証

- `public_vowel_run_work_is_bounded` と `scripts/test_vy_work.mjs` は 1/4/16/64/256 KiB、純粋 y と混在2種、CMAVO/lojban_text、通常/AST を組み合わせる（各60解析）。計測量は y 判定呼出し、キャッシュ問い合わせ、連続列の走査位置および DP 遷移の作業単位であり、パーサー全体の実行命令数ではありません。単一列に対し `work <= 1024*n+4096` と再構築回数1以下を検査します。複数列の往復は後述の専用テストで検証します。
- 本番ビルドは計測フィールド・Wasm 診断エクスポートを含みません。Wasm 計測は `--features audit-work --target-dir target/audit-work` の別ビルドで実施します。実時間比較は `cargo run --release --example vy_bench` を使用し、CI の合否に時間閾値を用いません。
- 差分コーパスは元の597語・乱択ケースを保持し、GOhAのgismu例外5語、大小文字・カンマ・hの変形積、全7開始規則、複数行・タブ・NUL・非UTF-8バイト・複雑な文を追加。通信は入力バイト列の16進表現です。
- 再帰テストは浅い引用の全消費、深い引用の制限超過、両モードの成功/超過数、ASTルート範囲、失敗後のAST再利用を検査します。
- Chromium統合試験は実HTTPサーバ・Wasm・Workerを使い、バッファ転送、イベントループ応答、キャンセル、10秒のwatchdog、HTTP 503からの復旧を検査します。意図的な無限ループ・HTTP 503はテストサーバだけで注入し、本番コードに追加しません。既存Node試験も維持します。

```bash
cargo run --release --example vy_bench
cargo build --release --lib --target wasm32-unknown-unknown --features audit-work --target-dir target/audit-work
node scripts/test_vy_work.mjs
python3 -m pip install playwright==1.51.0
python3 -m playwright install --with-deps chromium
python3 scripts/test_browser.py
```

Playwright は開発・CI専用依存です。通常のRustライブラリは引き続き外部クレートなしでビルドできます。


### PR #9 再レビュー後の作業量検証

作業量は旧DPの前方走査・後方DP、キャッシュの探索・構築・再計算の実際のループ反復で加算します。旧DPにも同じパーサーの計測コンテキストを必須引数として渡します（参照用テストは独立したコンテキストを使用）。診断無効時はカウンターを持たず、加算はインラインの空操作です。

- 4096バイトの旧DP全suffix再走査を負の対照とし、実反復数 n(n+1) と公開APIの予算超過を確認。
- 1/4/16/64/256 KiB × 3パターンでキャッシュの全位置を往復し、単一runの構築1回と作業量 6n+32 以下を検証。
- 同じrun内の離れた2ブロックを2048回交互に参照し、問い合わせ1回あたり257作業単位と再構築なしを確認。
- Rustテスト・診断WasmのCIステップに5分、ジョブ全体に20分のタイムアウトを設定。時間は正当性や計算量の測定値ではなく停止時の安全網です。

公開APIのテストは全suffixへの到達を保証しないため、上記キャッシュ単体の負荷試験と併用します。複数run間の往復は以下の昇格方式で対処します。巨大native入力の厳密な線形保証は引き続き #3 の残課題です。


### 複数の長い母音列の索引化（#3）

固定容量の1024チェックポイント＋256バイトの展開ブロックは変更しません。累積局所構築長を L とし、L >= ceil(n/2) に達した後の局所索引外の長いsuffix問い合わせで全入力索引に昇格します。局所構築の走査・DPは長さ r に対し 2r-1 作業単位なので、これは全体構築 n に相当する近似的な費用基準です。短いsuffixは最大32位置のprobe後に旧DPを使い、昇格後もブロックミス時に同じ判定をします。区切りバイトではDP状態をゼロに戻すため、各列を独立に計算した結果を保存できます。

入力長 n、DPキャッシュ問い合わせ数 q とすると、昇格前の累積局所構築長は ceil(n/2)+n 未満（閾値を超える最後の局所構築も長さn以下）、全入力構築は最大1回。従って構築総作業は4n以下（整数の丸めを含む）。Wasm上限内では各展開の遷移数は最大256、nativeでは最大 stride=max(256, ceil(n/1024))。問い合わせ1回あたり最大 stride+33 または短いsuffixの最大94作業単位であり、対象DP作業の上界は O(n+q*stride) です。これは文法全体の計算量や上限超過native入力の線形性を保証しません。データ配列1280バイト、管理情報に昇格フラグ・累積長を追加し、解析中のヒープ確保はありません。

CIでは2/8/128列、区切り文字・生バイト、全位置比較、遠距離ランダムアクセス、1MiB超native、入力再利用、巨大入力内の単一列、疎な複数列の低頻度/高頻度参照、昇格後の短いsuffixを検査します。公開解析の通常/AST/Wasmで全消費と昇格を確認する共通入力コーパスを追加し、pre-PR mainとの消費位置・制限・AST全体の差分も検査します。実時間比較は以下の開発用スクリプトで、同一ランナーで旧mainと現在のキャッシュを比較します。時間を合否には使用しません。

```bash
python3 scripts/bench_vy_cache.py
```

昇格閾値は固定メモリの性能上の選択です。疎な列を少数参照する場合は以前の局所構築と同等の作業量を維持し、高頻度再訪では追加局所構築を許容してから昇格します。密な列を一方向に訪れるだけの入力では昇格の費用が余計になる場合があります。実時間の優劣は負荷・ハードウェアに依存し、CIの測定は単一ランナーの参考値です。

CIでは pre-PR main のNative参照結果（全ASTイベント含む）をJSONスナップショットとして診断Wasmに渡し、同じ共通入力の全結果を直接照合します。診断機能は本番Wasm ABIに追加されません。


## PEGからの再生成と独立検証（#5 / #6）

文法の宣言は `grammar/lojban.peg` を規範とし、最適化実装は段階的に再生成可能にする。第一段階では121 selma'o・597語のTrieを `scripts/generate_selmao.py` から生成する。GOhAのgismu例外5語は専用実装の契約として明示検査する。生成物は `src/selmao_generated.rs`。数値IDとTrieノード配置は `grammar/selmao_layout.json` に固定（語彙の所属はPEGから導出）。初回移行では旧配列の内容とノード番号を保持し、ランタイムの認識ロジックを変更しない。

```bash
python3 scripts/generate_selmao.py --check
python3 scripts/generate_selmao.py
# 語彙変更でprefix集合が変わる場合のみ、配置移行を明示
python3 scripts/generate_selmao.py --refresh-layout
python3 scripts/test_peg_oracle.py
python3 scripts/audit_selmao_peg.py --report /tmp/selmao-peg-report.json
```

文全体の受理判定も独立PEG参照器と比較します。PEGから抽出したcmavoと固定のbrivla・cmevlaで、シード固定のランダム単語列、構文テンプレート（SA/SI/SU、ZEI、BU、LU…LI'U、ZO、BAhE、ZOhUなど）、ZOI・LA'O引用（閉じ語・区切り語の大小文字・`h`/`'`・カンマ挿入の変形、区切り語と異なる閉じ語を含む）を作ります。参照器はZOIの状態付き注釈を、明示的に有効にした状態付き評価（`stateful=True`）で評価します。`lojban_text` について、Rustの通常解析・AST解析の結果と制限エラーの有無を参照器と照合します。さらに参照器が受理した全ケースで、ASTイベント列（規則IDと位置）を完全一致で照合します。参照器は `AstParser` で、公開表 `src/ast_names.rs` の187規則が成功するたびに節を作り、文法の `# AST atomic rules:` コメントの8規則と selma'o 字句規則は子のない葉とします。先読みの中と PUSH/POP-EQ の本体の中では記録せず、失敗した選択肢の節は捨てます。受理・拒否が既知の固定例（62件、構文ごとの網羅ではない）も毎回含め、参照器の判定が期待どおりかを検査するため、シードやテンプレートを変えても検査の構成が崩れません。`--self-test` は負の対照で、参照器の `CU_clause` を常に失敗させた場合、`zoi_close` の POP-EQ（閉じ語の一致検査）を外した場合、`sumti` をAST記録の対象から外した場合、`lujvo` を葉でなくした場合のそれぞれで差分が検出されることを確認します。標本検査であり、全入力での等価性の証明ではありません。

```bash
python3 scripts/audit_text_peg.py                 # 既定6,000件
python3 scripts/audit_text_peg.py --cases 25000 --seed 1
python3 scripts/audit_text_peg.py --self-test
```

音韻・語境界の規則関数（`nucleus`・`glide`・二重母音・`y`・音節・`onset`・`coda`・`stress`・`cmavo_form`・CVV rafsi・`cmevla`・`pause`・`post_word` など41規則）は、手書きの高速経路やDPを含むため、独立PEG参照器とも直接比較します（#104）。無視指定のテスト `phonology_rule_dump`（`src/phonology_oracle_tests.rs`）が各規則を全位置で単独に呼び、`scripts/audit_phonology_peg.py` が同じ規則・位置の終了位置を参照器と照合します。入力は7種の小さな字母（母音と `y`、大文字・`'`・`h`・カンマ、子音、空白、有声・無声子音と禁止三重子音、母音列の中のコンマ、子音の対の中のコンマ）上の長さ上限までの全文字列（129,716件）で、この有界な範囲では全数検査です。母音列が32バイト以上のときの索引付きキャッシュは対象外で、`prop_vowel_run_cache_matches_dp` が検査します。`--self-test` は、参照器側の文法への7種の変異（`glide` の `&nucleus`、`falling_diphthong` の `!nucleus`、`y` の先読み、`i` と `t` の `comma*`、`initial_pair` の `k l`、`forbidden_triple` の `n d z` を外す）と、Rust の高速経路への4種の変異（母音列DPの `vowel` の `!nucleus`、子音判定の `ndz`、母音列DPがコンマで状態を保つこと、子音の対がコンマを読み飛ばすこと。クレートの複製を `target/phonology-mutants` で別にビルドする）のそれぞれで差分が検出されることを確かめます。

```bash
python3 scripts/audit_phonology_peg.py
python3 scripts/audit_phonology_peg.py --self-test
```

独立参照器はPEG式を直接解釈し、正確な規則メモ化・順序付き選択・先読み・貪欲反復を使用する。RustのTrie・音韻最適化・FIRSTマスクを流用しない。全479規則の読み込みと参照解決を検査する。実行対象は、121 selma'oの字句規則と依存する形態論・音韻論、および `scripts/audit_text_peg.py` による文全体（`lojban_text`）の標本比較。状態付きZOI注釈は、既定では実行時に明示的に未対応（`Unsupported`）とし、純粋PEGへの暗黙の変換はしない。`parser(value, stateful=True)` を指定したときだけ注釈を評価する。PUSHは本体の連接の先頭要素（`lojban_word`）が消費した区間を積み、POP-EQは先頭要素の区間がスタックの先頭と正規化後（カンマ除去・小文字化・`h`を`'`とみなす）に等しいときだけ成功して取り除き、PEEK-DIFFは本体の意味だけを評価する。スタックは不変のタプルとして評価に受け渡し、メモ化のキーに含め、順序付き選択・先読みで元に戻す。左再帰の検出はスタックによらず（規則, 位置）で行うので、幅0の PUSH でスタックが伸び続ける再帰も `Unsupported` になる。リソース制限・左再帰・空反復も文法拒否と区別する。

各入力に対し成功する全selma'o規則と消費位置を比較する。文法はクラス間の全順序を定義していないため複数成功を曖昧性として報告する。旧版もTrieを使用するのでPEGオラクルではない。旧版・移行直前main・現行版・PEGの4者比較で既存不一致と新規変更を区別し、最小の観測反例と差異全件JSONを出力する（観測コーパス内最小であり数学的最小ではない）。初回監査32,963件で旧版からの共通不一致7件を検出した（#17）。同一クラスの長い綴りが一致した後に境界で失敗するとき、PEGでは短い綴りへ戻らない。現文法の同一クラス厳密接頭辞43組がすべて長い綴り先行であることを生成器で検査し、Trieで同一クラスの短候補への再試行を禁止する。独立監査は全ケースでPEGとの一致を必須とする。移行前との差はPEGに一致する修正に限定する。

今後は文字クラス・音韻テーブル、保守的FIRST集合、汎用PEG→Rust AOTコード生成、手書き最適化の同値検証、AST/リソース境界・ZOI拡張の順に移行する。全パーサーの生成・同値性証明は未完了。通常Rust/Wasmには開発用Python依存・実行時文法解釈を導入しない。

再帰を含む AOT 生成（#40）は `python3 scripts/generate_peg_aot.py --recursive --out FILE` で行う（開発用、本番には未接続）。対象は状態なしの閉包で、`analyze_peg_recursion.py` が「どの循環も入力を消費する」「空になり得る反復がない」と確かめたものだけを生成する。ZOI の注釈は、下に書く範囲の形に限って生成し、それ以外の使い方は生成時に拒否する。生成コードは、呼び出し側が渡す固定長のメモ表（メモ化規則数 ×（入力長＋1）個の `u32`）で規則をメモ化する。反復も再帰も下に持たない規則は手間が入力長によらないので、メモ表を使わずに直接評価する。そのためメモ化した規則の評価回数は入力長に比例する（実行時間の比例は保証しない。VALIDATION.md 参照）。ネストの深さ・作業量（メモ化した規則の評価回数。#45 の作業予算とは単位が違う）・メモ表の容量を検査し、超えたら判定を返さずに `Stop` で止める（fail closed）。母音や `y` の連続ではネストが 1 バイトあたり約 2 段深くなる。既定の深さ上限 `DEFAULT_MAX_DEPTH` は 2048 で、測った入力では Native のスタック 200 KiB、Wasm では Node 既定の呼び出しスタックに約 2.3 倍の余裕を残して動いた。`python3 scripts/test_peg_aot_recursive.py` は、音韻の閉包と語の開始規則（`gismu`・`lujvo`・`fuhivla`・`cmevla`・`cmavo`・`any_word`）の計 13 個を対象に、生成コードを Native と Wasm で動かす。独立参照器と比べる項目は、判定・消費位置、制限の正確さ（実際に使った深さ・作業量なら同じ判定、1 少なければその制限で停止）、メモ容量の不足、長い入力の fail closed である。メモ表の大きさは桁あふれを検査し（32 ビットの Wasm を含む）、`Ctx` は入口ごとに計数を戻すので使い回せる。生成コードへの 7 種の変異を検出することも毎回確かめる。本番の開始規則との比較（判定・速度・スタック・Wasm サイズ）は `python3 scripts/compare_peg_aot_production.py [--bench] [--stack] [--size]` で行い、結果は VALIDATION.md に記録した。ZOI の注釈は、本番と同じく区切り語を引数で渡す形（`zoi_open zoi_word* zoi_close` のような、1 つの連接の中で閉じる範囲）だけに対応する（#41）。これで `lojban_text` 全体を生成できる。区切り語に依存する規則（`zoi_word`・`zoi_close`）は (規則, 位置) でメモ化できないので、呼ぶたびに深さを検査して作業量に数える。そのため ZOI を含む閉包では、上の「評価回数は入力長に比例する」は成り立たない。閉じない引用が続くと、作業量は引用の数の 2 乗で増える（VALIDATION.md 参照）。区切り語の値が参照器の状態（スタック）とずれうる形、たとえば範囲を閉じる POP-EQ が直接の要素として 1 つでない形、閉じた後で区切り語を使う形、先読みの中で POP-EQ の後ろが続く形、範囲の中でさらに PUSH する形は、生成時に拒否する。`python3 scripts/test_peg_aot_zoi.py` が、生成した `lojban_text` を状態付きの独立参照器と本番の `LojbanText` と比べる。`render_recursive(..., ast=(ids, atomic))` は、本番と同じ並びの AST イベントを呼び出し側のバッファに書く `parse_ast_N` も出力する（#41 第2単位）。AST は、認識が見つけた一致の経路だけを 2 回目の走査でたどって記録するので、失敗した選択肢の記録を巻き戻す必要がない。バッファに収まらないときは、本番と同じく判定を保ったままイベントを空にして `truncated()` を返す。`python3 scripts/test_peg_aot_ast.py` が、イベントを独立参照器の `AstParser` と本番の `LojbanText` と比べる。第3単位では、本番の 7 つの開始規則（`lojban_text` と語の 6 規則）を 1 つの閉包として生成し、`compare_peg_aot_production.py` で本番と判定・速度・スタック・サイズを比べる。生成器の出力は `scripts/peg_aot_lock.json` に SHA-256 と行数で固定し、`python3 scripts/check_peg_aot_drift.py` が空のディレクトリでの再生成（ハッシュ順の違う 2 回）とロックとの一致を CI で確かめる。文法か生成器を変えて生成コードが変わったら、差分を確かめてから `--update` でロックを更新する。


### 規則・分岐カバレッジ台帳（#42）

`scripts/rule_coverage.py` は、`audit_text_peg.py`（`lojban_text`、6,000件＋固定例）と `audit_arbitrary_peg.py`（全7開始規則、3,000件）の既定コーパスを独立PEGインタプリタで評価し、479規則（AST規則187を含む）の成功・失敗回数と、順序付き選択の各選択肢・`?` の採否（子が0バイトで成功した場合も採用）・`* +` の採否・`& !` の述語自体の成否を `grammar/rule_coverage.json` に記録する。Rustの結果との一致は同じコーパスで両監査が検査する。到達しない規則、成功しない規則、構造上は失敗しうるのに失敗しない規則は、`grammar/rule_coverage_notes.json` に理由がなければ `--check` が失敗し、該当しなくなった注記も失敗する。`--self-test` は小さな固定文法で各分岐種別の計数を直接検査し（入力を固定した単一要因の変異を含む）、注記の削除が検出されることを確かめる。

初回測定では明示的な終端子（`be'o` `fe'u` `ge'u` `ke'e` `ku'e` `lo'o` `me'u` `nu'u` `se'u` `tu'u` `te'u`）と `foi` `fu'a` `jo'i` `ma'o` `mo'e` `roi` `zi'e` `fe'e`・r/n 連結子などの42規則が一度も成功せず、`te'u` 系4規則は未到達だった。固定例を追加してRustとPEGの一致を確認し、現在は全479規則で成功と失敗の両方（構造上失敗しない28規則は成功）を観測している（`ybu` は `BY_clause` の中では `bu_clause` に隠れるが、#75/#77 で加えた `intro_null` の `!ybu` で成功する。#82 以後 `ybu` の中でだけ使う `BU_clause` も、そこで成功する）。分岐の結果は3,209中3,050を観測している（#81 で各文字の `comma*` が加わり、3,122中2,960から増えた。その後 #81 で rafsi の並びの終わりを上流に合わせて減り、`c_or_v` が母音を 1 文字ずつ読むようになり、`initial_rafsi` に `!fuhivla` が、`onset` に空の形が、#114 で `coda` と `brivla_head` に否定が、#82 で SU の範囲の規則 `su_stop`・`after_su` が加わって増えた）。残りのうち49は構造上起こりえない結果で、台帳では `impossible` として未観測（`missing`）と区別する（子が決して失敗しない `?` `+` `&` `!` と、決して失敗しない選択肢より後の選択肢・全選択肢の失敗。健全だが不完全な判定で、先行する述語などの文脈は使わない。観測された結果をこの判定が除外していれば台帳の生成が失敗する）。残る未観測の分岐結果は、すべて `grammar/rule_coverage_branch_notes.json` に理由がある（110 件）。`context_impossible`（68 件）は同じ規則の先行する述語などの文脈から起こりえないもので、根拠を記す（`sa_clause` の `&K sa_word+` の `+` の不成立と、`ybu` に隠れた `BY_clause` の選択肢、`intro_null` の `y+` の直後の `!nucleus` の不成立、`onset` で `glide` が失敗した後の `!glide` の不成立、#86 で調べた `time`・`space`・`simple_tense_modal`・`operator_1`・`vocative`・`paragraph` の先行する選択肢に隠れた要素。読解による判断で、機械検査ではない）。`unreached`（42 件）は起こりえないとは示せていないが、どの探索でも届かなかったもので、Rust と PEG の一致は間接的にしか検査していない。#86 で手作りの固定例により 193 件から減らした。残りは語形（`lujvo`・`rafsi_string`・`r_hyphen` など）、`sa_clause` の `SA spaces?`、一部の `&post_word` である。注記のない未観測の結果や、観測されるようになった結果の注記は `--check` が失敗させ、`--self-test` は注記の削除と古い注記を検出することを確かめる。これはコーパス上の観測であり、全入力についての証明ではない。

`tests/corpus/rule_coverage_cases.tsv` は、既定コーパスで未観測だった分岐結果に届く入力（受理/拒否の判定付き。現在280件）で、`audit_text_peg.py` が固定例として読み込み、RustとPEGの一致と判定を検査する。`python3 scripts/rule_coverage.py --find-cases 件数 シード` は文法を上から語の列まで無作為に展開した候補（SA消去を含む）を評価し、新しい分岐結果に届くものを貪欲に選ぶ。その後、到達する分岐結果がすべて他の選んだ例で得られる例を除き、同じ形式で出力する（CIでは実行しない）。71件は、TSVを先頭のコメントだけにしてから、シード `20261212` の12万件（68件）、シード `2` の6万件（3件）の順に実行して得た（手順はTSVの先頭に記載）。2巡目で3件しか増えないため、無作為探索はここで止めた。その後、固定例の語を置き換える変異探索（`--mutate`。同じ selma'o の別の語、語末への母音・`'`・`y` の追加、語の削除・重複）と、`free` 修飾や `nai` を語の後に挿入する変異（`--mutate free`）を加え、手順を TSV の先頭に記録した。最後の2回の探索で増えた分岐結果は 12 と 6 だったため、探索はここで止めた。次に、selma'o の語に `'a` を付けて `&post_word` を不成立にする例を手で選んで加えた。最後に #86 で、探索が生成しなかった構文（KE・BO・GIhA の接続や項・数式の中の `free` 修飾、ME・NU・NUhA の tanru 単位、数式の演算子と被演算子、禁止三重子音）の基本文を手で書き、各語境界に `free` 修飾を1つ挿入した候補から、未到達の結果を最も多く加える例を貪欲に選んだ（62件）。

```bash
python3 scripts/rule_coverage.py --check
```

### 音韻テーブルの自動生成（#12）

`scripts/generate_phonology.py` はPEGの文字クラス・子音の分類・禁止子音対・初期子音対から `src/phonology_generated.rs` を生成する。従来の256バイト分類表、32個ずつのu32マスクを同じ値・形式のまま移行した。生の文字所属と子音対の集合を生成し、文脈依存の先読みは引き続き既存の高速Rust規則が担当する。

```bash
python3 scripts/generate_phonology.py
python3 scripts/generate_phonology.py --check
python3 scripts/test_generate_phonology.py
```

独立PEG参照器で全256バイトの分類と、大小文字を含む34×34子音対の2種類の判定を検査する。特殊化の前提（y/h、子音規則、先読み、禁止3連子音等）を破る変更は生成器で拒否する。これは音韻規則全体の等価性を保証するものではない。二重母音・sibilant等の手書き補助関数と文脈依存の最適化は別途移行する。本番のメモリ・ABI・依存関係は変更しない。


### FIRST集合・nullableの生成（#6）

`scripts/generate_first.py` は全479規則のバイトFIRST集合・may-nullableと、54箇所のゲート付きselma'o FIRSTマスクを最小固定点で導出する。順序付き選択は和集合、先読みは消費なし・空成功の可能性ありとして過大近似する。生バイトをトークンに抽象化するときは不明を全分類集合として扱い、安易にOTHERへ縮めない。空成功の可能性がある規則に拒否マスクを生成しない。

```bash
python3 scripts/generate_first.py
python3 scripts/generate_first.py --check --report /tmp/first-report.json
python3 scripts/test_generate_first.py
```

初回生成は既存54マスクのビット値を維持。トークンFIRSTは `pos > last_guard` の下でのみ成立する条件付き解析であり、pre_clause、BRIVLA/CMEVLAの字句排他性、BU/ZEI依存規則等の抽象化前提を `grammar/first_contract.json` に明示する。前提の式やゲート語彙を変更した場合は再レビューを要求する。CIは実際の54ゲートの参照先・条件、生成結果、空成功の負の対照、短い合成PEGの全入力比較を検査し、既存の枝刈り無効版との比較を維持する。ゲートスキャンは全位置の実分類器との比較も行う。この検証は全入力に対する字句排他性・スキャンの証明ではない。バイトFIRST分析は診断用であり、実行時には導入しない。

文法を変更すると、生成器は抽象化前提と分類器が原子として扱う全selma'o規則から参照先を再帰的にたどる。`first_contract.json` の `dependency_rules` と解析済みの式を照合し、到達する規則の増減と状態付き注釈の変更も検出する。通常のコメントや字下げは照合に影響しない。契約は手動で管理し、マスク生成では更新しない。差分が出たら、変更規則が分類器・`last_guard` のスキャン・各抽象化前提に与える影響を確認し、必要なRust側の修正とともに該当する契約項目を更新する。AOT生成器への移行が完了するまでは、この手順でPEGと手書きの高速経路を同期する。


### レビュー対応とゲートの偽陰性修正

PEG前処理では文字クラス内部の `#` と `;` を保存し、クラス外のコメント・規則区切り・対応する状態注釈だけを処理する。生成器と参照器の字句前処理は共有するが、認識評価と最適化は独立している。数値selma'o IDを `scripts/selmao_abi.py` のv1契約と照合し、layout lockのみを変更したID交換は拒否する。意図した互換性変更は契約・数値利用箇所・テストの明示的な移行レビューが必要。

独立字句監査のJSONは集計と差異ケース全件を収録し、一致した全入力の記録は含まない。旧版誤判定から修正された全ケースをJSONから抽出して単独・文中・ZO/LU引用・連結・CMAVO開始規則の公開APIコーパスに追加し、通常/ASTの消費位置とlimit、および枝刈り無効Rustとの全ASTを比較する。これは独立した全構文PEG比較ではない。

#18: SA/SI/SU/BUの直後が母音/hなら不成立とするプリフィルタは `saiy` 等で偽陰性を持つため除去する。36,460入力で全位置の分類器との比較テストを追加し、旧スキャンの失敗をCIで確認した。SA/SI/SU/BUの直後が単一の母音で、その次が文法上の区切り文字（`space_char`）または入力末尾なら、母音位置で `nucleus` が成立して `post_word` が失敗するため、字句プローブを省略できる。`saiy` のように母音列が続く場合は従来のプローブで判定する。
