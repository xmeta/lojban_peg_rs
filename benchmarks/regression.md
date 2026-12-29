# 内部回帰ベンチマーク（#51）

本番の `StartRule::LojbanText` を、固定したコーパスで継続して測る仕組みである（第1単位: 測定の土台）。外部実装との比較は別で、[external-parsers.md](external-parsers.md) にある。性能予算は下の「性能予算」のとおりで、決定的な指標だけで合否を出す。時間では合否を出さない。

## 実行

```sh
python3 scripts/regression_bench.py --self-test
python3 scripts/regression_bench.py --report bench.json               # 1 件あたり 200 回
python3 scripts/regression_bench.py --instructions --report bench.json  # Callgrind の命令数も（valgrind が必要）
python3 scripts/regression_bench.py --quick                           # CI と同じ短い実行（5 回）
```

手動の CI は「Regression benchmark (manual)」（`.github/workflows/regression-benchmark.yml`）である。通常の CI の `regression-bench` ジョブは、自己試験と短い実行だけを行い、JSON を成果物として残す。

## 性能予算

CI の `performance-gate` ジョブ（pull request だけ）は、分岐元（merge-base）と PR の HEAD を同じ実行でビルドして測り、`scripts/regression_gate.py` で比べる。コーパスと runner は PR 側のものを使う。次のどれかで失敗する（2026-12-29、所有者の決定）。

| 指標 | 許容 |
|---|---|
| 作業量 `work_used`（事例・モードごと、Native と Wasm） | 増加不可 |
| メモ表のバイト数、Wasm の線形メモリ（事例・モードごと） | 増加不可 |
| Callgrind の Ir（事例・モードごと） | +3% まで |
| Ir の「事例ごとの比」の平均 | +1% まで（合計は `y-bu-si-2000` でほぼ決まるので使わない） |
| `wasm-size` の Wasm のサイズ | +1% まで |

- 文法の修正などで意図して超える場合は、所有者が PR にラベル `perf-accepted` を付けて、このジョブを再実行する。超過は Step Summary に残り、失敗にはならない。ビルドや実行が失敗して測れないときは、ラベルがあっても失敗する。コーパスは PR 側のものを使うので、事例の削除や縮小は査読で確かめる。
- 時間（p50・p95・p99）と常駐量は記録だけである。
- 手元では `python3 scripts/regression_gate.py --base origin/main`（valgrind が必要、約 4 分）。
- 比較は毎回その場でするので、固定の基準値ファイルはない。小さな増加の積み重ねは、この判定では止まらない。

## コーパス

`benchmarks/regression/corpus.json` の 32 件である。代表的な入力 21 件と、敵対的な入力 11 件からなる。

- 入力はレシピ（本文、繰り返し、`scripts/external_bench/corpus.json` の参照）から作り、長さと SHA-256 で固定する。
- 本番の判定（`accept`・`reject`・`limit:<名前>`）もモードごとに固定する。
- 敵対的な入力は、長い `y` と母音の列、密な字句の候補、深い括弧、多数の ZOI と閉じない ZOI、SA・SU の消去、#152 の 2 乗になる 2 形（`si ui zei su da` の繰り返し、`y` の列のあとの `y bu si`）である。
- コーパスを変えるときは、`--update-corpus` で固定値を書き直し、差分を査読する。

## 何を測るか

| 区分 | 項目 |
|---|---|
| 正しさ | 消費位置、上限の種類、最遠位置、AST の長さと SHA-256、切り詰めフラグ。Native と Wasm で全項目が一致し、判定がコーパスの固定値と同じであること |
| 決定的な作業量 | `work_used`（公開 API の作業単位。`docs/RESOURCES.md`）。同じ入力・モードなら Native と Wasm で同じ値になる |
| 命令数（任意） | Callgrind の Ir。温まった 1 回の解析ぶん（2 回解析する実行と 1 回の実行の差）。Native だけ |
| 時間 | ウォームアップ後に 1 回ずつ計った呼び出しの p50・p95・p99（最近順位法、補間なし）、最小・最大、p50 のスループット。全標本を JSON に残す |
| メモリ | メモ表のバイト数、Wasm の線形メモリ、Native プロセスの最大常駐量（Linux の `VmHWM`。それ以外は N/A。空の入力の行が基準になる） |
| サイズ | release と wasm-size の Wasm |
| 環境 | コミット、未コミットの変更の有無、OS、CPU、`rustc -vV`、Node と valgrind の版 |

- 事例・モード・実行先ごとに、新しいプロセスで測る。Native と Wasm の順は、事例ごとに入れ替える。
- Wasm は `node --no-liftoff` で動かす。
- Native の runner は、リポジトリの release プロファイル（`opt-level = 3`、fat LTO、codegen-units 1、strip）でビルドする。Wasm も同じ `release` プロファイルである。
- スループットは受理した入力だけに出す。拒否と上限停止は入力を最後まで読まないことがあるので、N/A にする。
- 上限で止まった解析は、速い受理や拒否には数えない（`limit:` として区別する）。
- 失敗（終了コード 1）になるのは、コーパスの固定値とのずれ、判定の違い、Native と Wasm の違い、実行の失敗だけである。

## 参考値（2026-12-28、main 9328a57）

Intel Xeon 2.30 GHz（共有の仮想マシン）、Linux x86_64 での 1 回の実行である。基準値ではない。環境が違えば数値は変わる。

| 入力 | B | モード | 作業量 | Native p50 (µs) | Wasm p50 (µs) | Ir |
|---|---:|---|---:|---:|---:|---:|
| simple | 17 | parse | 93 | 0.51 | 0.89 | 8458 |
| simple | 17 | ast | 176 | 1.36 | 2.28 | 23256 |
| text-8 | 164 | parse | 583 | 3.73 | 5.85 | 64519 |
| text-8 | 164 | ast | 1213 | 10.79 | 17.20 | 189730 |
| text-128 | 2684 | parse | 8983 | 90.05 | 140.97 | 1025479 |
| text-128 | 2684 | ast | 18544 | 165.50 | 445.11 | 2742977 |
| long-text | 21500 | parse | 71703 | 469.95 | 720.89 | 8200647 |
| long-text | 21500 | ast | 143389 | 1140.92 | 1538.81 | 16877845 |
| near-misses-64 | 776 | parse | 104 | 1.53 | 2.56 | 28448 |
| near-misses-64 | 776 | ast | 104 | 1.49 | 2.68 | 28671 |
| zoi-closed-200 | 2399 | parse | 4845 | 36.43 | 55.72 | 711771 |
| zoi-closed-200 | 2399 | ast | 7817 | 77.64 | 193.95 | 1497360 |
| si-ui-zei-su-64 | 1024 | parse | 14441 | 156.42 | 388.29 | 3018151 |
| si-ui-zei-su-64 | 1024 | ast | 21517 | 232.23 | 625.01 | 4586554 |
| y-bu-si-2000 | 4007 | parse | 2941952 | 19647.23 | 30386.50 | 433122759 |
| y-bu-si-2000 | 4007 | ast | 2941957 | 19832.63 | 27595.39 | 433125563 |
| vowels-1024（上限停止） | 1024 | parse | 231953 | 73.82 | 161.94 | 1863830 |
| vowels-1024（上限停止） | 1024 | ast | 231953 | 73.92 | 102.61 | 1863893 |

- `y-bu-si-2000` は 4 KB で Native 約 20 ms かかる。これは #152 の 2 乗の作業量で、この行で改善と悪化を追える。
- 時間は共有の仮想マシンで大きく動く。中くらいの入力の p50 でも、実行ごとに約 2 倍違うことがある（Ir は同じ）。短い入力は、計時の分解能と OS の割り込みの影響が大きい。p99 の 1 回ぶんの外れは、回帰とは扱わない。
- 時間には 1 回ごとの計時の費用（Native の `Instant`、Wasm の `process.hrtime.bigint()`）が含まれる。1 µs 未満の入力では割合が大きく、Native と Wasm の比は偏る。
- `--quick` は 5 回しか計らないので、p95 と p99 は最大値と同じになる。CI の成果物の分位点は傾向を見るためのものではない。

## 限界

- `LojbanText` の peg モードだけを測る。語の開始規則と camxes モードは測らない。
- 時間は単一の環境の観測値で、統計的な比較はしていない。
- Native の最大常駐量はプロセス全体の値で、パーサーだけのピークではない。
