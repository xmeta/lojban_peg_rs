# PEG → Rust AOT生成器：第1実験段階（#12）

## スコープ

本番パーサーとは独立した開発用の認識器をPEG式から生成する。
現行AST・Wasm ABI・固定メモリ・手書き最適化は変更しない。
対象は循環のない状態非依存の依存閉包（pause、initial_spaces、consonant、cluster、initial_pair）。
文字クラス、任意バイト、順序付き選択、連接、肯定・否定先読み、任意、0回以上・1回以上反復、規則参照を生成する。
規則はバイト位置を返す Option<usize> のRust関数となり、実行時の文法解釈やヒープ確保は不要。

## 再生成・検証

```sh
python3 scripts/generate_peg_aot.py --out target/peg_aot_pilot.rs
python3 scripts/test_peg_aot.py
```

出力先のディレクトリは事前に作成する。 --root を繰り返すと別の開始規則を指定できる（parse_0、parse_1 … の順）。
同じ入力から決定的に再生成し、Native Rustおよびno_std Wasmへコンパイルする。Node.jsでWasmを実行し、Native・Wasm・独立Python PEG評価器の消費位置を全ケースで比較する。開発用Wasmハーネスは4096バイトの固定入力バッファを持ち、範囲外入力長・位置・規則番号を拒否する。本番のWasm ABIとは無関係。検証にはstable Rustのwasm32-unknown-unknownターゲットとNode.jsが必要。
合成文法で順序付き選択・貪欲反復・先読み・EOF等も検証する。
未対応の循環依存、状態付き注釈、空成功し得る反復は明示的に拒否する（近似変換しない）。
構文解析の前処理・IRは既存PEG参照器と共有するが、認識評価の実装は独立。
この段階の生成物は本番にコミット・リンクせず、CI内で生成・コンパイルする。

## 残る段階

- 再帰規則と再帰上限、メモ化、失敗と上限到達の区別。
- ASTトランザクションと固定規則ID、ZOI状態付き注釈。
- 全開始規則の差分検証、最適化との等価性、Native/Wasm性能計測。
- 本番への移行は別PRでレビューする。

有限テストであり、全文法の同値性やAOT移行の完了を主張しない。
