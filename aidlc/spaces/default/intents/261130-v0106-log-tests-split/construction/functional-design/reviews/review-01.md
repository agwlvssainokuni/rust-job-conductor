## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Date:** 2026-12-01T23:05:21Z
**Iteration:** 1
**Verdict Dictated:** no

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Major | aidlc/spaces/default/intents/261130-v0106-log-tests-split/construction/functional-design/functional-spec.md > 4.2 `run_job_with_retry`(出す関数の表の `run_attempt`、`wait_before_retry`) | 出す関数の引数が書かれていない。`run_attempt` の中身(ログの指定、消す名前、`run_job`、`ended_at`、`NotStarted` の `cancel_attempt`、警告)が要る値は、`ctx`・`session`・`job`・`line`・`state`・`env`・ログのディレクトリ・`started_at`・試行の番号の 9 個になる。clippy の既定(`clippy.toml` は無い)では、引数が 8 個以上だと `too_many_arguments` が警告になる。CI は `clippy -D warnings` で、team.md により本番のコードの `#[allow]` は `platform/unix.rs` の 1 つだけなので、書かれたとおりの分け方では lint で落ちる。`wait_before_retry`(`ctx`・`job`・`signal`・試行の番号・`last_exit_code`・`max`・`wait_secs`)も 7 個で上限ぎりぎり。 | 4.2 に、出す 4 つの関数の引数を書く。例: `begin_attempt` が `env`・`started_at`・試行の番号を持つ小さな private の構造体を返し、`run_attempt` はそれを 1 つで受ける。`RetryDecision::Retry` の中身も同様にまとめて `wait_before_retry` に渡す。どの関数も引数を 7 個以下にし、`#[allow]` を足さないと明記する。 | New |
| R-02 | Minor | aidlc/spaces/default/intents/261130-v0106-log-tests-split/construction/functional-design/functional-spec.md > 4.1 分け終わりの基準(本体の行数の上限 60/25/45) | 上限が届くか、設計の時点で確かめきれていない。現在の `deliver` を設計どおりに分けると、`rustfmt` の形でちょうど 25 行になり、余裕が 0 行。`run_job_with_retry` は、`begin_attempt` と `run_attempt` の呼び出しが引数ごとに折り返され、`let ... else` と待ちの結果の `match` が残るので、見積もりでは 60 行を超えうる。また、本体の行数に本体の中のコメントと空行を数えるかが書かれていない。 | 行の数え方(本体の中のコメント・空行を含むか)を 4.1 に書く。`run_job_with_retry` は上の引数のまとめを前提に行数を見積もり、届かないなら上限をコード生成の計画で人に諮ると書いておく。 | New |
| R-03 | Minor | aidlc/spaces/default/intents/261130-v0106-log-tests-split/construction/functional-design/functional-spec.md > 4.6 `deliver` の「`error_at` が段階の書き換えより前」の行 | 経路 `b.<<` を確かめるテストとして `失敗の順_複数の文書_最上位がマップでない_値の順` を挙げているが、そのテストは文書の数と最上位の種類の順しか確かめず、`b.<<` を持たない。`b.<<`(`n: ~` より先に返るマージキーの誤り)を確かめているのは `失敗の順_展開の上限は表せない値より先`(read_resolve.rs 433〜435 行)。`a.<<` を確かめる `値がマップでないマージキーは表せない` は正しい。 | テスト名を `失敗の順_展開の上限は表せない値より先` に直す(R-02 の写像の誤り)。 | New |
| R-04 | Minor | aidlc/spaces/default/intents/261130-v0106-log-tests-split/construction/functional-design/functional-spec.md > 4.5 足すテスト(確かめること) | 「標準エラーに `interrupted by signal` が無い」の確かめは、`pipeline p` を `-v` なしで実行すると何も確かめない。`DisplayEvent::Interrupted` は `Level::Verbose`(report/event.rs)で、既存の `ジョブのあいだの合図は…` も `-v` を付けてその行を見ている。順が入れ替わったときは終了コードが 143 になるのでテスト全体は落ちるが、この 1 項目は空になる。 | 実行を `pipeline p -v` にする。 | New |

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| 検証ツール(この段階の定義) | 指示になし。実行していない | 代わりに、設計の主張をコードと突き合わせた(下記) |
| 突き合わせ: 4.6 の表のテスト名 | 32 件のすべてが存在 | 名前は実在する。内容が主張どおりかも読んだ。誤りは 1 件(上の Minor) |
| 突き合わせ: 新しい `flow_pipeline` のテスト | 判定の順が入れ替わると落ちる | `after_job` の合図は `ScriptedRuntime` が `interrupted_by` を取った後に立つので、結果は成功のまま。今は `next.completed` で `finish`(0)、合図を先に見る順なら 143 になる。意図どおり |
| 突き合わせ: 時計の回数(R-01) | 設計とコードが一致 | `NotStarted` は `started_at` の 1 回だけ(`now_calls == 1` を `u6_br1_3_…` が確かめる)。ほかは 2 回(`br2_3_…` が 6 回を確かめる) |
| 突き合わせ: 名前の形・待ち方(R-03、R-04) | 一致 | `open_log_file` は spawn より前、名前は `<stem>.<time>.<attempt>.log`。`CONDUCTOR_ATTEMPT` は `merge_env` が常に足す(リトライごとに 1,2,3)。`split.rs` の `'...'` は中身をそのまま渡すので、Windows のパスも通る。`fr5_3`・`fr5_5` の stem も区別できる |
| 突き合わせ: 借用の可否 | 実現できる | `deliver_key`/`deliver_val`/`deliver_merge` は、先に `phase.clone()` と `pair` を取るので `self.stack.last_mut()` を借りたまま呼ばない。`run_pipeline` の腕は `ControlFlow<i32, PipelineState>` で状態を値で返せ、`&session`・`&mut ctx` は競合しない |
| 突き合わせ: R-01〜R-05 | 5 件とも設計で扱われている | R-01 時計の回数(4.2)、R-02 分け終わりの基準と不変条件の表(4.1、4.6。写像に 1 件の誤り)、R-03 厳格な名前の形(2.2)、R-04 絶対パスと引用(3.1)、R-05 98 の手順と記録先(3.3) |

### Summary

設計は、本番の動きを変えずに実装でき、R-01〜R-05 もそれぞれ設計で扱われている。ただし、`run_attempt` の引数が 9 個になる分け方のままだと、`clippy -D warnings` で落ちるため、引数のまとめ方を設計の段階で決めておく必要がある(Major 1 件)。ほかは、行数の数え方、テスト名の誤り、`-v` の付け忘れの Minor 3 件で、READY を妨げない。
