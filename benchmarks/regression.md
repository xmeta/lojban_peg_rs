# 内部回帰ベンチマーク（#51）

本番の `StartRule::LojbanText` を、固定したコーパスで継続して測る仕組みである（第1単位: 測定の土台）。外部実装との比較は別で、[external-parsers.md](external-parsers.md) にある。性能予算と許容幅はまだ決めていない（第2単位で基準値を取ってから、所有者が決める）。そのため、この測定は時間では合否を出さない。

## 実行

```sh
python3 scripts/regression_bench.py --self-test
python3 scripts/regression_bench.py --report bench.json               # 1 件あたり 200 回
python3 scripts/regression_bench.py --instructions --report bench.json  # Callgrind の命令数も（valgrind が必要）
python3 scripts/regression_bench.py --quick                           # CI と同じ短い実行（5 回）
```

手動の CI は「Regression benchmark (manual)」（`.github/workflows/regression-benchmark.yml`）である。通常の CI の `regression-bench` ジョブは、自己試験と短い実行だけを行い、JSON を成果物として残す。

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
| 環境 | コミット、未コミットの変更の有無、OS、CPU、`rustc -vV`、Node の版 |

- 事例・モード・実行先ごとに、新しいプロセスで測る。Native と Wasm の順は、事例ごとに入れ替える。
- Wasm は `node --no-liftoff` で動かす。
- 上限で止まった解析は、速い受理や拒否には数えない（`limit:` として区別する）。
- 失敗（終了コード 1）になるのは、コーパスの固定値とのずれ、判定の違い、Native と Wasm の違い、実行の失敗だけである。

## 参考値（2026-12-28、main 9328a57）

Intel Xeon 2.30 GHz（共有の仮想マシン）、Linux x86_64 での 1 回の実行である。基準値ではない。環境が違えば数値は変わる。

| 入力 | B | モード | 作業量 | Native p50 (µs) | Wasm p50 (µs) | Ir |
|---|---:|---|---:|---:|---:|---:|
| simple | 17 | parse | 93 | 0.52 | 0.89 | 8467 |
| simple | 17 | ast | 176 | 1.36 | 2.29 | 23365 |
| text-8 | 164 | parse | 583 | 3.67 | 11.70 | 64738 |
| text-8 | 164 | ast | 1213 | 10.75 | 17.25 | 191153 |
| text-128 | 2684 | parse | 8983 | 56.86 | 88.11 | 1029298 |
| text-128 | 2684 | ast | 18544 | 161.86 | 392.24 | 2761622 |
| long-text | 21500 | parse | 71703 | 469.73 | 737.65 | 8231346 |
| long-text | 21500 | ast | 143389 | 980.86 | 2399.98 | 16964152 |
| near-misses-64 | 776 | parse | 104 | 1.46 | 4.01 | 27373 |
| near-misses-64 | 776 | ast | 104 | 1.48 | 2.60 | 27596 |
| zoi-closed-200 | 2399 | parse | 4845 | 37.27 | 56.06 | 724785 |
| zoi-closed-200 | 2399 | ast | 7817 | 77.81 | 115.20 | 1520569 |
| si-ui-zei-su-64 | 1024 | parse | 14441 | 149.90 | 231.75 | 3071251 |
| si-ui-zei-su-64 | 1024 | ast | 21517 | 236.50 | 641.90 | 4663113 |
| y-bu-si-2000 | 4007 | parse | 2941952 | 21870.86 | 27277.54 | 464157698 |
| y-bu-si-2000 | 4007 | ast | 2941957 | 21292.25 | 27548.01 | 464160515 |
| vowels-1024（上限停止） | 1024 | parse | 231953 | 73.86 | 101.56 | 1868463 |
| vowels-1024（上限停止） | 1024 | ast | 231953 | 110.40 | 102.02 | 1868526 |

- `y-bu-si-2000` は 4 KB で Native 約 21 ms かかる。これは #152 の 2 乗の作業量で、この行で改善と悪化を追える。
- 短い入力の時間は、計時の分解能と OS の割り込みの影響が大きい。p99 の 1 回ぶんの外れは、回帰とは扱わない。

## 限界

- `LojbanText` の peg モードだけを測る。語の開始規則と camxes モードは測らない。
- 時間は単一の環境の観測値で、統計的な比較はしていない。予算と許容幅は第2単位で決める。
- Native の最大常駐量はプロセス全体の値で、パーサーだけのピークではない。
