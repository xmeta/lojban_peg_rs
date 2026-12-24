# 配布の検討（#52）

Rust ライブラリをどこから配るかと、crates.io に公開できるかを、権利・メタデータ・パッケージの内容から確かめた記録です。**公開はしていません。** crates.io への実公開には、所有者の承認と crates.io の API トークンが要ります。

## 現在の配布経路

| 経路 | 内容 | 状態 |
|---|---|---|
| Git の依存（タグ固定） | `lojban_peg_rs = { git = "https://github.com/xmeta/lojban_peg_rs", tag = "v1.1.0" }` | 利用可。v1.1.0 のタグのソースには `LICENSE`・`THIRD_PARTY_NOTICES.md` がない（#38 で main に追加、未リリース） |
| GitHub Releases | v1.1.0 の資産は 4 OS の CLI アーカイブ、Wasm 2 種、`SHA256SUMS.txt`。`LICENSE`・`THIRD_PARTY_NOTICES.md` の同梱は次のリリースから（[RELEASE_WORKFLOW.md](RELEASE_WORKFLOW.md)、CHANGELOG の未リリースの項） | v1.1.0 を公開済み |
| Playground | 自己完結 HTML（README の「GitHub Pages」） | 公開済み |
| crates.io | — | 未公開（下記） |

## crates.io の公開可否（2026-12-14 時点）

- **権利**: 本リポジトリ独自のコードは MIT。文法とそこから生成した構文解析コードは ilmentufa の `camxes.peg`（MIT）の派生物、`grammar/camxes.peg` はその写しで、通知全文を `THIRD_PARTY_NOTICES.md` に記録している。MIT 同士で、通知を同梱すれば再配布できる。crates.io の `license = "MIT"` は本体のライセンスを表し、派生元の通知はパッケージ内の `THIRD_PARTY_NOTICES.md` で満たす。
- **既存の公開物との区別**: 以下のパッケージの内容・導入の確認は、現在の HEAD から作るパッケージについてのもので、公開済みの v1.1.0 の資産とは別である。v1.1.0 の資産とタグには ilmentufa の MIT 通知が含まれていないので、通知を含む次のリリースを出すかどうかは所有者が決める。
- **パッケージの内容**: `cargo package --list` で約 140 ファイル（2026-12-18 の 4c49be1 で 139 ファイル。展開約 2 MiB、圧縮約 460 KiB。crates.io の上限 10 MiB 未満）。ファイル数は文書や試験の追加で変わる。`LICENSE`・`THIRD_PARTY_NOTICES.md`・`README.md`・`Cargo.lock`・文法を含む。試験・スクリプト・ベンチマークの文書も含むが、秘密情報や生成物の大きなデータはない。
- **依存**: 外部クレート 0。`cargo package` は検証の構築をネットワークなしで終える。
- **メタデータ**: `description`・`license`・`repository`・`readme`・`keywords`・`categories` を `Cargo.toml` に記載した。`rust-version`（最低対応版）は未検証なので書いていない。
- **名前**: crates.io の API で `lojban_peg_rs` は未使用だった（2026-12-14 に確認。公開までに他者が取得する可能性はある）。
- **クリーン環境の導入**: `scripts/test_package_smoke.py` が、パッケージを展開した別ディレクトリから、クイックスタートの Rust の例を新しい Cargo プロジェクトでオフライン構築・実行し（例ごとに、文書が指定するタグ・リビジョンのソースでも構築・実行する）、CLI を `cargo install --path` で入れて動かす。CI の Parser tests で毎回実行する。

判断: 技術上・権利上は公開できる状態にある。公開するかどうか、いつ公開するか、版番号（`1.1.0` のままか、変更を含めた次の版か）は所有者が決める。公開手順を自動化するなら、release workflow に `cargo publish` の手順を足し、トークンを公開用ジョブだけに渡す。

## 公開前に決めること

- 最低対応 Rust 版（`rust-version`）を CI で検証して記載するか。
- パッケージから試験・スクリプト・ベンチマーク文書を除くか（`exclude`）。除くと `cargo package` の検証で試験を動かせなくなるが、利用者のダウンロードは小さくなる。
- docs.rs での表示（文書は日本語中心。英語の [QUICKSTART.en.md](QUICKSTART.en.md) を README から辿れるようにした）。
