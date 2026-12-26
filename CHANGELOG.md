# 変更履歴

この文書は利用者に見える変更（API・ABI・CLI・判定・配布物）を記録します。版番号は [Semantic Versioning](https://semver.org/lang/ja/) に従います。公開 API・Wasm ABI・AST の規則 ID とイベント形式を壊す変更は、メジャー版を上げ、ここに移行方法を書きます。文法の修正で判定や AST が変わる場合は、互換性を壊さない追加でもここに明記します。

## [未リリース]

### 追加
- JSON 出力（#49）: CLI の `--json`（`--stdin` と組み合わせると 1 行ごとに 1 件）。形式は `docs/PUBLIC_CONTRACT.md` の版 1 と `docs/parse-result-v1.schema.json` です。
- `StartRule::name`・`Mode::name`・`ParseLimit::name`（#49）。
- 公開契約（#49）: AST のイベント列、JSON、Wasm ABI、版の上げ方を `docs/PUBLIC_CONTRACT.md` に定めました。
- 他のプロジェクトからの利用契約（#53）: 語形の検証の仕方、分かることと分からないこと、導入の条件を `docs/INTEGRATION.md` に定めました。
- 拒否された文の診断（#50）: `LojbanParser::diagnose`・`Diagnosis`・`Cause`、CLI の `--diagnose`（`--json` とも使える）、Wasm の `diagnose`・`diagnosis_ptr`。原因（語でない・引用が完成しない・続きとして読めない）とバイト位置を返します。Playground は同じ診断を「原因」として示し、直し方の推測は「候補」と分けます。通常の解析の動作と速さは変わりません。形式と意味は `docs/DIAGNOSTICS.md` にあります。
- 解析の結果を型で区別する API（#48）: `LojbanParser::parse_outcome`・`parse_ast_outcome`、`Outcome`（`Accepted`・`Partial`・`Rejected`・`ResourceLimit`）、`Ast`・`AstEvents`。構文木が容量を超えた受理は `Ast::Truncated` で、拒否と区別します。既存の API は変わりません。
- 作業予算（#45）: `LojbanParser::set_work_budget`・`work_budget`・`work_used`、`ParseLimit::WorkBudget`。CLI の `--work-budget N`、Wasm の `set_work_budget(u64)`・`work_used()` と `parse_error()` の 4（予算切れ）。予算を設定しなければ動作は変わりません。
- 文法のモード（#96、開発中）: `Mode`、`LojbanParser::set_mode`・`mode`、CLI の `--mode peg|camxes`、Wasm の `set_mode(i32)`。camxes モードは ilmentufa の camxes に合わせるもので、今は、数字を PA として受理する差（`li 2`）と、子音の直後のわたり音を拒否する差（`la pier.`）、文末のコンマ（`mi,`）と `si` で消える語で始まる文（`mi si si klama`）を受理する差、selbri の直前の tag を項にしない差（`nu broda pu brode`）、`ge` で項の組を直接つなぐ差（`ge mi do gi do mi broda`）、引用と ZEI・BU の差（`zo y co`、`da zei zei`、`.y. bu bu`）、消去の範囲の差（`lo sa by`、`broda brode si bu`、`da ni'o`）を合わせています。既定は peg モードで、指定しなければ動作は変わりません。
- `LICENSE`（MIT）と `THIRD_PARTY_NOTICES.md`（ilmentufa・Tailwind CSS）。CLI アーカイブとリリースの Wasm 資産に同梱します（#38）。
- 検証: Native・Wasm・CLI の共通適合性コーパス（#46）、ファジングと回帰コーパス（#44）、規則・分岐カバレッジ台帳（#42）、外部コーパスと camxes との差の記録（#43）、音韻・語境界の規則関数と独立 PEG 参照器の有界全数照合（#104）。
- 文書: クイックスタート（日本語・英語）、配布の検討（`docs/DISTRIBUTION.md`）、この変更履歴。

### 変更
- **互換性を壊す変更**: `ParseLimit` に `WorkBudget` を加え、`#[non_exhaustive]` を付けました（#45・#49）。移行: `ParseLimit` の全種別を並べた `match` には、`_ =>` の腕を加えてください。今後の種別の追加では、コードを変えずに済みます。
- CLI の引数に入力として `--json` という文字列を渡すと、オプションとして扱います（#49）。
- CLI の引数が UTF-8 でないとき、パニック（終了コード 101）ではなく、引数の誤り（終了コード 2）にします（#49）。
- プレイグラウンドの「AST JSON」を、CLI の `--json` と同じ形式にします（#49）。以前の入れ子の形式とは互換性がなく、位置は文字の番号ではなくバイト位置です。語の文字列は含みません。「簡約AST」は JSON には効かず、常にすべての節を書き出します。
- プレイグラウンドの解析をすべて Web Worker で行い、時間上限と取り消しを付けました（#57）。

### 修正
- `valsi` のように `si` で終わる語や SI が約 127 語より後ろにある文を、再帰上限のエラーにせず解析します。この変更で、SI を含む拒否文の `max_pos()` が小さくなることがあります。`ke` を約 30 重ねるなど再帰上限に近い文では、上限に達するかどうかが変わることがあり、まれに、受理していた文が上限エラーになります（#123）。
- SA が届かない文や、閉じない `lo'u` が続く文で、作業量が語数の 2 乗以上で増えないようにします。再帰上限に近い文では、上限に達するかどうかが変わることがあり、拒否文の `max_pos()` も変わることがあります（#122）。
- AST つきの解析（`parse_bytes_ast`、CLI の `--ast`）で、`coi mi e` を繰り返した約 150 バイトの文などの作業量が指数的に増えないようにします。AST は変わりません。拒否文の `max_pos()` が変わることがあります。再帰上限に近い文では、上限エラーだった文が受理や拒否に変わることがあります（#126）。
- 入れ子の開き（`doi`・`lu` など）と長い語の並びを組み合わせた文で、作業量が入れ子の段数に対して指数的に増えないようにします。再帰上限に近い文では、上限に達するかどうかが変わることがあり、まれに、受理していた文が上限エラーになります。拒否文の `max_pos()` も変わることがあります（#131）。
- `pa zei si` を繰り返した長い文で、作業量が語数の 2 乗で増えないようにします。長い拒否文の `max_pos()` が変わることがあり、再帰上限に近い文では、上限に達するかどうかが変わることがあります（#127）。

### 判定・AST の変更
camxes（ilmentufa）との差のうち、上流に合わせた方がよいものを直しました。受理する文が増えるほか、一部の文は拒否に変わり、受理のままでも AST が変わる文があります（#76 の `fragment` の順序など）。差の記録は `docs/EXTERNAL_CORPUS.md` にあります。
- `fragment` の選択肢を上流と同じ順にし、`ro da`・`naku` などの断片を受理します（#76）。
- cmevla で子音の直後の `h` を拒否します。camxes-py のコーパスでは 7 文が受理から拒否に変わります（#79）。
- 引用を ZEI・BU より先にトークンにし、ZEI を BU より先に結合します。`zo da bu`・`da zei bu` などを CLL のとおり受理します（#82）。
- BAhE は指標語を持たず、直後の SI による消去を挟めるようにしました（上流と同じ）。`ba'e .ui`・`ba'e da si da` を受理します。`mi ba'e .ui klama` のように BAhE の後に指標語が続く文は、AST で `ba'e .ui` が 1 つの指標語になります（#82）。
- 文頭の何も消さない SI と、文頭の `y` を受理します（#75・#77）。
- 段落のない `ni'o` を受理し、`ku'a` を VUhU から JOI に移します（#78）。
- 上昇二重母音（`ia`〜`uu`）を核に含めず、わたり音と母音として読みます。`kouan`・`meiin`・`.ouikis.`・`iii` などを受理します。`'` の直後の上昇二重母音（`la .a'iak.`・`snugi'ui`）は、上流と同じく拒否に変わります（#81）。
- 語の中のコンマを、上流と同じくすべての文字の前で読み飛ばします。`la nu,iork.`・`ki,uis`・文頭の `,oi` などを受理します。コンマが禁止された子音の並びを分けなくなったため、`s,s`・`nond,ja`・`la ban,tc.`、brivla の `tosmab,ru` などは受理から拒否に変わります（上流と同じ判定です。camxes-py と CLL の例文には、受理から拒否に変わった文はありません）。AST では、前に付いたコンマが語の葉の範囲に入ります（`mi,klama` の葉は `,klama`、文頭の `,oi` の葉は `,oi`）。また、コンマの後の語の種類が変わることがあります（`,klama` が gismu になる）（#81）。
- rafsi の並びの終わりを上流と同じにしました。最後の CVV rafsi は CV'V の形だけで、最後の短い rafsi は強勢のある rafsi の後にだけ置き、lujvo の最後は brivla_core だけです。`clause`・`klaisa`（fu'ivla）、`bisyjoijau`・`bavgaupei`（lujvo）、`coi .maindleis.` を受理します。強勢の位置を書いた語で強勢が最後から 2 番目にないもの（`zbaSAI`・`mi zbAxe'o`）は、受理から拒否に変わります（上流と同じ）。また、語の途中が切れて受理していた `clalaiLap`・`coi .xlecaudoir.`（cmevla に `lai`・`doi`）、`mi cnejEibaxy`（fu'ivla に `y`）も拒否に変わります（#81）。
- fu'ivla の「最初の 5 文字に子音連続を含む」という条件（CLL 4.7）で、二重母音を 2 文字と数えます。`kautsni`・`caungau` などを受理します。`baunklama` は、lujvo としては不正（n の連結子は r の前だけ）のままですが、fu'ivla として受理に変わります（上流と同じ）（#81）。
- 短い rafsi の直後が fu'ivla なら、lujvo と読みません（上流と同じ。CLL 4.6）。`kiryceispageti` のように、`y` を含み fu'ivla で終わる 1 語の lujvo として受理していた語は、拒否に変わります。cmavo と fu'ivla に分けて読めるものは、受理のまま AST が変わります（#81）。
- 母音で始まる fu'ivla を受理します（上流と同じ。CLL 4.9）。`also`・`uidje`・`mi klama ankla` のほか、`gimy'inda` のように `y'` の後に母音で始まる fu'ivla が続く lujvo も受理します（#81）。
- `sxl`・`sxr` で始まる語と、brivla の子音の直後の `'` を拒否します（`sxlaupfre`・`spal'ama`。CLL 4.7・3.3、上流と同じ）。`basxrictso'axa` のように、`sx` で始まる語に分けなくなって語の分け方が変わる文もあります。語中の `sxl`（`alsxla`）と語頭の `zdj`・`sts` などは、CLL 4.7 に反しないので、上流と違って受理のままです（#114）。
- SU による消去を、文の先頭までではなく、直前の NIhO・LU・TUhE・TO の後ろまでにしました（上流と同じ）。`to do klama su toi`・`mi cusku lu do su coi li'u` を受理し、`co ni'o su` を拒否します。NIhO・LU・TUhE・TO より後に SU がある文は、受理のままでも AST が変わります（#82）。
- mekso の演算子どうしの BO による接続を、CLL の BNF のとおり受理します（`li ci su'i je bo pi'i vo`）。上流の camxes は拒否します（#109）。

## [1.1.0] - 2026-12-09

### 追加
- AST の規則 ID を規則名に変換する公開 API: `AST_RULE_NAMES`・`ast_rule_name`・`ast_rule_id`・`AstEvent`・`LojbanParser::ast_events`。ID は AST を記録する 187 規則の名前の ASCII 順で、既存の AST 形式・ID は変えていません。
- CLI の `--ast`。受理時に構文木を規則名・バイト範囲・原文付きで出力します。
- Wasm の `ast_rule_count`・`ast_rule_name_ptr`・`ast_rule_name_len`。
- 多機能プレイグラウンド `web/playground.html` と単一ファイル版の生成スクリプト `scripts/build_playground.py`。

### 変更
- release プロファイルの `panic = "abort"` を外しました（cargo#6313 の警告の解消）。Wasm 出力は同じです。

## [1.0.2]

タグなし。

### 修正
- `lujvo`・`gismu`・`fuhivla`・`CMEVLA`・`any_word`・`zoi_open`・`zoi_word`・`zoi_close` を不可分の AST 葉にしました。これら 8 規則の子ノードはなくなります（イベント形式・規則 ID・Wasm ABI は不変）。
- `ZO_clause` と `erasable_clause` の `ZO` の直後を `initial_spaces?` にし、ためらい音 `y` を引用対象の前で読み飛ばさないようにしました。

## [1.0.0] 〜 [1.0.1]

タグなし。初期の AOT パーサー、Wasm ビルド、リリースワークフロー。

[未リリース]: https://github.com/xmeta/lojban_peg_rs/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/xmeta/lojban_peg_rs/releases/tag/v1.1.0
