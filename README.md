# lojban_peg_rs 1.1.0

475規則のロジバンPEG文法（`grammar/lojban.peg`）を事前コンパイルした Rust パーサーです。外部クレートに依存せず、ネイティブ CLI・ライブラリと `no_std` WebAssembly ライブラリを提供します。

## 設計と変更点

- 2,048 × 16バイトの固定32 KiBダイレクトマップ・メモ化キャッシュ。キャッシュ容量は定数ですが、実行時間の線形性やL1常駐を保証するものではありません。
- 128 KiB固定ASTバッファ。失敗した探索経路は記録長・容量超過フラグを両方復元し、容量超過時に不完全なASTを公開しません。
- ZOI引用の区切り語は入力スライスとして比較し、256バイト制限・共有可変区切り状態を廃止しました。
- SA/SI/SUの枝刈りには、生成済み字句規則による事前探索を用います。探索中のリソース上限に達した候補は保守的に保持します。
- 再帰循環に上限（既定128ガード通過）を設定し、段落列の直接末尾再帰を反復化しました。入れ子のAST形式は維持します。再帰上限はスタックサイズの保証ではありません。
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

## ビルド・テスト

```bash
cargo test --release --locked
cargo run --release -- --bench
cargo run --release -- "mi klama le zarci"
cargo run --release -- "klama" gismu
cargo run --release -- --ast "mi klama le zarci"
printf 'mi klama le zarci\nmi dlama\n' | cargo run --release -- --stdin
printf 'klama\nmi\n' | cargo run --release -- --stdin gismu
```

既存の283入力ケース、108,394バイトの400段落テスト、既存の回帰テストを維持しています。ライブラリ単体テスト30件、統合テスト3件、CLIテスト6件、Wasm ABIテストを収録しています。

CLI単文モードの終了コードは受理=0、文法拒否=1、引数・リソースエラー=2です。`--ast` で構文木が固定AST容量を超えた場合も 2 です。標準入力モードは行ごとに `OK` / `FAIL` / `LIMIT` を返します。`--stdin [rule]` で開始規則を指定できます。文法拒否とリソース制限を区別してください。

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

- `parse` / `parse_bytes` / `parse_bytes_ast` は消費したバイト位置を返し、失敗時は -1 です。部分一致が許される開始規則もあるため、完全一致は `end >= 0 && end as usize == input.len()` で確認してください。
- `limit_error()` が `Some` の場合は文法拒否ではなくリソース制限です。`set_recursion_limit()` は十分なスタックを確保した呼び出し側でのみ変更してください。深い入力では正しい文でも制限に達し得ます。
- `max_pos()` は投機的な規則を含む最遠成功位置であり、厳密なエラー箇所とは限りません。
- ASTは `(rule_id << 1 | exit_bit, byte_position)` の `u32` ペア列です。`exit_bit=0` が開始、`1` が終了です。`ast_events()` は同じ列を `AstEvent` として返し、`ast_rule_name(id)` で規則名（0〜186）を得られます。大文字の selma'o 名（`KOhA` など）は該当 cmavo 語のリーフです。`ast_truncated()` が真なら構文解析自体は成功していても `ast_slice()` は空です。次の解析で状態はリセットされます。

## WebAssembly (`wasm32-unknown-unknown`)

```bash
rustup target add wasm32-unknown-unknown
# CLIを含めずno_stdライブラリだけをビルド
cargo build --release --lib --target wasm32-unknown-unknown --locked
node scripts/test_wasm.mjs
cargo build --profile wasm-size --lib --target wasm32-unknown-unknown --locked
node scripts/test_wasm.mjs target/wasm32-unknown-unknown/wasm-size/lojban_peg_rs.wasm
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

プレイグラウンドは解析をメインスレッドで同期実行します（`web/index.html` のような Worker・タイムアウトはありません）。

既存のWasmエクスポート `input_ptr`, `input_cap`, `memo_bytes`, `max_pos`, `ast_ptr`, `ast_len`, `ast_truncated`, `parse`, `parse_ast` を維持しました。新しい `parse_error()` は 0=なし、1=入力長不正、2=再帰上限、3=不明な開始規則を返します。`ast_rule_count()`・`ast_rule_name_ptr(id)`・`ast_rule_name_len(id)` で規則名（ASCII）を読めます（範囲外の ID では 0 / -1）。文法拒否は `parse_error()==0` かつ解析結果が不一致です。`ast_len` の単位は `u32` 要素数、`input_cap` と位置の単位はバイトです。

入力コピー前に必ず `input_cap()`（256 KiB）を確認してください。Wasm側は単一インスタンス・同期呼び出しを前提とし、解析中の入力書き換えや並行実行は非対応です。

## 検証状況と保守上の注意

詳細は `VALIDATION.md` を参照してください。提供ZIPに元のコード生成器は含まれていないため、今回の修正は生成済み `src/lib.rs` に適用しています。v1.0.2 では `grammar/lojban.peg` も修正しました。将来の再生成時には、変更を生成器へ移植して回帰試験を実施してください。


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

旧コミットとの比較は回帰検出用であり、PEG文法への完全な準拠を証明するものではありません。枝刈り無効版は一時コピーでゲートを開いた同じ実装です。Trieや音韻規則自体は無効化しません。比較対象は通常解析とAST解析の消費位置、リソース制限、ASTイベント全体です。Web Workerの回帰テストは実WasmとNode上のUIスケジューラ模擬環境を利用します。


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
