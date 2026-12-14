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
| [teleological/camxes-py](https://github.com/teleological/camxes-py) `test/camxes_ilmen_js.json` | `c1f65e01eb5bcfcfc9d30c3804479f46a6042636`（2015-04-25） | MIT（パーサーのコード。試験文の出典と権利は文ごとに異なり得る） | しない。22,569 文と、記録当時の ilmentufa（`6d1c5e5 + PR#109`）の出力を使う |
| [lojban/cll](https://github.com/lojban/cll) `chapters/*.xml` の `<jbo>` | `c685400d2a0b7b4497400910f5354bc2f3fc01c3`（2022-08-05） | CLL 本文の条件（リポジトリの `LICENSE` によれば、本文は `chapters/01.xml` の条件で CC-BY-SA とほぼ同じ） | しない。MIT のリポジトリに入れると条件が混ざるため、件数と分類だけを記録する |

確認したファイルの SHA-256 は次のとおり。

- `camxes.js`: `8cde27ae785f06b23cef02ed81a4293e7c97e838a5c2258abda9ece8984df89d`
- `camxes.peg`: `a76803f447c15710a0d39283ea139b697d86fa162430b7b50ba14ae6dd60eb37`
- `camxes_ilmen_js.json`: `2fde80803c73521d1ebe3f033640f0d8a89c7b6e450e0edb7ef2c019964a84ea`

camxes-py のパーサー本体（Python 2 時代の parsimonious 実装）は動かしていない。その試験データと、記録された出力だけを使った。

固定コーパス `tests/corpus/external/differences.tsv` の文は、外部の文書から写したものではなく、このリポジトリのために書いた短い文である（`ro da`、`la pier.` など）。ただし 1〜4 語の定型の断片なので、一部は外部の文と文字列として一致する。camxes-py の試験文とは `si`・`ro da`・`naku`・`re gerku`・`y`・`.y.`・`ni'o`・`so,`・`ba'e .ui`・`zo da bu`・`mi klama le zarci` が一致し、CLL の例文とは `mi klama le zarci` が一致する。

## 方法

`scripts/external_diff.py` で、各文を次の4通りに判定する。

1. 本パーサー（CLI の `--stdin`）
2. ilmentufa の `camxes.js`（Node で `parse` が例外を出さなければ受理）
3. `peg_oracle.py` で `grammar/lojban.peg` を評価した結果（開始規則 `lojban_text`）
4. `peg_oracle.py` で上流 `camxes.peg` を評価した結果（開始規則 `text`、全入力を消費したら受理）。AST 用の注釈（`LR`・`LR2`・`JOIN`・`LEAF`）は認識に影響しないので外し、ZOI の注釈は `camxes.pegjs` と同じ比較方法（空白とピリオドを除いて完全一致）で評価する（`scripts/grammar_variants.py` の `UpstreamParser`）

1 と 2 が食い違った文は、両方の判定を保ったまま語を削って、最小の再現文に縮める。次に、再現文を分類する。

- **文法差（`grammar:*`）**: `grammar_variants.py` の差し替え（上流の構文を1か所だけ本文法に戻すもの）を当てた文法で、camxes と同じ判定になるもの。差し替えは分類の根拠にだけ使い、本番コードは使わない。
- **語・字句の差（`morph:*`・`erasure:*`・`quote:*`）**: 差し替えでは表せない差。再現文の語の形で分類する（`external_diff.py` の `classify`）。規則は上から順に試し、最初に当たったものを採る。こちらは規則による裏付けではなく、語の形による分類である。
- ほかの規則に当たらない 1〜2 語の再現文は `morph:vowel_glide`・`morph:brivla_form` とするが、その語を `zo` で引用した `zo 語` でも同じ食い違い（本パーサーが拒否、camxes が受理）が出ることを確かめる。出なければ、本パーサーの BRIVLA が語の途中までしか一致しないか（`morph:brivla_prefix`）を調べ、それでもなければ未分類として残す。

## 結果

### 実装適合性

camxes-py の 22,569 文すべてで、本パーサーと参照器 3 は一致した。ただし 7 文は本パーサーがリソース上限（再帰の深さ）に達した。参照器ではこのうち 5 文が受理、2 文が拒否である。リソース上限は文法拒否とは区別して報告される（[RESOURCES.md](RESOURCES.md)）。

CLL の 2,155 件でも、本パーサーと参照器 3 は全件で一致した（`--oracle-all`）。

上流の参照器 4 は、22,569 文すべてで `camxes.js` と一致した。したがって、`camxes.js` は `camxes.peg` のとおりに動いている。本パーサーと camxes の差は、すべて文法の違いから来ている。

### 文法適合性（camxes-py 22,569 文）

| 本パーサー / camxes.js | 文数 |
|---|---:|
| 受理 / 受理 | 17,972 |
| 拒否 / 拒否 | 3,656 |
| 拒否 / 受理 | 674 |
| 受理 / 拒否 | 260 |
| リソース上限 / 受理・拒否 | 6 / 1 |

一致率は 95.9%（21,628 / 22,562、リソース上限を除く）。リソース上限の 7 文は、参照器では受理 5・拒否 2 である（スクリプトの出力に表示する）。

記録当時の ilmentufa（2015 年）と現在の `camxes.js` とでも、55 文の判定が違う（当時拒否で現在受理が 46 文、その逆が 9 文）。上流の文法自体も変わってきている。

不一致 934 文の分類は次のとおりで、未分類は 0 件である。ただし、差し替えで裏付けたのは 504 文（`grammar:*`）だけで、残りの 430 文は語の形による分類である。1 文に複数の原因がある場合は、最小化で残った1つの原因で数えている。

| 分類 | 内容 | 本パーサーだけ拒否 | 本パーサーだけ受理 |
|---|---|---:|---:|
| `grammar:intro_si` | 何も消さない SI で始まる文（`si`、`si mi klama`）。上流は `intro_si_clause` で許す | 234 | |
| `grammar:fragment_order` | `fragment` の選択肢の順序。上流は `prenex`・`terms` を先に試すので、`ro da`・`naku`・`re gerku` が断片になる。本文法は `quantifier`・`NA` が先に成功して残りで失敗する | 181 | |
| `grammar:y_only_text` | `y` だけの文（`y`、`.y.`、`yki'a`）。上流は先頭の空白の中に `y` を許す | 77 | |
| `grammar:eof_comma` | 入力末尾の直前のコンマ（`mi klama,`）。上流は `EOF <- comma* !.`。残す理由は下の「決めた方針」 | 3 | |
| `grammar:gek_termset` | gek で項を直接つなぐ（`ge le gerku le mlatu gi …`）。上流の `gek_termset`。残す（下の「決めた方針」） | 2 | |
| `grammar:tag_selbri` | selbri の直前の tag を項にしない。上流は `tag !(!tag selbri)`。残す（下の「決めた方針」） | 1 | 6 |
| `morph:consonant_glide` | 子音の直後のわたり音（`pier`・`juel`）。上流は各子音に `!glide` がある | | 232 |
| `morph:consonant_h` | 子音の直後の `h`（`shapr`・`thed`） | | 7 |
| `morph:digit_pa` | 数字を PA として使う（`li 2`、`3`）。上流は PA と cmavo の形に数字を含める。本文法は CLL に沿って拒否する（下の「決めた方針」） | 68 | |
| `morph:comma_in_word` | 語の中のコンマ（`nu,iork`・`ki,uis`） | 22 | |
| `morph:vowel_glide` | 母音・わたり音・母音の並び（`kouan`、`.ouikis.`） | 15 | |
| `morph:brivla_form` | brivla の形の判定（`also`・`clause`） | 5 | |
| `morph:brivla_prefix` | 本文法の BRIVLA が cmevla の途中まで（`maindleis` の `mai`）一致し、語が分かれる（`coi .maindleis.`、固定コーパスでは `doi .maindlis.`） | 1 | |
| `morph:leading_comma` | 語頭のコンマ（`,i`） | 6 | |
| `erasure:sa` | SA による消去の範囲（`lo sa by`、`le brodi sa brodo`） | 26 | 9 |
| `erasure:su_scope` | SU が消去する範囲。上流は TO・NIhO などで止まる（`to su toi`、`co ni'o su`） | 2 | 2 |
| `erasure:bahe` | BAhE の直後の扱い（`ba'e .ui`） | 2 | |
| `quote:zei_bu` | ZO・ZEI・BU の結合順（`zo da bu`、`da zei bu`） | 25 | |
| `quote:zo_y` | ZO の後の `y`（本パーサーは `zo y` を受理し、`zo y co` を拒否する） | 4 | 4 |

### 実用適合性（CLL の例文 2,155 件）

CLL の `<jbo>` 要素から例文を取り出した。省略記号「…」、省略可能な語を示す `[ ]`、構造を示す `-`・`--`、括弧書きの英語の注は取り除いた。

| 本パーサー / camxes.js | 件数 |
|---|---:|
| 受理 / 受理 | 1,828 |
| 拒否 / 拒否 | 277 |
| 拒否 / 受理 | 37 |
| 受理 / 拒否 | 13 |

本パーサーは 1,841 件（85.4%）を受理した。分母には、両方が拒否した 277 件（下記）も含む。食い違った 50 件の内訳は、`grammar:fragment_order` 19、`morph:comma_in_word` 15、`morph:consonant_glide` 13、`grammar:intro_si` 2、`morph:vowel_glide` 1 で、未分類は 0 件である（差し替えで裏付けたのは 21 件）。

両方が拒否した 277 件は、多くが文の一部だけを示した例（`mi djuno le du'u` のように途中で切れている）、誤りを示すための例、`b1 balsoi s2` のような表記である。個別には分類していない。上の正規化が文を壊して拒否させた例があり得るが、件数は確かめていない。

## 決めた方針

### 文法の小さな差（#78）

- **段落のない NIhO（`niho_only`）: 上流に合わせた。** CLL 21 章の BNF は `text-1 = [(I …) … | NIhO … #] [paragraphs]` で、NIhO の後の `paragraphs` は省略できる。`text_1` の NIhO の選択肢を `NIhO_clause+ free* su_clause* paragraphs?` にした。段落の後に続く NIhO（`paragraphs` の中、`mi klama ni'o`）は BNF でも後ろに `paragraphs` を要するので変えていない。
- **`ku'a` の selma'o（`selmao:kuha`）: 上流に合わせた。** CLL 14 章は `ku'a` を集合の共通部分を表す JOI として挙げ（`A ku'a B`）、`lo'i ricfu ku ku'a lo'i dotco cu cmalu` の例がある。本文法は VUhU に入れていたので JOI に移した。selma'o 表（`src/selmao_generated.rs`）を生成し直し、FIRST 集合の契約（`grammar/first_contract.json`）の JOI・VUhU の式を更新した。ゲートが見る語（SA・SI・SU・BAhE・BU・ZEI・ZOhU）と cmavo の語の集合は変わらず、FIRST 表（`src/first_generated.rs`）も変わらない。この分類は語の規則（`external_diff.py` の `classify`）だったので、その規則も外した。互換性の差：`ku'a` を VUhU の演算子として使っていた数式（`li ku'a re ci`、`li pa su'i ku'a re ci`）は、受理から拒否に変わる（camxes も拒否する）。camxes-py と CLL の例文には、この使い方の文はない。演算子の間に置く `li re ku'a ci` は、JOI として受理のまま。
- **入力末尾のコンマ（`eof_comma`）: 残した。** CLL 3 章はコンマを「語の中の音節の区切り」とし、休止としては読まないとする。末尾のコンマの後には区切る音節がないので、書記として成り立たない。文中のコンマは従来どおり空白の前で許す。
- **gek で項を直接つなぐ形（`gek_termset`）: 残した。** CLL 21 章の BNF の `termset` は `NUhI # gek terms /NUhU#/ gik terms /NUhU#/` で、`nu'i` を要する。上流の `gek_termset` は BNF にない拡張である。
- **selbri の直前の tag（`tag_selbri`）: 残した。** CLL 21 章の BNF の `term` は `(tag | FA #) (sumti | /KU#/)` で、tag の後の `ku` は省略できる。上流の `tag !(!tag selbri)` は BNF にない制限である。どちらの読みが CLL の YACC 文法（LALR(1) による省略の解決）と一致するかは確かめていないので、BNF に沿った現在の挙動を残し、差を固定コーパスで守る。
- 変更前後の CLI（`--ast`）で camxes-py の全 22,569 文を比べると、両方が受理する 18,226 文で AST の変化は 0、受理から拒否に変わった文は 0 だった。本パーサーだけが拒否する文が 6 文（`ni'o` 5、`ku'a` 1）減り、本パーサーだけが受理する文は増えていない。

### 数字を PA として使う文（#80）

**拒否のまま残す（camxes に合わせない）。** CLL 18.2 は、数を「10 個の数字それぞれの cmavo と、それを並べた複合 cmavo」として定めている（`li re`、`pa no`）。アラビア数字（`2`）を PA として使う規定はない。CLL の例文 2,155 件にも、数字を PA として使う文はない（数字を含むのは 12 章の `b1 balsoi s2 b2 b3` のような項の位置の表記だけで、これはロジバンの文ではない）。上流 camxes の数字は、CLL の外にある拡張である。受理すると、cmavo の形（上流の `zifcme` の `digit`）と PA の両方に数字を加えることになり、語の形の規則が広がる。`differences.tsv` の `morph:digit_pa` の行（`li 2`、`3`）は、この判断を CI で守る。数字を受理する必要があれば、利用者の需要を示したうえで別の Issue で扱う。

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

CI では `scripts/test_external_corpus.py` が固定コーパスを検査する。本パーサーと参照器が「本パーサー」列の判定を出すこと、`grammar:*` の行では差し替えた文法が「camxes」列の判定を出すこと、そのほかの行が `classify` で同じ分類になることを確かめる。`morph:vowel_glide`・`morph:brivla_form` の行では `zo 語` も拒否されること、`morph:brivla_prefix` の行では BRIVLA が語の途中まで一致することも確かめる。

文法を直して差し替えが当たらなくなると、CI は `ValueError` で失敗する。そのときは、直した差について `grammar_variants.py` の差し替えと固定コーパスの行を消すか更新し、この文書の表を直す。

## 限界

- 分類は camxes との差を説明するもので、CLL の規範に照らした正誤の判定ではない。
- `morph:*` などの語による分類は、語の形を見る規則による。差し替えによる裏付けがあるのは `grammar:*` だけである（camxes-py で 934 文中 504 文）。`morph:consonant_glide` などにも差し替えを足せば裏付けにできる。
- 1 文に複数の差があっても、最小化で残った1つの原因でしか数えない。
- camxes.js は ZOI の区切り語を大域スタックで管理し、バックトラックで戻さない。上流の参照器はスタックを memo の鍵に含めるので、これとは違う。ただし今回の文では差は出なかった。
- camxes-py のパーサー本体は動かしていない。
- CLL で両方が拒否した 277 件は分類していない。CLL の表記を取り除く正規化の誤りは標本で確かめていない。
