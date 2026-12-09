# 修正・検証記録（1.0.1）

## 差分

入力ZIPの `src/lib.rs` と初回アップロードの `lojban_parser.rs` の解析コアが同一であることを確認し、先の `lojban_parser_improved.rs` の解析コアと11件のテストを移植した。元の475規則、既存の公開メソッド、Wasmの既存エクスポート、CLIのベンチマーク、既存統合テストは維持した。

プロジェクト固有の追加対応:

- 400段落を処理する既存テストとの互換性のため `paragraphs` の末尾再帰を反復化した。ASTの入れ子形式は維持する。元の64ガード上限では既存の入れ子文を拒否することが補助検証で判明したため、既定値を128にした。
- SA/SI/SUの単純な部分文字列探索を、実際の字句規則に基づく逆方向探索に置き換えた。到達可能な89関数の呼び出しグラフに消去規則がないことを静的に確認した。事前探索と本解析のメモ世代を分離した。
- Wasm ABIの不正な呼び出しでも前回のASTや診断を消去し、`parse_error()` を提供。ブラウザで入力コピー前に容量を検査。
- CLIの不明な開始規則、入出力エラー、リソース制限を明示。既存の `--bench` は維持。
- 未検証のパレート最適性・L1常駐保証に関する記述を削除。バージョンを1.0.1とした。

## 今回実行した補助検証

RustコンパイラとCargoが実行環境に存在せず、外部からの取得も名前解決の失敗によりできなかった。したがってRustネイティブ・Wasmのビルド、Cargoテスト、実バイナリの速度・スタック消費は**未確認**。

生成済みRust規則を機械的にC++へ変換した補助モデル（g++ -O1）で、解析結果を比較した。モデルはRustコンパイラ・Wasm ABI・メモリ安全性の代替試験ではない。

| 検証項目 | 結果 |
|---|---|
| 既存283入力ケース（通常/AST解析） | 283/283期待値一致、解析結果不一致0件、ASTイベントの開始・終了不整合0件 |
| 既存の400段落・108,394バイト | 通常解析で全バイト消費、リソースエラーなし |
| 単純400段落・5,594バイト | 通常/AST解析一致、AST 25,600 u32要素、整合性あり |
| 600文追加・7,208バイト | 通常/AST解析一致、容量超過を検出しAST空 |
| 3段落 | 通常/AST解析一致、ASTイベント整合性あり |
| 257バイトの同一区切り語 | 受理 |
| 257バイトの末尾だけ異なる区切り語 | 拒否 |
| 空白なしの `mi siklama` | 受理 |
| ブラウザJS・WasmテストJS | Node.jsの構文チェック成功（Wasm実行は未確認） |
| 元の文法ファイル・統合テスト | 変更なし（バイト一致） |

## 未実行の受入条件

1. `cargo test --release --locked` が成功すること（既存3テスト関数＋新規ライブラリ12件＋CLI2件）。
2. `cargo build --release --lib --target wasm32-unknown-unknown --locked` と `node scripts/test_wasm.mjs` が成功すること。
3. `wasm-size` プロファイルでも同じWasm試験に合格すること。
4. 旧版とのネイティブ/Wasm性能比較、深い入れ子でのスタック消費、実ブラウザ確認。
5. 元のPEG生成器に変更を反映し、再生成物と文法の完全な準拠性を検証すること。生成器が同梱されていないため未実施。

GitHub Actions のワークフローを追加したが、実行はしていない。外部クレートへの依存は追加していない。


## v1.0.2 追加修正（2026-11-29）

### 原因と対応

- `r_lujvo_impl` → `r_brivla_core` → `r_gismu` の経路で、rafsiを含む親ノードの内部に末尾gismuが記録される。末端ノードのみを列挙する利用側は前半を失う。8規則を認識専用関数とASTラッパーに分け、認識中の記録を停止する。成功時は完全な範囲を1組のイベントとして記録する。キャッシュヒット時にも記録する。既存IDとバイトオフセットの意味は維持。
- `ZO_clause` と `erasable_clause` の `ZO spaces? any_word` は `spaces` → `Y_clause` を通って引用対象を飛ばす。両方を `ZO initial_spaces? any_word` に変更。`any_word <- (lojban_word / y+ &pause) spaces?` と同期。もともと `cmavo_form` も `y+` を含んでいたため、明示的な代替は保守的な補強であり、主因は `ZO` 直後の `spaces?`。

### 今回実行した補助検証

元版と修正版のPEG定義を、独立したPythonのメモ化PEGインタープリタで比較した。ZOIの状態付き注釈およびRust固有の枝刈り・再帰制限・AST生成は対象外。

| 入力 | 旧版の引用範囲（開始、終了） | 修正版の引用範囲 |
|---|---|---|
| `zo y cu cmavo` | [5, 8) `cu ` | [3, 5) `y ` |
| `zo yy cu cmavo` | [6, 9) `cu ` | [3, 6) `yy ` |
| `zo .Y. cu cmavo` | [7, 10) `cu ` | [4, 7) `Y. ` |
| `zo y` | 拒否 | [3, 4) `y` |

- 文法規則数: 475 → 475。
- `blanygerku`, `rinsybakni`, `nuntavla`, `xagzmadu`: 両版とも単独のlujvo規則で全入力を消費。
- `zo y si mi klama`、`zo yy su mi klama`、通常の `mi y klama`: 修正版のPEGで全入力消費。
- 既存283ケースのうちZOI/lahoに関連する8件を除外し、275件を比較。結果の変化0件、期待値不一致0件。
- `node --check scripts/test_wasm.mjs`: 成功（JavaScript構文のみ）。
- 静的検査: 8個のラッパーがASTモードを復元してからleafを記録すること、旧enter/exitが残っていないこと、2箇所のZO規則が同期されていることを確認。

### 追加したが未実行の回帰テスト

Rust単体テスト5件とWasm ASTテストを追加。単独開始規則の正確なイベント列、文中のlujvo、引用対象のバイト範囲、消去処理、UTF-8 ZOI、キャッシュヒット、容量超過時の巻き戻しを検査する。

実行環境にRust/Cargoがなく、外部取得も不可だったため、ネイティブおよびWasmのビルド・AST回帰テストは今回も未実行。上記補助検証は実際のRust ASTを実行したものではない。`cargo test --release --locked` およびWasmビルド後の `node scripts/test_wasm.mjs` による確認が必要。速度の実測も未実施。

コード生成器は提供されていないため、文法と生成済みRustを直接同期した。ブラウザデモは受理判定のみで、カッコ構造や形態素一覧の描画実装が存在しないため、変更対象は共有AST APIとそのWasmテストに限定した。


## 高速化・実機ベンチマーク検証（2026-11-30）

### 主な最適化・リファクタリング内容（`src/`）

- **モジュール分割と不要コード整理**: 28,268 行の単一ファイル `src/lib.rs` を役割ごとに 6 モジュールへ分割（`lib.rs` / `tables.rs` / `phonology.rs` / `grammar.rs` / `wasm.rs` / `tests.rs`）。重複していた 113 個の `*_clause_slow` 関数を `eval_selmao_clause_slow` に集約し、未使用の 111 関数および未使用 LUT（`CC_LUT_0..2` / `CHAR_BIT`）を削除。`cargo fmt --all` およびネイティブ・Wasm 両ターゲットでの `cargo clippy -- -D warnings` 警告 0 件を達成。
- **データ構造レイアウトとメモ化スロットの最適化**: `LojbanParser` を `#[repr(C)]` 化してホットなスカラーフィールドを先頭に集約し、`Slot` キーを `u64`（`pos << 32 | (gen << 10) | rule_id`）にパックして 1 回の 64-bit 比較へ短縮。AST モードでも失敗結果（`val < 0`）と AST 副作用のない純粋規則の結果を再利用可能にした。
- **音韻論・形態素規則の LUT 化と非再帰 DP 化**: `CHAR_FLAGS` / `FORBIDDEN_PAIR_MASK` / `INITIAL_PAIR_MASK` の LUT を導入し、子音・初期子音対・休止・空白系規則をインライン化。相互再帰していた `vowel` / `y` / `diphthong` / `nucleus` / `glide` を 1〜2 文字の O(1) 即答パス＋非再帰 O(1) 空間 DP（`eval_vy_run`）へ置換。`cmevla` の末尾子音プリチェック、`BRIVLA` 系（`gismu` / `lujvo` / `fuhivla`）の語中 2 母音プリチェック、`gismu` の 5 文字小文字ファストパス、`CVCy_lujvo` の 4 音素プリチェック、`cmavo_form` / `CMAVO` / `post_word` の高速パスを導入。
- **全 121 `selma'o` のフラット Trie 分類と 128-bit FIRST-SET 構文枝刈り**: `scan_erasures` の単一逆スキャンを拡張して `SA` / `SI` / `SU` に加え `BAhE` / `ZEI` / `BU` / `ZOhU` の最終位置を O(N) で事前取得。全 121 `selma'o`（597 語＋`GOhA` の `broda..brodu`）を一括判定するフラット Trie（`classify_selmao`）と 1 エントリ・トークンキャッシュを導入し、`grammar/lojban.peg` の不動点解析に基づく 128-bit FIRST-SET マスクで 76 の構文規則を入口枝刈り、左線形優先順位チェーン中間規則の重複メモ化を除去。

### パース速度の比較（改善前 → 改善後）

計測環境: Windows (x86_64-pc-windows-msvc), `rustc 1.100.1`, Wasm 実行は Node.js `v24.19.0`。

| ベンチマーク項目 | 改善前（v1.0.2） | 改善後 | 高速化倍率 |
|---|---:|---:|---:|
| 公式CLI `--bench`（400段落, 108,394 B, 中央値） | 69.281 ms (1.49 MiB/s) | 3.759 ms (27.50 MiB/s) | 18.4x |
| 公式CLI `--bench`（400段落, 108,394 B, 最速） | 68.890 ms (1.50 MiB/s) | 3.713 ms (27.84 MiB/s) | 18.6x |
| 400段落 通常パース（ハーネス最速, 108,394 B） | 77.628 ms (1.33 MiB/s) | 3.749 ms (27.57 MiB/s) | 20.7x |
| 10段落 ASTパース（2,705 B, 10,920 イベント） | 8.196 ms (0.31 MiB/s) | 0.208 ms (12.38 MiB/s) | 39.4x |
| 全283ケース一括 通常パース（7,610 B） | 6.447 ms (1.13 MiB/s) | 0.702 ms (10.33 MiB/s) | 9.2x |
| 全283ケース一括 ASTパース（7,610 B） | 52.281 ms (0.14 MiB/s) | 1.160 ms (6.26 MiB/s) | 45.1x |
| Wasm `release` 400段落パース（108,394 B, 最速） | 90.433 ms (1.14 MiB/s) | 9.179 ms (11.26 MiB/s) | 9.9x |
| Wasm `wasm-size` 400段落パース（108,394 B, 最速） | 83.037 ms (1.24 MiB/s) | 7.747 ms (13.34 MiB/s) | 10.7x |

### メモリ使用量・バイナリサイズの比較（改善前 → 改善後）

| 項目 | 改善前（v1.0.2） | 改善後 | 差分 |
|---|---:|---:|---:|
| メモ化キャッシュ (`memo_bytes()`, 固定 O(1)) | 32,768 B (32.0 KiB) | 32,768 B (32.0 KiB) | ±0 B |
| AST バッファ (`AST_CAP * 4`, 固定 O(1)) | 131,072 B (128.0 KiB) | 131,072 B (128.0 KiB) | ±0 B |
| パーサー構造体全体 (`size_of::<LojbanParser>()`) | 163,904 B (160.06 KiB) | 163,936 B (160.09 KiB) | +32 B（スカラー状態・1エントリキャッシュ） |
| 解析中の動的ヒープ確保（パーサー本体） | 0 B | 0 B | ±0 B |
| 静的参照テーブル合計（`.rodata` LUT / Trie 定数） | 768 B (0.75 KiB) | 12,496 B (12.20 KiB) | +11,728 B（`TRIE_NODES` 11,216 B 等） |
| Wasm リニアメモリ (`memory.buffer.byteLength`) | 1,507,328 B (1,472 KiB / 23 pages) | 1,507,328 B (1,472 KiB / 23 pages) | ±0 B |
| ネイティブ CLI バイナリ (`lojban-parse.exe`, `release`) | 565,760 B (552.5 KiB) | 659,968 B (644.5 KiB) | +94,208 B（先読みラッパー展開・静的Trie分） |
| Wasm バイナリ (`release`) | 534,777 B (522.2 KiB) | 814,924 B (795.8 KiB) | +280,147 B |
| Wasm バイナリ (`wasm-size`) | 421,541 B (411.7 KiB) | 752,503 B (734.9 KiB) | +330,962 B |
| ライブラリ総行数（`src/` 合計、`main.rs` 除く） | 28,268 行（1ファイル） | 21,330 行（6モジュール分割・rustfmt 整形済） | -6,938 行 |

### 実機検証結果

- **静的解析・整形**: `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo clippy --lib --target wasm32-unknown-unknown --locked -- -D warnings` すべて警告・エラー 0 件。
- **ゴールデン回帰検証（全283ケース）**: 改善前後で通常パース結果・AST パース結果・AST イベント長・FNV-1a ハッシュ・エラー状態が 283/283 完全一致（差分 0 件）。
- **ネイティブテスト (`cargo test --release --locked`)**: 単体 17 件・CLI 2 件・統合 3 件の全 22 件合格、コンパイラ警告 0 件。
- **Wasm テスト (`node scripts/test_wasm.mjs`)**: `release` および `wasm-size` 両プロファイルでビルドし、双方とも ABI・原子 AST 回帰テストに合格。


## v1.1.0 AST 規則名（2026-11-29）

- 生成器は AST 規則 ID を「AST を記録する187規則の名前の ASCII 順」で割り当てている。`grammar.rs` / `phonology.rs` の `ast_push_enter/exit/leaf` と `eval_selmao(_clause)` の全 ID リテラルを、関数名（`_impl`/`_fslow`/`_slow`/`_recognize` 除去）または `SELMAO_*` 名と照合し、187件すべてが表と一致し欠番・重複がないことを確認した。同じ走査を `ast_rule_names_match_generated_code` として常設し、再生成時のずれを検出する。
- AST イベント形式・ID・既存 Wasm エクスポートは変更なし。追加エクスポートは `ast_rule_count`, `ast_rule_name_ptr`, `ast_rule_name_len`。
- release プロファイルの `panic = "abort"` を削除: ベンチマーク（400段落・108,394 B）は計測ノイズ内で同等、ネイティブバイナリ +4.5 KB、Wasm（release・wasm-size）はバイト単位で同一。
- `cargo fmt --check`、clippy（native `--all-targets`・Wasm lib、`-D warnings`）、`cargo test --release --locked`（main 統合後: 単体30・統合3・CLI 6）、`node scripts/test_wasm.mjs`（両プロファイル）、`node scripts/test_worker.mjs`、差分監査 legacy 52,699・pr10-base 24・unpruned 52,828（いずれも差分0）、Chromium での構文木表示を確認。`scripts/test_browser.py` はローカルでは Playwright 1.63（CI は 1.51）で実行し合格。
- プレイグラウンド: 提供された単一ファイル版は旧 ABI（`parse_error`・規則名エクスポートなし）の Wasm を埋め込んでおり、`lu` を10重にした入力の AST 解析に約2秒、20重以上では応答しなかった。現行ビルドでは200重でも約0.1 msで `parse_error=2`（再帰上限）を返す。`web/playground.html` は現行 ABI を必須とし（不足時は明示エラー）、HTTP 読込版と `scripts/build_playground.py` による単一ファイル版の両方を `test_browser.py` で検査する（通常文の AST、`mi dlama` の拒否とヒント、200重 `lu` の再帰上限表示、AST 容量超過表示、ページ例外なし）。
- PR #16 レビュー対応: (1) 一括検証を VALID / INVALID / LIMIT の3状態とし集計も分離。(2) 省略終止詞は所有規則で判定（入れ子の同名規則と free 部分木を除いた所有リーフの先頭が開始語、末尾が終止詞か）。`vau` は `tail_terms` 内、`ku`/`kei` の後には `ui` 等の free が付き得るため、直接の子の比較では誤判定していた。(3) Tailwind CDN・Google Fonts を廃止し、生成済み `web/playground.css` を読み込む（単一ファイル版は `<style>` に埋め込み）。`test_browser.py` は外部リクエストをすべて遮断してタブの表示切替・省略終止詞（`mi klama` / `mi klama vau` / `ku ui` / `kei ui` / `ve'o` 有無）・一括検証3状態を検査し、外部リクエスト0件を確認する。旧ロジック（直接の子比較・2状態バッチ・CDN 依存 CSS）に差し戻した一時コピーではそれぞれ当該検査が失敗することを確認した。

## ゲート判定の全パーサー測定

Native・Wasmで通常解析とAST記録を比較した結果、および比較を再実行する手順を収録した。[測定結果](benchmarks/whole-parser.md)

## 文全体の独立PEG差分監査（2026-12-08）

- `scripts/audit_text_peg.py` を追加（#29）。`lojban_text <- text EOF` を独立PEG参照器（`scripts/peg_oracle.py`）で直接評価し、Rust公開APIの通常解析・AST解析の結果（終了位置または -1）、制限エラーなし、AST非切り詰めを照合する。これまで参照器は字句分類の監査（`audit_selmao_peg.py`）にだけ使われ、`differential_audit.py` はRust実装どうしの比較だった。
- コーパス: PEGから抽出したcmavo（ZOI系を除く）、固定のbrivla 15語・cmevla 4語を使う。半数はランダム単語列（1〜10語、区切りは空白・なし・`, `・改行）、半数は構文テンプレート（SA/SI/SU、ZEI、BU、LU…LI'U、LO'U…LE'U、ZO、BAhE、ZOhU、KU/KEI/KU'O/VAU/VEhO と後続語）で、5%は大文字化する。さらに受理・拒否が既知の固定例41件（受理22・拒否19。構文ごとの網羅ではなく、たとえば SU の拒否例はない）を必ず含め、参照器の判定が期待と異なれば失敗とする（期待を1件反転させた一時コピーで失敗することを確認）。`--cases` は正の整数のみ受け付ける。参照器が `Unsupported` を返したら失敗とし、受理率が10%未満でもコーパス不足として失敗とする。
- 結果: 既定（ランダム6,000件＋固定例、重複除去後6,037件、seed 20261208）で受理2,727件・差分0。固定例追加前の6,000件では受理2,707件・差分0。seed 1・2 の各25,000件で受理11,171件・11,346件、差分0。開発中の予備実行（純ランダム単語列 48,000件）も差分0。
- 負の対照: `--self-test` は参照器の `CU_clause` を常に失敗させる。既定コーパスで551件（固定例追加前は547件）の差分を検出し、比較が実際に効いていることを確認した。
- CI に追加（PR #30 の CI 実ログで既定・負の対照それぞれ約45秒、合計約91秒）。標本検査であり、全入力での等価性の証明ではない。再帰上限付近の挙動は対象外。ZOI・LA'O は当初対象外だったが、#31 で追加した（下記）。

## ZOI・LA'O の独立PEG差分監査（2026-12-09）

- #31。独立PEG参照器（`scripts/peg_oracle.py`）に、ZOIの状態付き注釈（`#: PUSH` / `#: PEEK-DIFF` / `#: POP-EQ`）の評価を追加した。既定では従来どおり注釈に当たると `Unsupported` とし、`Grammar.parser(value, stateful=True)` のときだけ評価する。Rust実装（`zoi_delim`・`zoi_delimiters_equal`）は参照せず、文法コメントの意味（正規化後の同一語一致）から実装した。
  - PUSH: 本体の連接の先頭要素が消費した区間を、正規化して積む。正規化はカンマ除去・ASCII小文字化・`h` を `'` とみなす。
  - POP-EQ: 本体が成功し、先頭要素の区間がスタックの先頭と正規化後に等しいときだけ成功し、取り除く。スタックが空なら失敗。
  - PEEK-DIFF: 本体（`!zoi_close …`）の意味だけを評価する。
  - スタックは不変のタプルとして評価に受け渡し、結果と一緒に返す。メモ化のキーに含め、順序付き選択の失敗した選択肢・先読み・失敗した任意要素では元に戻す。
- `test_peg_oracle.py` に合成文法の単体テストを追加した。対象は、一致と不一致、正規化（大文字・`h`・カンマ）、区切り語と同じ内容語による早期終了、空スタックでの POP-EQ、任意要素・先読み・選択肢の後戻りでの状態復元、連接以外の本体への PUSH の拒否、既定モードでの `Unsupported` の維持。
- `audit_text_peg.py` は ZOI 系の語をコーパスに戻し、約2割を ZOI・LA'O 引用にした。前置き（`mi cusku` / `lo'u` / `lu` など）、`zoi`・`la'o`・`ZOI`・`la,'o`、区切り語（語彙全体と `gy` など）、0〜3語の内容語、閉じ語、後続を組み合わせる。閉じ語は同じ語・大文字化・`'`→`h`・別の語のいずれか、内容語は英語・日本語・数字・`a.b`・区切り語の大文字形などから選ぶ。固定例に ZOI の受理6件・拒否3件を追加した（計50件、受理28・拒否22）。
- 結果:
  - 既定（seed 20261208）: 6,047件で、PEG の受理2,737件、差分0、固定例の不一致0。このうち ZOI・LA'O を含む1,293件では受理511件。
  - seed 1: 25,038件で受理11,126件、差分0。
  - seed 2: 25,044件で受理11,105件、差分0。
- 負の対照（`--self-test`）: 2つの変異をそれぞれ検出することを要求する。`CU_clause` を常に失敗させると579件の差分、`zoi_close` の POP-EQ を外す（どの語でも引用が閉じる）と298件の差分が出た。
- 既存の参照器利用（`audit_selmao_peg.py`、`test_peg_aot.py`、`test_peg_recursion.py`、`generate_first.py --check` ほか）は変更なしで成功した。
- 標本検査であり、全入力での等価性の証明ではない。再帰上限付近の挙動と AST イベント内容の独立等価性は引き続き対象外。
