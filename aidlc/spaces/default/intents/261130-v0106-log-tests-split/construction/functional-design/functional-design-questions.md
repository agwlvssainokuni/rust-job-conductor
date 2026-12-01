# 機能の設計: 質問

要件(`requirements.md`)は承認済みです。承認のときに、レビューの指摘 R-01〜R-05 を設計で直すと決めました。この文書には、そのうち人の判断が要るものだけを質問として載せます。ほかは設計の文書に直接書きます。

## 設計の中で確かめた事実(R-01、R-02)

- `run_job_with_retry` の時計(R-01): `started_at` は試行ごとに 1 回取ります。`ended_at` は `StartFailed` と `Exited` のときだけ取ります。`NotStarted`(起動の前に合図が立っていた)では取らず、`cancel_attempt` で試行を取り除き、`end_attempt` は呼びません。これは `flow_run.rs` の `u6_br1_3_起動の前に合図が立っていた試行は取り除く`(`now_calls` が 1)が確かめています。
- 変えないものと既存のテストの対応(R-02): `crates/cli/tests/flow_retry.rs`・`flow_run.rs`・`flow_pipeline.rs` と、`crates/converter/src/tests/read_resolve.rs` を調べました。ほとんどの項目は、既存のテストが確かめています(対応の表は `rules.md` に書きます)。
- 確かめるテストが無い項目が 1 つありました。`run_pipeline` の判定の順のうち、「完了の判定を、ジョブのあいだの合図より先にする」ことです。最後のジョブの後に合図が立った場合を試すテストがありません。この順が崩れると、完了したのに 143 で終わり、再開位置を書きます。
- 「値の写しを増やさない」(`deliver`)は、テストでは確かめられません。差分のレビューで、`Value` の `.clone()` が増えていないことを見ます。

## Q1. [設計] 分け終わりの基準(R-02)

v0.10.4 では「出す関数の一覧がすべてあること」と「行の上限」(`build_command` が 30 行以下)で判定しました。今の本体の行数は、`run_job_with_retry` が 114 行、`deliver` が 109 行、`run_pipeline` が 99 行です(シグネチャから閉じ括弧まで、文書コメントを除く)。

A. 設計に書く「出す関数の一覧」がすべてあり、元の関数の本体が次の行数以下になること。`run_job_with_retry` は 60 行、`deliver` は 25 行、`run_pipeline` は 45 行(ループと 3 つの可変の値を残すため、`run_job_with_retry` は少し長くなる)
B. 「出す関数の一覧」がすべてあることだけ。行の上限は設けない
C. A の一覧に加えて、元の関数も出した関数も、すべて 30 行以下にする(出す関数が増える)
X. Other (please specify)

[Answer]: A

## Q2. [設計] 確かめるテストが無い判定の順(R-02)

A. `flow_pipeline.rs` にテストを 1 つ足す。最後のジョブの後に合図が立っても、完了して 0 で終わり、再開位置を書かないこと。関数を分ける前に足して、今のコードで通ることを確かめる
B. 足さない。分けた後の差分のレビューで、判定の順を確かめる
X. Other (please specify)

[Answer]: A

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- **分け終わりの基準(Q1 A、R-02)**: 設計に書く「出す関数の一覧」がすべてあり、元の関数の本体が `run_job_with_retry` 60 行、`deliver` 25 行、`run_pipeline` 45 行以下になること。
- **足すテスト(Q2 A、R-02)**: `flow_pipeline.rs` に、最後のジョブの後に合図が立っても完了して 0 で終わり、再開位置を書かないテストを 1 つ足す。関数を分ける前に足し、今のコードで通ることを確かめる。
- **設計の文書に直接書くこと**:
  - 時計の回数を「`started_at` は試行ごとに 1 回、`ended_at` は `NotStarted` 以外で 1 回。`NotStarted` では `cancel_attempt` を呼び、`end_attempt` は呼ばない」と直す(R-01)。
  - 変えないものと、それを確かめる既存のテストの対応の表を書く。テストで確かめられない「値の写しを増やさない」は、差分のレビューで確かめる(R-02)。
  - 補助が探すファイルの名前を、`<stem>.<YYYYMMDDTHHMMSSZ>.<試行>.log`(時刻は 16 文字の形)に限る(R-03)。
  - テストは、ログのディレクトリを絶対パスで、`helper_command_out` と同じ引用で渡す(R-04)。
  - 上限(98)を手で確かめる手順と、記録の場所(コード生成の記録 `code-summary.md`)を書く(R-05)。
  - 試行の番号を読めないとき(環境変数が無い、数でない)は、待たずにすぐ 98 で終わり、その旨を標準エラーに書く。

- Looks correct
- Request changes

[Answer]: Looks correct
