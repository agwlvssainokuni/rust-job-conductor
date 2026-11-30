# 要件の分析: 質問

v0.10.5 で直すものの形を決めます。今の状態は、読み直したコードの知識(`aidlc/spaces/default/codekb/rust-job-conductor/`)と、引き渡し(`inception/reverse-engineering/developer-scan.md` の 1〜7 章)に基づいています。

A-3(team.md の `#[allow]` の記述)は、次の 2 点を書き分けるだけなので、質問にせず要件に書きます。
- 本番のコードで `#[allow]` を使うのは、`platform/unix.rs` の `unsafe_code` の 1 つだけであること。
- テストの補助の 6 つは `dead_code` を抑えていること。

B-2(`--help` の全文)は、次の形にします。こちらも質問にせず要件に書きます。
- 仕様書の 4 つの全文(rust 版・language-agnostic 版のそれぞれ日本語と英語)を、実装の `USAGE` と 1 文字ずつ比べる。
- 比べ方は、既存の `docs.rs` のやり方を使う。

## Q1. [プロダクト] A-1 `runner_log` のまれな失敗の直し方

子が終わったのを見てから、出力を写し終えるのを 2 秒(`DRAIN_LIMIT`)待ちます。負荷がかかると、写し終える前にこの 2 秒を超えます。上限と時計は、テストから差し替えられません。差し替えられるようにすると、本番を曲げることになります。

A. 補助のバイナリに、書いた出力がログのファイルに入るまで終わらないモードを足す。2 秒の中ですることは、EOF を読んで終わることだけになる。確かめる性質は変えない。決まった結果になるので、やり直しは要らない
B. `output_cut_short` が付いた回は、負荷のせいとみなして、決めた回数(例: 3 回)までやり直す。付かなかった回の中身は、厳しく確かめる
C. A と B の両方
X. Other (please specify)

[Answer]: A

## Q2. [プロダクト] A-1 の直しを当てる範囲

同じ前提(2 秒のうちに写し終えること)のテストが、ほかにもあります。

A. 落ちたことのある `br4_1` と、同じ形の `runner_log.rs` のテスト(`br3_1`、`br4_2`、`br4_4` の 2 つ)
B. A に加えて、cli の `binary_log.rs`(実バイナリ。ログありで標準エラーを比べるテスト)も
C. `br4_1` だけ
X. Other (please specify)

[Answer]: A

## Q3. [プロダクト] A-2 単体テストの置き場所の決まり

今の実態は次のとおりです。
- core と runtime は、ファイルの末尾の `mod tests` に置いている。
- cli と converter は、`src/tests/` にまとめている。

`exit` だけを使う `exit_codes.rs` も `src/tests/` にあるので、「またぐものだけを `src/tests/` に置く」という決まりとは合いません。runtime の `nfr_source.rs` は、`mod tests` がファイルの最後にあることを前提にしています。

A. 今の実態を決まりとして書く。core・runtime はファイルの末尾の `mod tests`(必ず最後の項目にする)、cli・converter は `src/tests/`(公開を絞ったクレートの中の単体テスト)
B. 「モジュールをまたぐものは `src/tests/`、1 つのモジュールだけのものはファイルの末尾の `mod tests`」を決まりにし、合わない `exit_codes.rs` を `exit.rs` の末尾に移す
C. 決まりは書かない
X. Other (please specify)

[Answer]: A

## Q4. [プロダクト] A-4 試行の理由の数え方

A. テストに、期待する名前の並び(`NO_ATTEMPT`、`BAD_TIME`、`UNFINISHED_ATTEMPT`)を持たせる。そのうえで、`mod reason` に各名前の `pub const` があること、R10 と R12 に各名前があること、R10 の名前つきの行の数と L12 の「N つの理由」が、並びの数と一致することを確かめる
B. 仕様書(R10 の表の、名前を持つ行)から名前を集め、実装の `mod reason` に同じ名前があることを確かめる。テストに名前の写しを持たない
X. Other (please specify)

[Answer]: A

## Q5. [プロダクト] B-1 数の検査を広げる範囲

A. 依頼の 7 つすべて(使い方の誤り 8、ステートの誤り 6、変換の誤り 6、`command` の誤り 2、ファイルの作成の誤り 5、食い違い 3、コマンド 8)。版の注記と同じ行にある今の数(コマンドの 8、R02:157 の 6)は、決まった場所の検査で見る
B. 依頼で名指しした 4 つ(使い方の誤り、ステートの誤り、変換の誤り、コマンド)だけ
X. Other (please specify)

[Answer]: A

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- A-1: テスト専用の補助のバイナリに、書いた出力がログのファイルに入るまで終わらないモードを足す。これで、`runner_log.rs` の `br4_1`、`br3_1`、`br4_2`、`br4_4`(2 つ)を、負荷に左右されない形にする(Q1 A、Q2 A)。本番のコードと上限(`DRAIN_LIMIT`)は変えない。確かめる性質も弱めない。
- A-2: team.md に置き場所の決まりを書く。中身は今の実態のとおり(Q3 A)。
  - core・runtime は、ファイルの末尾の `mod tests` に置く。`mod tests` は必ずファイルの最後の項目にする。
  - cli・converter は、`src/tests/` に置く。
- A-3: team.md の `#[allow]` の記述を書き分ける。本番では `platform/unix.rs` の `unsafe_code` の 1 つだけ。テストの補助の 6 つは `dead_code` を抑えている。
- A-4: 試行の理由は、テストに持たせた 3 つの名前で、実装と仕様書の両方を突き合わせる(Q4 A)。
- B-1: 数の検査を 7 つの数すべてに広げる(Q5 A)。版の注記と同じ行にある今の数は、決まった場所の検査で見る。
  - 使い方の誤り 8
  - ステートの誤り 6
  - 変換の誤り 6
  - `command` の誤り 2
  - ファイルの作成の誤り 5
  - 食い違い 3
  - コマンド 8
- B-2: 仕様書にある `--help` の全文 4 つ(rust 版・language-agnostic 版の、それぞれ日本語と英語)を、実装の `USAGE` と比べるテストを足す。
- team.md の書き換え(A-2、A-3)は、コード生成の計画の承認を経てから行う。最後に版を 0.10.5 にする。

- Looks correct
- Request changes

[Answer]: Looks correct
