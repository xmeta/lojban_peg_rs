# 外部コーパスと camxes による文法適合性（#43）

本パーサーの検証（独立 PEG 参照器、規則台帳、適合性コーパス）は、どれも `grammar/lojban.peg` を出発点にしている。そのため実装の誤りは見つけられるが、文法そのものの違いは見つけられない。ここでは外部の文と上流の camxes を使い、次の3つを分けて数える。

- **実装適合性**: 本パーサーが、同じ文法から作った参照器（`scripts/peg_oracle.py`）と一致するか。
- **文法適合性**: 本パーサーが、上流の ilmentufa camxes と一致するか。一致しない文は、どの文法差によるかを分類する。
- **実用適合性**: CLL の例文を受理するか。

外部パーサーの判定は正解として扱わない。camxes との差は「文法の版の違い」として分類して記録するだけで、どちらが正しいかはここでは決めない。受理判定はこの調査では変えていない。修正するかどうかは差の種類ごとに別の Issue で決める。

## 材料（revision・利用条件・複製の範囲）

| 材料 | revision | 利用条件 | 本リポジトリへの複製 |
|---|---|---|---|
| [lojban/ilmentufa](https://github.com/lojban/ilmentufa) `camxes.js`・`camxes.peg` | `778ea138f7d150121ca722db7536ce3b123943ac`（2026-01-10） | MIT | `camxes.js` はしない。実行時に手元の checkout を読む。`camxes.peg` は camxes モード（#96、開発中）の正本として、変更せずに `grammar/camxes.peg` に置く。通知は [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) にある（`2534c3b` 以降は変わっていない） |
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
4. `peg_oracle.py` で上流 `camxes.peg`（`grammar/camxes.peg`）を評価した結果（開始規則 `text`、全入力を消費したら受理）。AST 用の注釈（`LR`・`LR2`・`JOIN`・`LEAF`）は認識に影響しないので外し、ZOI の注釈は `camxes.pegjs` と同じ比較方法（空白とピリオドを除いて完全一致）で評価する（`scripts/grammar_variants.py` の `UpstreamParser`）

1 と 2 が食い違った文は、両方の判定を保ったまま語を削って、最小の再現文に縮める。次に、再現文を分類する。

- **文法差（`grammar:*`）**: `grammar_variants.py` の差し替え（上流の構文を1か所だけ本文法に戻すもの）を当てた文法で、camxes と同じ判定になるもの。差し替えは分類の根拠にだけ使い、本番コードは使わない。
- **語・字句の差（`morph:*`・`erasure:*`・`quote:*`）**: 差し替えでは表せない差。再現文の語の形で分類する（`external_diff.py` の `classify`）。規則は上から順に試し、最初に当たったものを採る。こちらは規則による裏付けではなく、語の形による分類である。
- ほかの規則に当たらない 1〜2 語の再現文は `morph:vowel_glide`・`morph:brivla_form` とするが、その語を `zo` で引用した `zo 語` でも同じ食い違い（本パーサーが拒否、camxes が受理）が出ることを確かめる。出なければ、本パーサーの BRIVLA が語の途中までしか一致しないか（`morph:brivla_prefix`）を調べ、それでもなければ未分類として残す。

## 結果

### 実装適合性

camxes-py の 22,569 文すべてで、本パーサーと参照器 3 は一致した。リソース上限に達する文はない。#123 の前は、`si` で終わる語が後ろにある長い文など 7 文が、再帰の深さの上限に達していた（参照器では受理 6・拒否 1）。リソース上限は文法拒否とは区別して報告される（[RESOURCES.md](RESOURCES.md)）。

CLL の 2,155 件でも、本パーサーと参照器 3 は全件で一致した（`--oracle-all`）。

上流の参照器 4 は、22,569 文すべてで `camxes.js` と一致した。したがって、`camxes.js` は `camxes.peg` のとおりに動いている。本パーサーと camxes の差は、すべて文法の違いから来ている。

### 文法適合性（camxes-py 22,569 文）

| 本パーサー / camxes.js | 文数 |
|---|---:|
| 受理 / 受理 | 18,518 |
| 拒否 / 拒否 | 3,649 |
| 拒否 / 受理 | 134 |
| 受理 / 拒否 | 268 |

一致率は 98.2%（22,167 / 22,569）。#123 で上限に達する 7 文がなくなる前は、それを除いて 98.2%（22,160 / 22,562）だった。それより前も、上限に達する文を除いて数えている。#76 で `fragment` の選択肢の順序を上流に合わせる前は 95.9%（21,629）、#82 で ZEI・BU の結合順を直す前は 96.6%（21,800）、#75・#77 で文頭の SI と `y` を受理する前は 96.7%（21,822）、#78 で段落のない NIhO と `ku'a` を上流に合わせる前は 98.0%（22,112）、#82 で BAhE を上流に合わせる前は 98.0%（22,118）、#81 で上昇二重母音をわたり音と母音に分ける前は 98.0%（22,120）、#81 で語の中のコンマを透過させる前は 98.1%（22,137）、#81 で rafsi の並びの終わりを上流に合わせる前は 98.2%（22,151）、#81 で母音で始まる fu'ivla を受理する前は 98.2%（22,154）、#82 で SU の範囲を上流に合わせる前は 98.2%（22,157）だった。

記録当時の ilmentufa（2015 年）と現在の `camxes.js` とでも、55 文の判定が違う（当時拒否で現在受理が 46 文、その逆が 9 文）。上流の文法自体も変わってきている。

不一致 402 文の分類は次のとおりで、未分類は 0 件である。すべて差し替えで裏付けた分類（`grammar:*`）である。1 文に複数の原因がある場合は、最小化で残った1つの原因で数えている。

| 分類 | 内容 | 本パーサーだけ拒否 | 本パーサーだけ受理 |
|---|---|---:|---:|
| `grammar:intro_si_erasure` | 文頭から語を消し尽くしたあとの、何も消さない SI（`mi si si`）。上流は `intro_si_clause <- si_clause? SI_clause*` で許す。残す理由は下の「決めた方針」 | 20 | |
| `grammar:eof_comma` | 入力末尾の直前のコンマ（`mi klama,`）。上流は `EOF <- comma* !.`。残す理由は下の「決めた方針」 | 2 | |
| `grammar:gek_termset` | gek で項を直接つなぐ（`ge le gerku le mlatu gi …`）。上流の `gek_termset`。peg モードでは残す（下の「決めた方針」）。camxes モードは受理する（下の「camxes モード」） | 2 | |
| `grammar:operator_bo` | mekso の演算子どうしを BO でつなぐ（`li ci su'i je bo pi'i vo`）。本パーサーだけが受理する（#109、下の「決めた方針」）。camxes-py と CLL の例文にはない | 0 | 0 |
| `grammar:tag_selbri` | selbri の直前の tag を項にしない。上流は `tag !(!tag selbri)`。peg モードでは残す（下の「決めた方針」）。camxes モードは上流に合わせる（下の「camxes モード」） | 1 | 6 |
| `grammar:consonant_glide` | 子音の直後のわたり音（`pier`・`juel`）。上流は各子音に `!glide` がある | | 247 |
| `grammar:digit_pa` | 数字を PA として使う（`li 2`、`3`）。上流は PA と cmavo・cmevla の形に数字を含める。本文法は CLL に沿って拒否する（下の「決めた方針」）。camxes モードは受理する（下の「camxes モード」） | 70 | |
| `morph:comma_in_word` | 語の中のコンマ（`nu,iork`・`ki,uis`）。#81 で上流に合わせ、差はなくなった（下の「決めた方針」） | 0 | |
| `morph:vowel_glide` | 母音・わたり音・母音の並び（`kouan`、`.ouikis.`）。#81 で上流に合わせ、差はなくなった（下の「決めた方針」） | 0 | |
| `morph:brivla_form` | brivla の形の判定（`clause`・`bisyjoijau`・`also`）。#81 で上流に合わせ、差はなくなった（下の「決めた方針」） | 0 | |
| `morph:brivla_prefix` | 本文法の BRIVLA が cmevla の途中まで（`maindleis` の `mai`）一致し、語が分かれる（`coi .maindleis.`、固定コーパスでは `doi .maindlis.`）。#81 で上流に合わせ、差はなくなった（下の「決めた方針」） | 0 | |
| `morph:leading_comma` | 語頭のコンマ（`,i`）。#81 で上流に合わせ、差はなくなった（下の「決めた方針」） | 0 | |
| `grammar:erasure` | SI・SA・SU による消去の範囲（`lo sa by`、`le brodi sa brodo`、`broda brode si bu`、`da ni'o`）。camxes モードは上流に合わせる（下の「camxes モード」）。前の版の `erasure:sa` と `quote:zei_bu` を合わせた分類 | 28 | 8 |
| `erasure:su_scope` | SU が消去する範囲（`to su toi`、`co ni'o su`）。#82 で上流に合わせ、差はなくなった（下の「決めた方針」） | 0 | |
| `grammar:zei_word` | ZEI の右側の語。上流は ZEI 自身や引用の語も 1 語として取る（`da zei zei` は上流だけが受理し、`klama zei zo cu`・`mirlu zei zoi gy. headers .gy.` は本パーサーだけが受理する）。FAhO の後の ZEI（`mi fa'o zei da co`）も含む（下の「決めた方針」） | 3 | 3 |
| `grammar:y_bu` | BU の前の `y`（文字名）。上流は、空白を挟んでも読み飛ばさず、ほかの語と同じに BU・ZEI でつなぐ（`.y. bu bu` は上流だけが受理し、`klama .y. bu klama` は本パーサーだけが受理する）。camxes-py と CLL の例文にはない | 0 | 0 |
| `grammar:zo_y` | ZO の後の `y`（本パーサーは `zo y` を受理し、`zo y co` を拒否する）。残す（下の「決めた方針」）。拒否のうち 3 文は `intro_si_erasure` の差し替えでも一致する | 8 | 4 |

### 実用適合性（CLL の例文 2,155 件）

CLL の `<jbo>` 要素から例文を取り出した。省略記号「…」、省略可能な語を示す `[ ]`、構造を示す `-`・`--`、括弧書きの英語の注は取り除いた。

| 本パーサー / camxes.js | 件数 |
|---|---:|
| 受理 / 受理 | 1,864 |
| 拒否 / 拒否 | 275 |
| 拒否 / 受理 | 1 |
| 受理 / 拒否 | 15 |

本パーサーは 1,879 件（87.2%）を受理した。分母には、両方が拒否した 275 件（下記）も含む。食い違った 16 件の内訳は、`grammar:consonant_glide` 15、`grammar:intro_si_erasure` 1 で、未分類は 0 件である（差し替えで裏付けたのは 16 件）。#76 の前は 1,840 件を受理し、食い違いは 51 件（うち `grammar:fragment_order` 19）だった。#81 で語の中のコンマを透過させる前は 1,862 件を受理し、食い違いは 29 件（うち `morph:comma_in_word` 15）だった。

両方が拒否した 275 件は、多くが文の一部だけを示した例（`mi djuno le du'u` のように途中で切れている）、誤りを示すための例、`b1 balsoi s2` のような表記である。個別には分類していない。上の正規化が文を壊して拒否させた例があり得るが、件数は確かめていない。

## 決めた方針

### 文頭の SI と `y`（#75・#77）

- **何も消さない SI で始まる文（#75）: 上流に合わせた。** CLL 21 章の字句処理の手順（Step 2）では、SI による消去は文法の解析より前に行う。文頭の `si` は消す語がないだけで、消去の結果は空であり、残りの文の解釈を変えない。上流 camxes も `intro_si_clause` で許す。拒否する根拠が CLL にないので、`intro_null` の末尾に `(SI spaces?)*` を足した。SU が文頭までを消したあとの SI（`mi klama su si`）も同じ扱いになる。
- **文頭の `y`（#77）: 上流に合わせた。** CLL 19 章（Hesitation: Y）は「`.y.` は文法上の意味を持たず、語の途中を除けば文のどこにでも現れうる」とし、21 章の Step 4 も Y を文法に関わらない語として扱う。本文法は文中の `y` を `spaces` で許すのに、文頭の `initial_spaces` だけが `y` を許していなかった。`intro_null` の先頭を `(initial_spaces / !ybu y+ !BU !h !nucleus)*` にした。`!BU` は上流にないが、`ybu`（`y` の後に間を置かない BU）を文頭でも BY の語として読むために足した（上流の `ybu <- Y space_char* BU` は `y` と `bu` の間に間を求めない。本文法の `ybu` は `Y_clause` を使うので間を求める）。`initial_spaces` 自体は変えていないので、`zo` の直後などほかの場所の挙動は変わらない。
- **語を消し尽くしたあとの SI（`grammar:intro_si_erasure`）: 残した。** 上流の `intro_si_clause` は `si_clause?` も含み、`mi si si`（`mi` を消し、2 つ目の `si` は何も消さない）を受理する。これを `intro_null` に入れると、#123 の前の実装では、`si_clause` が文頭から最後の SI の候補まで語ごとに再帰した。そのため camxes-py の 701 バイトの文（`i bazaku abu tirna …`。`toldarsi` の `si` が候補になる）が再帰上限（#45）に達し、受理から拒否に変わった。対象は消去の試験用に作られた 21 文（camxes-py 20、CLL 1）だけなので、資源上限を守るほうを優先した。#123 で SI の範囲を再帰せずに求めるようにした後は、まだ試していない。
- 変更前後の CLI（`--ast`）で camxes-py の全 22,569 文を比べると、両方が受理する 18,226 文のうち AST が変わったのは 2 文（`.y. su`、`.y. le ca nuncasnu cu na snadu su su`）で、受理から拒否に変わった文はない。どちらも文頭の `.y.` を `su` が消す語としてではなく、文頭の空白として読むようになった。本パーサーだけが受理する文は 1 文増えた（`si .eduard. …`。文頭の `si` を許したことで、既存の `grammar:consonant_glide` の差が表に出た）。

### 子音の直後の `h` と、わたり音（#79）

- **子音の直後の `h` は拒否する（camxes に合わせた）。** CLL 3.3 は、アポストロフィ（`h` はその代わりの文字）を母音どうしのあいだを滑らかにつなぐためだけに置くとしている。本文法では cmevla の中でだけ子音の直後の `h` を許していた。`cmevla_char` の子音に `!h` を足し、`shapr`・`la .thed.` を拒否する。camxes-py の 7 文は「両方拒否」に移った。CLL の例文の判定は変わらない。
- **子音の直後のわたり音は受理のまま残す（peg モード。camxes モードは上流に合わせて拒否する）。** CLL 自身の例文がこの形の名前を使っている（`kuark`・`.kuot.`・`.apasionatas.`・`kuzNIETsyf.`・`.albeinias.`・`niuz.`）。CLL の例文で `grammar:consonant_glide` に分類された 15 件（#81 で語の中のコンマを透過させる前は 13 件）は、どれも本パーサーだけが受理した。camxes に合わせると、これらを拒否することになる。`differences.tsv` の `grammar:consonant_glide` の行は、この判断を CI で守る。

### 上昇二重母音（#81）

**判定を上流に合わせた。** 本文法は `ia`〜`uu` の上昇二重母音を `diphthong` に入れていた。そのため `kouan`・`meiin`・`.ouikis.` では `ua`・`ii`・`ui` が核になった。すると直前の `o`・`e` は `vowel` の `!nucleus` で母音として成り立たず、語全体が拒否されていた。

CLL 3.4 は 16 の二重母音を挙げる。そのうち `ia`〜`uu` の 10 個（わたり音が前に来るもの）は、単独の語と名前・借用語にだけ使うとしている。同じ節は `meiin.` と `mei,in.`（`ei` と `i`）、`me,iin.`（`e` と `ii`）を、別の名前としてどちらも例に挙げる。つまり `meiin` は受理すべき語である。

上流 camxes は上昇二重母音を核に入れず、`i`・`u` をわたり音として次の母音に付ける。規則は `diphthong <- (a i !i / a u !u / e i !i / o i !i) !nucleus` と `glide <- (i / u) &nucleus` である。本文法も同じ形にし、`diphthong` は `falling_diphthong` と同じにした。

この形では `meiin` を `me` と `iin`（わたり音 `i` と母音 `i`）に分けて読むので、CLL の音節の分け方（`ei` と `i`）とは違う。ただし cmevla は AST の不可分の葉なので、音節の分け方は判定にも AST にも現れない。

- `kouan`・`meiin`・`.ouikis.`・`iii` を受理する。`ii`・`ua` などの cmavo はわたり音と母音として読むので、判定は変わらない。
- **受理から拒否に変わる語がある。** `'` の直後の上昇二重母音（`la .a'iak.`・`la .e'uul.`・`mi snugi'ui`）は、`h <- comma* ['hH] &nucleus` の核にならなくなった。そのため、それまで受理していた語を拒否する。上流 camxes も拒否する。CLL 3.4 は上昇二重母音を名前・借用語に使うとしているので、この判断には CLL から外れる余地がある。camxes-py にはこの形の語を含む文（`li'iu`・`.isemu'iob`）があるが、どれも変更前から拒否である。camxes-py と CLL の例文のどちらでも、受理から拒否に変わった文はない。`i'ia`・`aiia` は変更前から拒否で、変わらない。
- 語の中のコンマ（`mei,in`、`morph:comma_in_word`）は別の差で、次の「語の中のコンマ」で扱った。
- camxes-py では 17 文が拒否から受理に変わり、`morph:vowel_glide` の差はなくなった。CLL では 1 件が受理に変わった。

### 語の中のコンマ（#81）

**上流に合わせ、コンマをすべての文字の前で読み飛ばす。** CLL 3.3 はコンマを「語の中の音節の区切り」とし、休止としては読まない。CLL 3.4 は `mei,in.` と `me,iin.` を別の名前として挙げる。つまりコンマは音節の切れ目を示すだけで、語の形を変えない。本文法は、コンマを `onset` の前など一部の位置でだけ許していた。そのため `la nu,iork.`・`ki,uis` のように母音の前や母音の間に置いたコンマで語全体を拒否していた。上流 camxes は各文字を `comma* [x]` とし、どの文字の前でもコンマを読み飛ばす。本文法も母音・子音・`y`・`h`・強勢母音の各文字を `comma* [x]` にし、`onset` と `y_or_h` にあったコンマの選択肢を除いた。

- `la nu,iork.`・`la me,iin.`・`cidj,r,spageti`・`ba,'e da` を受理する。`ka,ar`・`k,l,a,ma`・`c,u` は変わらず拒否する（コンマを除いた形が語として成り立たない）。
- **受理から拒否に変わる入力がある。** コンマは禁止された子音の対・三重子音（`forbidden_pair`・`forbidden_triple`）や子音のクラスタを分けなくなった。そのため、`s,s`・`nond,ja`・`la ban,tc.`、brivla の `tosmab,ru`（コンマを除くと `tosmabru`）は、受理から拒否に変わる。上流 camxes と CLL 3.3 では、コンマは語の形を変えないので、拒否は上流と同じ判定である。camxes-py と CLL の例文には、この形の文はない。適合性コーパスにこれらの例を固定した。
- AST では、前に付いたコンマが語の葉の範囲に入る（`mi,klama` の gismu は `,klama`、文頭の `,oi` の UI は `,oi`）。上流と同じ PEG による結果である。
- **語頭のコンマ（`morph:leading_comma`）も上流に合わせた。** #81 の当初の方針では語頭のコンマを拒否のまま残す予定だった。ところが文中の `mi ,klama` は変更前から受理していた（`spaces` のコンマ）。文頭の `,oi` だけを拒否する理由がないので、すべての位置で透過させた。文頭の `,oi mi cortu`・`,i` を受理する。
- 語の境界に置いたコンマ（`mi,klama`）は前から受理で、判定は変わらない。ただし `,klama` が `klama` と同じ gismu として読めるようになったので、AST の葉が fuhivla から gismu に変わる（適合性コーパスで確かめた）。`brod,a` も GOhA の `brode` 型の例外として読むようになった。
- 入力末尾のコンマ（`grammar:eof_comma`）は残す（下の「文法の小さな差（#78）」）。末尾のコンマの後には文字がないので、各文字の `comma*` では読まれない。
- camxes-py では拒否から受理に変わった文が 42 文、CLL では 17 件あった。受理から拒否に変わった文はない。`morph:comma_in_word`（22 + 15）と `morph:leading_comma`（6）の差はなくなった。コンマが外れて表に出た `grammar:consonant_glide` の差は、camxes-py で 14 文、CLL で 2 件増えた。
- 本パーサーの手書きの高速経路（母音列の DP・子音の対・Trie による cmavo 分類・ZEI と `h` の消去前判定）も、コンマを読み飛ばすようにした。音韻の規則関数と独立 PEG 参照器の全数照合（`audit_phonology_peg.py`）に、コンマを含む 2 つの字母を足して確かめた。
- 旧版との差分監査（`differential_audit.py --mode legacy`）では、語の開始規則（`StartRule` 6）の差も 566 件出た。これまで台帳は `lojban_text`（開始規則 0）の差だけを載せていたので、台帳を全 7 開始規則に広げた。どの開始規則の行も、独立 PEG インタプリタとの一致を確かめてから載せる。

### rafsi の並びの終わり（#81）

**上流に合わせた。** 本文法は、上流にない 3 つの形を rafsi の並びの終わりとして認めていた。

- `CVV_final_rafsi` の二重母音の形（`consonant stressed_diphthong`）。
- `rafsi_string` の、単独の `short_final_rafsi`。
- `lujvo` の `stressed_brivla_rafsi (brivla_core / short_final_rafsi)`。強勢のある rafsi の後に、gismu や CVV rafsi を続ける形である。

前の 2 つは、後ろの語と切れた CVV を語の終わりとして読む。

- `lai` を rafsi の並びと読むので、`clause`・`klaisa` は slinku'i の判定（`k` と `lai`）で拒否されていた。
- `bisyjoijau` は `bisyjoi` で、`.maindleis.` は `mai` で語として切れていた。

3 つ目の形は、強勢が最後から 2 番目にない語を lujvo として受理していた（`mi zbAxe'o`・`mi klAmyxe'o`）。CLL 4.3 では、brivla の強勢は最後から 2 番目の音節に置く。前の 2 つを除くと、この形が `mi tanxOixe'o` などにも届くようになるので、一緒に除いた。

CLL 4.7 によると、slinku'i の判定は「CV の cmavo を前に付けた形が lujvo の形にならない」ことである。`pa` と `klaisa` を付けた `paklaisa` は lujvo と cmavo の並びで、lujvo の形ではない。そのため `klaisa` は正しい fu'ivla である。

上流 camxes の各版では、変えた 3 点は次のとおりである。本文法もこの 3 点を同じにした（`rafsi_string` の残りの形は上流と違う）。

- 最後の CVV rafsi は `consonant stressed_vowel h &final_syllable vowel` の形だけ。
- 最後の短い rafsi は、強勢のある rafsi の後にだけ置く。
- `lujvo` の最後は `brivla_core` だけ。

二重母音で終わる lujvo（`zbasai`・`bavgaupei`）は、これまでどおり `brivla_core` の `stressed_brivla_rafsi short_final_rafsi` で読む。

- camxes-py では 3 文が拒否から受理に変わった（`relative clause`・`bisyjoijau`・`coi .maindleis.`）。受理から拒否に変わった文はない。CLL の例文の判定は変わらない。
- jbovlaste の 22,776 語で、main と判定を比べた。受理から拒否に変わった語はなかった。拒否から受理に変わった語は次のとおりで、前の 2 つの形が先に語を切っていた lujvo である（`bavgaupei`・`cmeveigau`・`dubmaurai` など）。

  | 開始規則 | 拒否から受理 |
  |---|---:|
  | `lojban_text` | 60 |
  | `brivla` | 89 |
  | `lujvo` | 29 |
  | `fuhivla` | 60 |

- **受理から拒否に変わる入力がある。**
  - 強勢の位置を書いた語で、強勢が最後から 2 番目にないもの: `zbaSAI`・`mi zbaSAI`・`mi blomOi`・`mi zbAxe'o`・`mi tanxOixe'o` など（上流と同じ）。
  - 前の形で語の途中が切れていて受理していたが、CLL に基づく既存の方針で拒否されるもの:
    - fu'ivla に `y` を含めない（CLL 4.7）: `mi cnejEibaxy`。
    - cmevla に、母音の後の `la`・`lai`・`doi` を含めない（CLL 4.8）: `clalaiLap`・`coi .xlecaudoir.`。

    上流はこれらを受理する。
  - 無作為に作った 60,000 語の標本で main と比べると、受理から拒否は 123 件だった。その標本で上流が受理するのは `clalaiLap` の 1 件だけである（標本の外の件数ではない）。
- 拒否から受理に変わった入力には、`mi doicaidox` のように `doi` と、間を置かない cmevla に分かれるものがある（上流は拒否）。これは `mi doidox` を受理する既存の差と同じ種類である。
- 母音で始まる fu'ivla（`also`）は、下の別の節で扱う。

### fu'ivla の「最初の 5 文字」の数え方（#81）

**上流に合わせた。** CLL 4.7 によると、fu'ivla は「最初の 5 文字」に子音連続を含む。本文法の `has_cluster_in_5` は、文字を `consonant / vowel` で数えていた。`vowel` は二重母音の始まりでは成功しないので、二重母音を含む語では数えられず、`kautsni`（`ts` は 4・5 文字目）・`caungau` などを拒否していた。文字の規則 `a / e / i / o / u` で 1 文字ずつ数えるようにした。

- jbovlaste の 22,776 語で、main と判定を比べた。受理から拒否に変わった語はなかった。拒否から受理に変わった語は次のとおりである。

  | 開始規則 | 拒否から受理 |
  |---|---:|
  | `lojban_text` | 976 |
  | `brivla` | 942 |
  | `lujvo` | 12 |
  | `fuhivla` | 930 |

  `lojban_text` の 976 語のうち、975 語は上流も受理する。残りの `uitkipedia` は、子音の直後のわたり音を認める既存の差（`grammar:consonant_glide`、#79）である。
- 無作為に作った 60,000 語の標本では、2,378 語が拒否から受理に変わった。上流もすべて受理する。受理から拒否に変わった語はない。
- **短い rafsi の直後の fu'ivla。** 上流は、短い rafsi の直後が fu'ivla なら lujvo と読まない（`!any_extended_rafsi`）。CLL 4.6 でも、fu'ivla は `zei` で複合する。本文法にはこの否定がなく、`kiryceispageti` を 1 語の lujvo と読んでいた。fu'ivla と認める語が増えると影響が広がる（`mi goi tinytifraidloi` を拒否し、`tinytifraidloi` を 1 語の lujvo と読む）ので、`initial_rafsi` に `!fuhivla` を一緒に加えた。
- **受理から拒否に変わる入力がある。** `kiryceispageti` のように、`y` を含み fu'ivla で終わる語である。この形を狙って作った 400,000 件で main と比べた。

  | 変化 | 件数 | うち上流が受理 |
  |---|---:|---:|
  | 拒否から受理 | 33,817 | 33,761 |
  | 受理から拒否 | 9,947 | 183 |
  | 受理のまま AST が変わる | 6,282 | 6,280 |

  受理から拒否に変わり上流が受理する 183 件（`gigyjusxlaupfre` など）は、次の 2 つの既存の差による。main は、上流とは違う rafsi の分け方で受理していた。
  - 語頭の子音の 3 連（134 件、#114）: 本文法は `sxl`・`zdj`・`cts` などを語頭に認め、上流は認めない。文法のこの部分を上流の形に差し替えると、134 件とも受理される。
  - SA による消去（49 件）: `sa` を含む語が cmavo に分かれ、SA の範囲の差（今の分類では `grammar:erasure`）が出る。
- camxes-py と CLL の例文の判定は変わらない。
- 上の「rafsi の並びの終わり」の変更で拒否に変わっていた `mi nAIspocaungau` は、`nAIspo`（lujvo）と `caungau`（fu'ivla、`ng` は 4・5 文字目）に分かれて再び受理される。語の分け方は上流と同じである。
- **既存の必須テストの期待値に触れる。** `tests/integration_tests.rs` の H11 は、`mi baunklama` を「n の連結子は r の前だけ」という理由で拒否としていた。`baunklama` は lujvo ではないが、CLL 4.7 の fu'ivla の条件は満たす。
  - `nk` は 4・5 文字目にあり、語は母音で終わり、`y` を含まない。
  - `nk` は語頭に立てないので、`bau` と `nklama` に分かれない。
  - 上流も受理する。

  H11 は「`lujvo` としては拒否」の検査に改め、`fuhivla` と `lojban_text` で受理することを別に検査する。

### 母音で始まる fu'ivla（#81）

**上流に合わせた。** CLL 4.9 は、母音で始まる語を「cmavo・fu'ivla・cmene のいずれか」とし、母音で始まる fu'ivla を認める。本文法の `onset` は空になれなかったので、`also` などをすべて拒否していた。`onset` の最後に、上流と同じく空の形（`!consonant !glide`）を加えた。

- 母音が直接並ぶ語（`keasna`）は、`vowel` の `!nucleus` により、これまでどおり拒否する。
- 母音で始まる語の前には休止が要る（CLL 4.9）。`mialsa` は、`post_word` の `!nucleus` により、これまでどおり拒否する（上流も拒否）。
- gismu は子音で始まる形だけである。lujvo の途中では、`y'` の後に母音で始まる fu'ivla が続く形（`gimy'inda`）を上流と同じく受理する。

1 つ前の「最初の 5 文字」の変更の後と比べた。受理から拒否に変わった入力と、受理のまま AST が変わった入力はなかった。

| 入力 | 拒否から受理 | うち上流が受理 |
|---|---:|---:|
| jbovlaste の 22,776 語（`lojban_text`） | 471 | 466 |
| camxes-py の 22,569 文 | 3 | 3 |
| CLL の例文 2,155 件 | 0 | |
| 母音で始まる語を狙って作った 400,000 件 | 54,248 | 53,880 |

表の外では、SU の範囲が変わる入力がある。`fa'o also su dilauo` は、`also` が語になって SU が `fa'o` まで消去するため、受理から拒否に変わる（上流は受理）。子音で始まる `fa'o klama su dilauo` は前から拒否で、SU の範囲の差（`erasure:su_scope`）である。どちらも、下の #82 の変更で SU が `fa'o` を越えなくなり、受理に戻った。

上流が拒否する jbovlaste の 5 語（`abniena`・`alminiu`・`anmonia`・`e'urfausiace'a`・`imperia`）は、子音の直後のわたり音を認める既存の差（#79）である。400,000 件のうち上流が拒否する 368 件は、同じ差か、子音の直後の `'` と語頭の子音の 3 連（#114）の差である。jbovlaste では、`fuhivla` で 451 語、`lujvo` で 15 語、`brivla` で 466 語が拒否から受理に変わった。

### 語頭の子音の 3 連と、子音の直後の `'`（#114）

- **`sxl`・`sxr` で始まる語は拒否する（上流と同じ）。** CLL 4.7 は、語頭の長い子音連続について、隣り合う各組が語頭に立てる組であることを求める。本文法の `initial_triple` は後ろの組だけを調べる。`initial_triple` が認める 46 個のうち、前の組が語頭に立てないのは `sxl` と `sxr` だけなので、`brivla_head` に `!(s x)` を加えた。
- **語中の `sxl`・`sxr` は受理のまま残す（上流に合わせない）。** CLL 4.7 は、語頭でない子音連続には語頭の条件が要らないと明記している。`alsxla`・`klansxla` を受理する（上流は拒否）。lujvo の `y` に続く fu'ivla の頭は語頭と同じに扱う（`gigysxlaupfre` は拒否、上流と同じ）。
- **語頭の `zdj`・`sts`・`cts` などは受理のまま残す（上流に合わせない）。** 上流は破擦音（`tc`・`ts`・`dj`・`dz`）の前に子音を認めないが、`zd` と `dj` のような組み合わせは CLL 4.7 の条件に反しないので、既存の受理を狭めない。条件を満たす 3 連をすべて受理するわけではない（`tskaila` は前から拒否）。
- **子音の直後の `'` は拒否する（上流と同じ）。** CLL 3.3 では、`'` は母音の間に置く。cmevla は #79 で直してあり、brivla の `spal'ama` が残っていた。`coda` に `!h` を加えた。

母音で始まる fu'ivla の変更の後と比べた。括弧内は、そのうち上流が受理する件数である。

| 入力 | 受理から拒否 | 拒否から受理 | 受理のまま AST が変わる |
|---|---:|---:|---:|
| jbovlaste の 22,776 語（すべての語の開始規則） | 0 | 0 | 0 |
| camxes-py と CLL の例文 | 0 | 0 | 0 |
| 語頭の 3 連と `'` を狙って作った 400,000 件 | 69,348（0） | 1,225（1,225） | 3,746（3,746） |
| 語中の `sx` と `'` を狙って作った 400,000 件 | 35,658（5） | 3,764（2,808） | 5,289（3,889） |

- 拒否から受理に変わったものと AST が変わったものは、`gigyjusxlaupfre`・`basxrictso'axa` のように、`sx` で始まる語に分けなくなり、全体や別の位置で読むようになったものである。
- 上流が受理するのに拒否に変わる 5 件は、`zo coi'aisxrepsu` のような入力である。上流は「最初の 5 文字に子音連続を含む」条件（CLL 4.7）を持たず、`coi'aisxrepsu` を 1 語の fu'ivla と読む。

### `fragment` の選択肢の順序（#76）

**上流に合わせた。** 本文法は `quantifier`・`NA_clause` を `terms`・`prenex` より先に試していたため、`ro da` では `ro` だけが量化子として成功し、残りの `da` で段落全体が失敗していた。CLL の BNF では fragment は `prenex | terms [VAU] | ek | gihek | quantifier | NA | relative-clauses | links | linkargs` の選択で、`ro da`（`terms`）・`naku`（`terms`）・`re gerku`（`terms`）はどれも断片として正しい。拒否は PEG の順序付き選択による意図しない副作用と判断し、選択肢を上流と同じ順（`prenex`・`terms` を先）に並べ替えた。`grammar:fragment_order` に分類されていた 181 文がこの分類から消えた。そのうち 171 文は camxes と判定が一致するようになり（「拒否 / 受理」は 680 → 509）、残る 10 文は、ほかの原因による差として別の分類に移った（分類の移動であり、判定は拒否のまま）。本パーサーだけが受理する文は増えていない（#76 の前後で「受理 / 拒否」は 260 のまま。その後 #79 で 253 になった）。変更前後の CLI（`--ast`）で camxes-py の全 22,569 文を比べると、両方が受理する 18,226 文のうち AST が変わったのは 1 文だけだった（`lu … i su'o le valsi ba'o`。省略された `li'u` の前の断片が、`su'o` だけの量化子から `su'o le valsi ba'o` の項に変わり、引用が文末まで延びる。どちらも文法上ありうる解析で、新しい解析は上流と同じ順序による）。適合性コーパスでは判定と AST ハッシュは変わらず、選択肢を試す順が変わったため 4 件の作業量 `work` だけが変わった。

### 文法の小さな差（#78）

- **段落のない NIhO（`niho_only`）: 上流に合わせた。** CLL 21 章の BNF は `text-1 = [(I …) … | NIhO … #] [paragraphs]` で、NIhO の後の `paragraphs` は省略できる。`text_1` の NIhO の選択肢を `NIhO_clause+ free* su_clause* paragraphs?` にした。段落の後に続く NIhO（`paragraphs` の中、`mi klama ni'o`）は BNF でも後ろに `paragraphs` を要するので変えていない。
- **`ku'a` の selma'o（`selmao:kuha`）: 上流に合わせた。** CLL 14 章は `ku'a` を集合の共通部分を表す JOI として挙げ（`A ku'a B`）、`lo'i ricfu ku ku'a lo'i dotco cu cmalu` の例がある。本文法は VUhU に入れていたので JOI に移した。selma'o 表（`src/selmao_generated.rs`）を生成し直し、FIRST 集合の契約（`grammar/first_contract.json`）の JOI・VUhU の式を更新した。ゲートが見る語（SA・SI・SU・BAhE・BU・ZEI・ZOhU）と cmavo の語の集合は変わらず、FIRST 表（`src/first_generated.rs`）も変わらない。この分類は語の規則（`external_diff.py` の `classify`）だったので、その規則も外した。互換性の差：`ku'a` を VUhU の演算子として使っていた数式（`li ku'a re ci`、`li pa su'i ku'a re ci`）は、受理から拒否に変わる（camxes も拒否する）。camxes-py と CLL の例文には、この使い方の文はない。演算子の間に置く `li re ku'a ci` は、JOI として受理のまま。
- **入力末尾のコンマ（`eof_comma`）: 残した。** CLL 3 章はコンマを「語の中の音節の区切り」とし、休止としては読まないとする。末尾のコンマの後には区切る音節がないので、書記として成り立たない。文中のコンマは従来どおり空白の前で許す。
- **gek で項を直接つなぐ形（`gek_termset`）: 残した。** CLL 21 章の BNF の `termset` は `NUhI # gek terms /NUhU#/ gik terms /NUhU#/` で、`nu'i` を要する。上流の `gek_termset` は BNF にない拡張である。
- **selbri の直前の tag（`tag_selbri`）: 残した。** CLL 21 章の BNF の `term` は `(tag | FA #) (sumti | /KU#/)` で、tag の後の `ku` は省略できる。上流の `tag !(!tag selbri)` は BNF にない制限である。どちらの読みが CLL の YACC 文法（LALR(1) による省略の解決）と一致するかは確かめていないので、BNF に沿った現在の挙動を残し、差を固定コーパスで守る。
- 変更前後の CLI（`--ast`）で camxes-py の全 22,569 文を比べると、両方が受理する 18,226 文で AST の変化は 0、受理から拒否に変わった文は 0 だった。本パーサーだけが拒否する文が 6 文（`ni'o` 5、`ku'a` 1）減り、本パーサーだけが受理する文は増えていない。

### BO による演算子の接続（#109）

**CLL の BNF に合わせた。** CLL 21 章の BNF は `operator-1 = operator-2 | guhek operator-1 gik operator-2 | operator-2 (jek | joik) [stag] BO # operator-1` である。BNF の選択に順序はないが、PEG は書いた順に試す。本文法と上流は `operator_2` だけの選択肢を先に置いていたので、BO の選択肢は決して成功しなかった。本文法では、ほかの BO の規則（`sumti_3`・`selbri_5` など）と同じく `operator_2 ((jek / joik) stag? BO_clause free* operator_1)?` にした。
- `li ci su'i je bo pi'i vo`・`li ci su'i joi ba bo pi'i vo` を受理する。上流は拒否する。
- `gu'e … gi …` の後ろには BO でつなげない（`li ci gu'e su'i gi pi'i je bo vu'u vo` は拒否）。BNF の `guhek` の選択肢に BO がないためである。

### 数字を PA として使う文（#80）

**拒否のまま残す（camxes に合わせない）。** CLL 18.2 は、数を「10 個の数字それぞれの cmavo と、それを並べた複合 cmavo」として定めている（`li re`、`pa no`）。アラビア数字（`2`）を PA として使う規定はない。CLL の例文 2,155 件にも、数字を PA として使う文はない（数字を含むのは 12 章の `b1 balsoi s2 b2 b3` のような項の位置の表記だけで、これはロジバンの文ではない）。上流 camxes の数字は、CLL の外にある拡張である。受理すると、cmavo の形（上流の `zifcme` の `digit`）と PA の両方に数字を加えることになり、語の形の規則が広がる。`differences.tsv` の `grammar:digit_pa` の行（`li 2`、`3`）は、この判断を CI で守る。数字を受理する必要があれば、利用者の需要を示したうえで別の Issue で扱う。

### 引用・ZEI・BU の結合順（#82）

CLL 21 章の前処理の順序に合わせた。第 2 段階で `zo`・`zoi`・`lo'u … le'u` の引用を 1 つのトークンにし、第 4 段階で ZEI が語を結合してから、BU が直前のトークンに付く。
- `zei_clause`・`bu_clause` の先頭の語（`zei_base`）に、引用全体（`quote_word`）を許した（`zo da bu`、`lo'u le'u bu`、`zoi zoi zoi bu`、`zo irk zei seljmaji`）。
- ZEI の次の語も、引用なら引用全体を 1 語とする（`broda zei zo bu`、`broda zei lo'u da le'u`）。camxes は ZEI の次を 1 語に限るので、camxes-py の 2 文（`klama zei zo cu`、`mirlu zei zoi gy. headers .gy.`）は本パーサーだけが受理する。
- 閉じていない引用（`broda zei lo'u da`、`lo'u zei da`）や、引用する語のない `zo`（`broda zei zo`）は、ZEI・BU の語にしない。第 2 段階が ZEI より先に引用を探すからである。
- ZEI の次の語には BU も来てよい（`da zei bu`）。BU と ZEI は交互に何度でも続けられる（`da bu zei da`）。
- `post_clause` が後ろの ZEI・BU を見る先読みは、その ZEI・BU 自身の後ろを見ないようにした（`ZEI_clause <- pre_clause ZEI`、`!(pre_clause BU)`）。前は `da zei bu` の ZEI が「後ろに BU があるので ZEI ではない」と扱われ、`da` が単独の項になっていた。
- SI は ZEI・BU の複合語を 1 つの単位として消す（`mi da zei de si`、`broda zei zo bu si`、`da zei da bu si`）。`zei_clause` の後に BU が続くときは、より長い `bu_clause` に任せる（`erasable_clause` の `zei_clause !BU`）。前は `da zei da bu si` で `zei_clause` が `da zei da` で確定し、残った `bu` で SI が失敗していた。

**CLL との差として残すもの。** CLL 21 章は、SI・SA・SU の消去を第 2 段階、FAhO による終了を第 3 段階で行い、どちらも ZEI・BU の結合（第 4 段階）より前に置く。本文法は 1 回の PEG 解析で、消去と終了を ZEI・BU の結合の後に扱う。消去の範囲を複合語の単位で決める従来の模型を変えず、前処理の段階を別に設けないためである。このため、次の文は CLL の順序と判定が違う。
- `broda zei zo bu si` は受理する（CLL の順序では SI が `zo bu` を消し、`broda zei` が残るので拒否）。
- `broda brode si bu`（camxes-py）は拒否する（CLL の順序では SI が `brode` を消してから BU が `broda` に付くので受理）。本文法では、消された語の前の語に BU は付かない。`da de si zei klama` や `mi ba'e da si bu cu klama` のような ZEI・BAhE を伴う形も同じである。
  - 上流と同じく `zei_base` に `si_clause?` を加えれば受理できる。試作では、camxes-py と CLL の例文 24,724 文のうち受理に変わったのは上の 1 文だけで、別の 1 文（`toldarsi` を含む長い文）が再帰上限に達して失敗した。SI の走査の再帰が文の長さに比例して深くなる問題（#123 で解消）が、この変更で悪化するためである。無作為な 200,000 文では 893 文が受理に、8 文が拒否に変わった。得るものが小さいので採らなかった。`zei_base` から SI の走査を呼ぶと語ごとに再帰するので、見直すなら、再帰しない実装が前提になる。
- `mi fa'o zei da co`（camxes-py）は拒否する（CLL の順序では FAhO で文が終わるので受理）。本文法では `fa'o zei da` が先に 1 つの複合語になる。

`da zei zei` と `le lojbo zei zei seljmaji …`（camxes-py）は、CLL の記述から判定が決まらないので変えていない。CLL の `any - (ZEI - any)` の `any` に ZEI 自身が入るかが書かれていないからである。本文法は ZEI の次の語に ZEI を許さず、camxes は許す。

SA の範囲（`grammar:erasure`）は、CLL 21 章自身が「形式化が難しい」としているので、peg モードでは本文法の定義のまま残す。camxes モードは上流に合わせる（下の「camxes モード」）。

**ZO の後の `y`（`grammar:zo_y`）: 残した（#82）。** CLL 21 章の第 2 段階は、`zo` の直後の「Lojban の語」を 1 つのトークンにすると定める。`y` は selma'o Y の cmavo なので、本文法の `zo y` は `y` を引用する。`y` を前の語に吸収するのは第 4 段階で、引用より後である。このため `zo y` は受理し、`zo y co` は `co` が余るので拒否する。上流は `y` を空白と同じに扱って `zo` の後でも読み飛ばすので、`zo y` は引用する語がなく拒否し、`zo y co` は `co` を引用して受理する。CLL 19 章 10 節・16 節も、`zo` は次の語をどんな語でも引用するとしている。一方、19 章 14 節は `.y.` を「文法上の意味がなく、どこにでも現れてよい」とも書いているので、上流の読みにも根拠はあるが、引用と処理の順序を直接定めた記述に従う。

**SU の範囲（`erasure:su_scope`）: 上流に合わせた（#82）。** 本文法の SU は、文の先頭までのすべてを消していた。上流と同じく、直前の NIhO・LU・TUhE・TO の後ろまでを消すようにした。FAhO も越えない。
- `to do klama su toi`・`mi cusku lu do su coi li'u`・`tu'e do su mi klama tu'u` は、括弧や引用の中だけが消えて受理に変わる。`co ni'o su` は、`co` が残るので拒否に変わる。
- **CLL との違い。** CLL の中でも記述が分かれる。19 章 13 節は、`su` が文全体を消すと書く（前の版に近い）。21 章は、直前の NIhO・LU・TUhE・TO までを、その語自身も含めて消すと書く。上流は 21 章と同じ所で止まるが、その語は残す。21 章の書き方では、引用や括弧の中だけをやり直せない（`lu do su coi li'u` の `lu` が消え、`li'u` が余る）ので、上流に従った。
  - このため、21 章の読みでは正しいが拒否に変わる文がある。`da ni'o su .i do`（21 章では `da .i do`）と `mi klama tu'e su`（同 `mi klama`）で、どちらも上流は拒否する。
  - `su` を重ねても、NIhO などより前は消せない。`co ni'o do su su mi klama` は拒否に変わる（上流も拒否する）。
- SU の後に何も続かない `da ni'o su`・`tu'e su` は受理のまま残す。CLL 21 章（`ni'o` ごと消す）でも上流でも正しい。SU のない `da ni'o`・`tu'e` は、CLL の BNF のとおり前から拒否で、上流だけが受理する。
- ZEI・BU の複合語の中の語（`ni'o bu`）と、SI で消された語（`to si`）では止まらない。上流は `mi to si da su do` の `to` で止まり、拒否する。
- SA で消された語では止まる。`mi klama to do sa mi su do`、`mi klama ni'o do sa mi cadzu su mi klama`、`mi klama lu do sa mi cadzu su mi klama` は受理から拒否に変わる（上流は受理）。左から順に消す CLL 21 章の読みでも正しい文だが、作業量のために受け入れない。SU の範囲の各語で SA を探すと、SU の後ろに SA があるだけで作業量が語数の 2 乗以上で増えるので、この形は受け入れない。

前の版と比べた。無作為な文は、SU と、消去・引用・括弧の語を多く混ぜて作った。括弧内は、そのうち上流が受理する件数である。

| 入力 | 受理から拒否 | 拒否から受理 | 受理のまま AST が変わる |
|---|---:|---:|---:|
| camxes-py と CLL の例文 24,724 文 | 2（0） | 1（1） | 2 |
| 無作為な 200,000 文 | 31,579（1,356） | 4,155（4,141） | 32,260（31,462） |

- 上流が受理するのに拒否に変わる 1,356 件のうち 1,180 件は、`da ni'o to su` のように、中身のない `ni'o`・`tu'e` が残るものである（文法をそこだけ差し替えると受理する）。残りの 176 件は、SI の後の BU、`su zei`、SA などを含む文で、前は SU がその手前まですべて消していたので受理していた。
- 受理のままの文は、SU の前の語が消されずに残るので、AST が変わる。
- 入れ子になった括弧や引用は、前は一度に消えていたが、再帰上限に達するようになった。`lu su` は 13 回、`tu'e su` は 30 回、`to su` は 117 回の繰り返しで達する（SU のない `to da` の入れ子も 11〜15 回で達する）。
- SU が途中で止まると、その前の部分をふつうに解析するので、作業量は前の版より増える。SA のない文では、多くは前の版の 2〜4 倍以下だが、`to toi` を重ねて `ba'e broda su` を続けた文のように約 15 倍になる例もある。SU が止まる位置の後ろに SA があると語数の 2 乗以上で増えていた問題は、#122 で解消した。

**BAhE（`erasure:bahe`）: 上流に合わせた（#82）。** CLL 19 章によれば、BAhE は次の語を印づける。本文法の `BAhE_clause <- BAhE post_clause` は、BAhE 自身が後ろの指標語を取り込んでいた。そのため `ba'e .ui` では `.ui` が `ba'e` の指標語になり、印づける語がなくなって拒否していた。上流の `BAhE_post <- si_clause? !ZEI_clause !BU_clause` と同じく、BAhE は指標語を持たず、直後に SI による消去を挟めるようにした（`BAhE_clause <- BAhE spaces? si_clause? !ZEI_clause !(pre_clause BU)`）。camxes-py の `ba'e .ui` と固定コーパスの `ba'e da si da` は受理に変わり、上流と一致する。互換性の差：BAhE の後に指標語が続く文は、判定が変わらなくても AST が変わる。例えば `mi ba'e .ui klama` では、前は `ba'e` が `klama` の前置きで `.ui` がその指標語だった。今は `ba'e .ui` が 1 つの指標語として `mi` に付く（BAhE が `.ui` を印づける）。拒否から受理に変わった文は差分台帳（`legacy_grammar_changes.tsv`）の `#82` に記録した（`ba'e e'e`）。

## camxes モード（#96、開発中）

`LojbanParser::set_mode(Mode::Camxes)`（CLI は `--mode camxes`、Wasm は `set_mode(1)`）で、camxes に合わせて判定する。既定は peg モードで、上の「決めた方針」は peg モードの仕様である。

- **正本**: `grammar/camxes.peg`（上流の写し）。目標は、受理・拒否がこの文法と一致することである。AST の形（ノード名・木の形）は合わせず、peg モードと同じ規則名を使う。
- **途中の仕様**: 差は分類ごとに順に合わせる。合わせ終わるまで、camxes モードの仕様は `grammar/lojban.peg` に、合わせた差の差し替え（`scripts/grammar_variants.py` の `CAMXES_MODE`）を当てた文法である。
- **分類に現れない差**: cmevla の中の `la`・`lai`・`doi`（`la .alan. klama`、上流は受理）は、外部コーパスに該当する文がなく、下の表の件数に含まれない。次の差も同じである。どれも合わせる対象である。
  - ZOI・LA'O の閉じ語の直後のコンマ（`zoi gy x gy,`）。上流は、コンマも含めて区切り語と比べるので拒否する。
    開く語の `y` も BU と合わせて 1 語と読むので、上流は `zoi y bu y` も拒否する。
  - 休止で始まる cmevla の形をした `y` の並び（`mi .yymi`）。上流だけが受理する。
- **消去（SI・SA・SU）**: 規則は `src/erasure.rs` にある。
  - SA は、直前の同じ構文（文、`bridi_tail`、項、関係節、mekso の演算子など 13 種）の始まりからやり直す。`mi klama le zarci sa le briju` では `le zarci sa` が消える。
  - SI は直前の 1 語を消す。SA も 1 語として消える。FAhO は消えない。
  - SU は、`ni'o`・`lu`・`tu'e`・`to` の直後、なければ文頭までを消す。
  - 消去で中身がなくなる形のため、`ni'o` だけの段落（`da ni'o`）、後ろに文のない `.i bo`、中身のない `tu'e` も受理する。
  - AST では、消えた範囲ごとに子のない節（`sa_clause`・`si_clause`・`su_clause`）を 1 つ記録する。上流の構文木は、消えた語を記録しない。
- **再帰の深さ**: `ge` で直接つなぐ項は 1 つごとに再帰が 1 段深くなる。`ge` の後に項が 118 個以上続くと、既定の上限（128）に達し、拒否ではなく資源の上限として報告する。消去では、`ba'e` が 120 個を超えて続いた後の `si` と、SA を含む抽象節の入れ子（`le nu mi sa` の 11 回以上の繰り返し）で上限に達する。対応する SI を待つ語が 128 個を超えて重なり、その中に `su` がある形も、上限として報告する。
- **検証**: `audit_text_peg.py`・`audit_arbitrary_peg.py` の `--grammar camxes` が、その文法を解いた独立参照器と、判定と AST を CI で照合する。`external_diff.py --mode camxes` は、外部コーパスでの camxes との差を測る。

| 合わせた差 | camxes-py 22,569 文で残る差 | CLL 2,155 件で残る差 |
|---|---:|---:|
| なし（peg モード） | 402 | 16 |
| `digit_pa`（数字） | 332 | 16 |
| `consonant_glide`（子音の直後のわたり音） | 85 | 1 |
| `eof_comma`（文末のコンマ）・`intro_si_erasure`（`si` で消える語で始まる文） | 61 | 0 |
| `tag_selbri`（selbri の直前の tag）・`gek_termset`（`ge` で直接つないだ項の組） | 52 | 0 |
| `zo_y`（ZO の後の `y`）・`zei_word`（ZEI の右側の語と FAhO）・`y_bu`（BU の前の `y`） | 38 | 0 |
| `erasure`（SI・SA・SU の範囲） | 0 | 0 |

## 再現手順

```bash
git clone https://github.com/lojban/ilmentufa        # 778ea138…
git clone https://github.com/teleological/camxes-py  # c1f65e01…
git clone https://github.com/lojban/cll              # c685400d…
cargo build --release --locked
python3 scripts/external_diff.py --ilmentufa ilmentufa --camxes-py camxes-py --cll cll \
    --details external-diff.tsv          # 4 コアで約 3.5 分。camxes モードは --mode camxes
python3 scripts/external_diff.py --oracle-all --ilmentufa ilmentufa --camxes-py camxes-py
                                          # 全文を参照器で照合（実装適合性。時間がかかる）
python3 scripts/external_diff.py --ilmentufa ilmentufa --check-corpus
                                          # 固定コーパスの camxes 列を camxes.js で確認
```

Node が必要である（確認は v22.23.5）。参照器は再帰が深いので、`ulimit -s unlimited` を勧める。差分があっても、未分類か参照器の不一致がなければ終了コードは 0 になる。

CI では `scripts/test_external_corpus.py` が固定コーパスを検査する。本パーサーと参照器が「本パーサー」列の判定を出すこと、`grammar:*` の行では差し替えた文法が「camxes」列の判定を出すこと、そのほかの行が `classify` で同じ分類になることを確かめる。`morph:vowel_glide`・`morph:brivla_form` の行では `zo 語` も拒否されること、`morph:brivla_prefix` の行では BRIVLA が語の途中まで一致することも確かめる。本パーサーの camxes モードは、`agree` の行と、合わせた差（`CAMXES_MODE`）の行で「camxes」列の判定を、まだ合わせていない差の行で「本パーサー」列の判定を出すことも確かめる。

文法を直して差し替えが当たらなくなると、CI は `ValueError` で失敗する。そのときは、直した差について `grammar_variants.py` の差し替えと固定コーパスの行を消すか更新し、この文書の表を直す。

## 限界

- 分類は camxes との差を説明するもので、CLL の規範に照らした正誤の判定ではない。
- `morph:*` などの語による分類は、語の形を見る規則による。差し替えによる裏付けがあるのは `grammar:*` だけである（今の camxes-py の差 402 文は、すべて `grammar:*` である）。
- 1 文に複数の差があっても、最小化で残った1つの原因でしか数えない。
- camxes.js は ZOI の区切り語を大域スタックで管理し、バックトラックで戻さない。上流の参照器はスタックを memo の鍵に含めるので、これとは違う。ただし今回の文では差は出なかった。
- camxes-py のパーサー本体は動かしていない。
- CLL で両方が拒否した 275 件は分類していない。CLL の表記を取り除く正規化の誤りは標本で確かめていない。
