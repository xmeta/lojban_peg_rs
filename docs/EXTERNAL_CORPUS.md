# 外部コーパスと camxes による文法適合性（#43）

本パーサーの検証（独立 PEG 参照器、規則台帳、適合性コーパス）は、どれも `grammar/lojban.peg` を出発点にしている。そのため実装の誤りは見つけられるが、文法そのものの違いは見つけられない。ここでは外部の文と上流の camxes を使い、次の3つを分けて数える。

- **実装適合性**: 本パーサーが、同じ文法から作った参照器（`scripts/peg_oracle.py`）と一致するか。
- **文法適合性**: 本パーサーが、上流の ilmentufa camxes と一致するか。一致しない文は、どの文法差によるかを分類する。
- **実用適合性**: CLL の例文を受理するか。

外部パーサーの判定は正解として扱わない。camxes との差は「文法の版の違い」として分類して記録するだけで、どちらが正しいかはここでは決めない。受理判定はこの調査では変えていない。修正するかどうかは差の種類ごとに別の Issue で決める。

## 材料（revision・利用条件・複製の範囲）

| 材料 | revision | 利用条件 | 本リポジトリへの複製 |
|---|---|---|---|
| [lojban/ilmentufa](https://github.com/lojban/ilmentufa) `camxes.js`・`camxes.peg` | `778ea138f7d150121ca722db7536ce3b123943ac`（2026-01-10） | MIT | しない。実行時に手元の checkout を読む。`camxes.peg` は文法の出典として [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) に記録済み（`2534c3b` 以降は変わっていない） |
| [teleological/camxes-py](https://github.com/teleological/camxes-py) `test/camxes_ilmen_js.json` | `c1f65e01eb5bcfcfc9d30c3804479f46a6042636`（2015-04-25） | MIT | しない。22,569 文と、記録当時の ilmentufa（`6d1c5e5 + PR#109`）の出力を使う |
| [lojban/cll](https://github.com/lojban/cll) `chapters/*.xml` の `<jbo>` | `c685400d2a0b7b4497400910f5354bc2f3fc01c3`（2022-08-05） | CLL 本文の条件（README によれば CC-BY-SA とほぼ同じ） | しない。MIT のリポジトリに入れると条件が混ざるため、件数と分類だけを記録する |

確認したファイルの SHA-256 は次のとおり。

- `camxes.js`: `8cde27ae785f06b23cef02ed81a4293e7c97e838a5c2258abda9ece8984df89d`
- `camxes.peg`: `a76803f447c15710a0d39283ea139b697d86fa162430b7b50ba14ae6dd60eb37`
- `camxes_ilmen_js.json`: `2fde80803c73521d1ebe3f033640f0d8a89c7b6e450e0edb7ef2c019964a84ea`

camxes-py のパーサー本体（Python 2 時代の parsimonious 実装）は動かしていない。その試験データと、記録された出力だけを使った。

固定コーパス `tests/corpus/external/differences.tsv` の文は、すべてこのリポジトリのために書いた短い文である（`ro da`、`la pier.` など）。外部の文は含まない。

## 方法

`scripts/external_diff.py` で、各文を次の4通りに判定する。

1. 本パーサー（CLI の `--stdin`）
2. ilmentufa の `camxes.js`（Node で `parse` が例外を出さなければ受理）
3. `peg_oracle.py` で `grammar/lojban.peg` を評価した結果（開始規則 `lojban_text`）
4. `peg_oracle.py` で上流 `camxes.peg` を評価した結果（開始規則 `text`、全入力を消費したら受理）。AST 用の注釈（`LR`・`LR2`・`JOIN`・`LEAF`）は認識に影響しないので外し、ZOI の注釈は `camxes.pegjs` と同じ比較方法（空白とピリオドを除いて完全一致）で評価する（`scripts/grammar_variants.py` の `UpstreamParser`）

1 と 2 が食い違った文は、両方の判定を保ったまま語を削って、最小の再現文に縮める。次に、再現文を分類する。

- **文法差（`grammar:*`）**: `grammar_variants.py` の差し替え（上流の構文を1か所だけ本文法に戻すもの）を当てた文法で、camxes と同じ判定になるもの。差し替えは分類の根拠にだけ使い、本番コードは使わない。
- **語・字句の差（`morph:*`・`selmao:*`・`erasure:*`・`quote:*`）**: 差し替えでは表せない差。再現文の語の形で分類する（`external_diff.py` の `classify`）。こちらは規則による裏付けではなく、語の形による分類である。

## 結果

### 実装適合性

camxes-py の 22,569 文すべてで、本パーサーと参照器 3 は一致した。ただし 7 文は本パーサーがリソース上限（再帰の深さ）に達した。参照器ではこのうち 5 文が受理、2 文が拒否である。リソース上限は文法拒否とは区別して報告される（[RESOURCES.md](RESOURCES.md)）。

CLL の 2,155 件でも、本パーサーと参照器 3 は全件で一致した（`--oracle-all`）。

上流の参照器 4 は、22,569 文すべてで `camxes.js` と一致した。したがって、`camxes.js` は `camxes.peg` のとおりに動いている。本パーサーと camxes の差は、すべて文法の違いから来ている。

### 文法適合性（camxes-py 22,569 文）

| 本パーサー / camxes.js | 文数 |
|---|---:|
| 受理 / 受理 | 17,966 |
| 拒否 / 拒否 | 3,656 |
| 拒否 / 受理 | 680 |
| 受理 / 拒否 | 260 |
| リソース上限 / 受理・拒否 | 6 / 1 |

一致率は 95.8%（21,622 / 22,562、リソース上限を除く）。

記録当時の ilmentufa（2015 年）と現在の `camxes.js` とでも、55 文の判定が違う（当時拒否で現在受理が 46 文、その逆が 9 文）。上流の文法自体も変わってきている。

不一致 940 文の分類は次のとおりで、未分類は 0 件である。1 文に複数の原因がある場合は、最小化で残った1つの原因で数えている。

| 分類 | 内容 | 本パーサーだけ拒否 | 本パーサーだけ受理 |
|---|---|---:|---:|
| `grammar:intro_si` | 何も消さない SI で始まる文（`si`、`si mi klama`）。上流は `intro_si_clause` で許す | 234 | |
| `grammar:fragment_order` | `fragment` の選択肢の順序。上流は `prenex`・`terms` を先に試すので、`ro da`・`naku`・`re gerku` が断片になる。本文法は `quantifier`・`NA` が先に成功して残りで失敗する | 181 | |
| `grammar:y_only_text` | `y` だけの文（`y`、`.y.`）。上流は先頭の空白の中に `y` を許す | 75 | |
| `grammar:niho_only` | 段落のない NIhO（`ni'o`） | 5 | |
| `grammar:eof_comma` | 入力末尾の直前のコンマ（`mi klama,`）。上流は `EOF <- comma* !.` | 3 | |
| `grammar:gek_termset` | gek で項を直接つなぐ（`ge le gerku le mlatu gi …`）。上流の `gek_termset` | 2 | |
| `grammar:tag_selbri` | selbri の直前の tag を項にしない。上流は `tag !(!tag selbri)` | 1 | 6 |
| `morph:consonant_glide` | 子音の直後のわたり音（`pier`・`juel`）。上流は各子音に `!glide` がある | | 232 |
| `morph:consonant_h` | 子音の直後の `h`（`shapr`・`thed`） | | 7 |
| `morph:digit_pa` | 数字を PA として使う（`li 2`、`3`）。上流は PA と cmavo の形に数字を含める | 68 | |
| `morph:comma_in_word` | 語の中のコンマ（`nu,iork`・`ki,uis`） | 22 | |
| `morph:vowel_glide` | 母音・わたり音・母音の並び（`kouan`、`.ouikis.`） | 15 | |
| `morph:brivla_form` | brivla の形の判定（`also`・`clause`） | 6 | |
| `morph:leading_comma` | 語頭のコンマ（`,i`） | 6 | |
| `morph:y_prefix` | `y` で始まる語の並び（`yki'a`） | 1 | |
| `selmao:kuha` | `ku'a` の selma'o。本文法は VUhU、上流は JOI。selma'o の割り当てで違うのはこの1語だけ | 1 | |
| `erasure:sa` | SA による消去の範囲（`lo sa by`、`le brodi sa brodo`） | 26 | 9 |
| `erasure:su_scope` | SU が消去する範囲。上流は TO・NIhO などで止まる（`to su toi`、`co ni'o su`） | 2 | 2 |
| `erasure:bahe` | BAhE の直後の扱い（`ba'e .ui`） | 2 | |
| `quote:zei_bu` | ZO・ZEI・BU の結合順（`zo da bu`、`da zei bu`） | 26 | |
| `quote:zo_y` | ZO の後の `y`（本パーサーは `zo y` を受理し、`zo y co` を拒否する） | 4 | 4 |

### 実用適合性（CLL の例文 2,155 件）

CLL の `<jbo>` 要素から例文を取り出した。省略記号「…」、省略可能な語を示す `[ ]`、構造を示す `-`・`--`、括弧書きの英語の注は取り除いた。

| 本パーサー / camxes.js | 件数 |
|---|---:|
| 受理 / 受理 | 1,827 |
| 拒否 / 拒否 | 277 |
| 拒否 / 受理 | 38 |
| 受理 / 拒否 | 13 |

本パーサーは 1,840 件（85.4%）を受理した。食い違った 51 件の内訳は、`grammar:fragment_order` 19、`morph:comma_in_word` 15、`morph:consonant_glide` 13、`grammar:intro_si` 2、`morph:vowel_glide` 1、`selmao:kuha` 1 で、未分類は 0 件である。

両方が拒否した 277 件は、多くが文の一部だけを示した例（`mi djuno le du'u` のように途中で切れている）、誤りを示すための例、`b1 balsoi s2` のような表記である。個別には分類していない。

## 再現手順

```bash
git clone https://github.com/lojban/ilmentufa        # 778ea138…
git clone https://github.com/teleological/camxes-py  # c1f65e01…
git clone https://github.com/lojban/cll              # c685400d…
cargo build --release --locked
python3 scripts/external_diff.py --ilmentufa ilmentufa --camxes-py camxes-py --cll cll \
    --details external-diff.tsv          # 4 コアで約 3.5 分
python3 scripts/external_diff.py --oracle-all --ilmentufa ilmentufa --camxes-py camxes-py
                                          # 全文を参照器で照合（実装適合性。時間がかかる）
python3 scripts/external_diff.py --ilmentufa ilmentufa --check-corpus
                                          # 固定コーパスの camxes 列を確認
```

Node が必要である（確認は v22.23.5）。参照器は再帰が深いので、`ulimit -s unlimited` を勧める。差分があっても、未分類か参照器の不一致がなければ終了コードは 0 になる。

CI では `scripts/test_external_corpus.py` が固定コーパスを検査する。本パーサーと参照器が「本パーサー」列の判定を出すこと、`grammar:*` の行では差し替えた文法が「camxes」列の判定を出すこと、そのほかの行が `classify` で同じ分類になることを確かめる。差し替えが1つでも当たらなくなると失敗する。

## 限界

- 分類は camxes との差を説明するもので、CLL の規範に照らした正誤の判定ではない。
- `morph:*` などの語による分類は、語の形を見る規則による。差し替えによる裏付けがあるのは `grammar:*` だけである。
- 1 文に複数の差があっても、最小化で残った1つの原因でしか数えない。
- camxes.js は ZOI の区切り語を大域スタックで管理し、バックトラックで戻さない。上流の参照器はスタックを memo の鍵に含めるので、これとは違う。ただし今回の文では差は出なかった。
- camxes-py のパーサー本体は動かしていない。
- CLL で両方が拒否した 277 件は分類していない。
