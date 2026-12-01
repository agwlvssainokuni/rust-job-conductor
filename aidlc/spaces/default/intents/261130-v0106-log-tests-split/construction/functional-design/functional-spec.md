# 機能の仕様: v0.10.6 のログのテストの安定化と長い関数の分割

出典:
- 要件(`requirements.md`、承認済み。承認のときに R-01〜R-05 を設計で直すと決めた)
- 設計の質問(`functional-design-questions.md` の Q1 A・Q2 A。まとめは確かめ済み)
- 引き渡し(`inception/reverse-engineering/developer-scan.md`)
- コード: `crates/cli/src/bin/conductor-cli-test-helper.rs`、`crates/cli/tests/binary_log.rs`、`crates/cli/tests/bin_support/mod.rs`、`crates/cli/src/step.rs`、`crates/cli/src/pipeline.rs`、`crates/converter/src/resolve.rs`
- 実体は `entities.md`、規則は `rules.md`(どちらも YAML が正)

## 1. 全体

| 部分 | 中身 | 要件 |
|---|---|---|
| A | cli の補助に待ちの口を足し、`binary_log.rs` の 5 つのテストが使う。仕様書の補助の表を直す | FR1〜FR3 |
| B | `run_pipeline` の判定の順のテストを 1 つ足し、3 つの関数を分ける | FR4、Q1、Q2 |
| C | team.md のテストの数と、版 | FR5 |

本番のコードの動き(出力、終了コード、ステート、誤り・表示・書き込みの順)は変えない(NFR1)。

```mermaid
flowchart LR
  T[binary_log のテスト] -->|--await-log dir stem| H[conductor-cli-test-helper]
  C[conductor] -->|CONDUCTOR_ATTEMPT| H
  C -->|ログのファイルを作る| F[(dir/stem.時刻.試行.log)]
  H -->|大きさを見る| F
```

文字の代わり: テストは、補助にディレクトリと stem を渡す。`conductor` は、試行の番号を環境変数で補助に渡し、ログのファイルを作る。補助は、そのファイルの大きさを見る。

## 2. 補助の待ちの口(FR1、R-03、R-04)

### 2.1 書式

`conductor-cli-test-helper [--out <file>] [--await-log <dir> <stem>] <モード> [引数...]`

- `--await-log` は `--out` の後、モードの前に置く。後ろに 2 つの引数(ディレクトリ、stem)が無ければ、選択肢として扱わない(今の `--out` と同じ読み方)。
- 待つのは `say` と `flood` だけ(FR1.3)。ほかのモードでは、渡されても待たない。
- `--out` と一緒に渡したときは待たない(v0.10.5 の runtime の補助と同じ決まり)。

### 2.2 待ち方

1. 書き終えて flush した後、終わる前に待つ。`say` は `process::exit` の前、`flood` は flush の後。
2. 試行の番号は、環境変数 `CONDUCTOR_ATTEMPT` から読む。無い、または 1 以上の整数でなければ、すぐに 1 行を標準エラーに書き、終了コード 98 で終わる。
3. 待つ量は、補助が標準出力と標準エラーに書いた合計のバイト数。`say` は 2 つの文字列のバイト数の和、`flood` は指定のバイト数。
4. 10 ms ごとに、ディレクトリの名前を読み、形に当たる名前を数える(R-03)。
   - 形: `<stem>.<時刻>.<試行>.log`。時刻は 16 文字で、9 文字目が `T`、16 文字目が `Z`、ほかは数字(`binary_log.rs` の `time_part` と同じ)。
   - ちょうど 1 つ当たり、その大きさ(`std::fs::metadata` の長さ)が待つ量以上なら、待ちを終える。
   - 0 個、2 個以上、ディレクトリが読めない、大きさが足りない、のいずれかなら待ち続ける。
5. 10 秒を超えたら、1 行を標準エラーに書き、終了コード 98 で終わる。
   - 例: `conductor-cli-test-helper: await-log: waited 10s for 10 bytes in the log, found 0 (0 matching files)`
   - テストは 0 などの終了コードを期待するので、落ちて理由が出る。上限は、テストの `LIMIT`(30 秒)より短い。

大きさは `metadata` だけで読み、ファイルを開かない。Windows でも、書いている途中のファイルを読める(FR1.5、v0.10.5 と同じ)。

### 2.3 前提

- ログのファイルは、ジョブを起動する前に作られる(`open_log_file` は spawn より前)。そのため、子が探す時点で、ファイルは必ずある。
- 写すスレッドは、端末へ書いてからファイルへ書く。ファイルの大きさが届いた時点で、端末にもすべて書かれている。
- 残る危険は v0.10.5 と同じで、子が終わった後に写すスレッドが EOF を読むまでの時間だけ。

## 3. テストの直し(FR2、R-04、R-05)

### 3.1 テストの側の補助

`crates/cli/tests/bin_support/mod.rs` に、`helper_command_await(dir: &Path, stem: &str, rest: &str) -> String` を足す。

- 形: `'<補助のパス>' --await-log '<dir>' <stem> <rest>`
- `dir` は、テストが `project.dir.path().join("logs")` で作る絶対パス。`helper_command_out` と同じく、単一引用符で囲む(R-04)。Windows のパスのバックスラッシュと空白も、そのまま渡る。
- 定義の `log_dir = "logs"` は、定義ファイルのディレクトリから解決される。テストの定義ファイルは `project.dir` の直下にあるので、同じディレクトリを指す。

### 3.2 直す 5 つ

| テスト | 変えること | 変えないこと |
|---|---|---|
| `fr5_2` | `helper_command("say hello oops")` を `helper_command_await(logs, "a_b", "say hello oops")` にする | 端末の全文、名前の形、時刻の範囲、中身 |
| `fr5_3` | `flaky` の command を待ちの口つきにする。試行ごとに `CONDUCTOR_ATTEMPT` が 1、2、3 になるので、その試行のファイルを待つ | 75、`try-try-try-`、3 つのファイル、中身 |
| `fr5_5` | 定義を 2 つに分ける。ログのある側は待ちの口つきの `one`・`two`、ない側は今の `jobs` | 終了コード 3、2 つの出力が同じ、全文、`logs` が無い |
| `nfr1_3` | `big` の command を待ちの口つきにする(16 MiB) | 端末とファイルの長さと中身 |
| `nfr1_9` | `a`・`b` の command を待ちの口つきにする | 標準エラーと標準出力の全文 |

`logs` の変数は、各テストで `project.dir.path().join("logs")` から作る。`fr5_5` では、`with_log` の一時ディレクトリが決まってから、ログのある側の定義を書く必要がある。`Project::new` は一時ディレクトリを作ってから定義を書くので、`br5_1` と同じく、一時ディレクトリを先に作り、定義を書いて `Project { dir }` を組む形にする。

時間に頼らない 4 つ(`br3_4`、`br5_1`、`br5_4`、`br1_1`)と、`DRAIN_LIMIT` は変えない。

### 3.3 合否(FR2.5)

1. 直した 5 つのテストが、手元と CI の 3 つの OS で通る。
2. 手元で、ワークスペース全体のカバレッジの計測(`cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only`)を 3 回続けて通す。
3. 上限(98)を手で 1 度確かめる(R-05)。手順:
   1. `cargo build -p conductor-cli --bin conductor-cli-test-helper` で補助を作る。
   2. `CONDUCTOR_ATTEMPT=1 target/debug/conductor-cli-test-helper --await-log <無いディレクトリ> x say hi ''` を実行する。
   3. 約 10 秒後に、終了コード 98 で終わり、標準エラーに `conductor-cli-test-helper: await-log:` で始まる 1 行が出れば合格。
   4. 同じ command を `CONDUCTOR_ATTEMPT` なしで実行し、待たずに 98 と 1 行が出れば合格。
   5. 結果(command、終了コード、標準エラーの行、かかった秒数)を、コード生成の記録 `code-summary.md` に書く。

## 4. 長い関数を分ける(FR4、Q1 A、R-01、R-02)

### 4.1 分け終わりの基準(Q1 A)

次の 2 つをどちらも満たせば、分け終わりとする。

- 4.2〜4.4 の「出す関数」がすべてある。
- 元の関数の本体が、次の行数以下。
  - `run_job_with_retry`: 60 行(今 114 行)
  - `deliver`: 25 行(今 109 行)
  - `run_pipeline`: 45 行(今 99 行)

行の数え方(R-02): `cargo fmt` をかけた後の、シグネチャの最初の行から閉じ括弧の行までの行の数。本体の中のコメントと空行も数える。関数の前の文書コメント(`///`)は数えない。

上限に届かない見込みが計画の時点で分かったら、上限を黙って緩めない。コード生成の計画に見込みの行数と理由を書き、人の承認を経て決める。

出す関数は、すべて private で、元の関数と同じファイルに置く(FR4.5)。公開の範囲、呼ぶ側、`use` の行は変えない。

### 4.2 `run_job_with_retry`(`crates/cli/src/step.rs`)

| 出す関数 | 中身 | 戻り値 |
|---|---|---|
| `job_log_dir` | `log_dir` の解決(`resolve_log_dir` を呼ぶ) | `Option<PathBuf>` |
| `begin_attempt` | 足す環境を作る、`started_at` を取る、`pending_end` があれば閉じる、`start_attempt`、`Fast` で書く | 環境と `started_at`。書き込みの失敗は `Err(i32)` |
| `run_attempt` | ログの指定を作る、消す名前を作る、`run_job`、`ended_at` を決める(`NotStarted` なら `cancel_attempt`)、ログの警告を出す | 実行結果、ログの結果、`ended_at` |
| `wait_before_retry` | `RetryScheduled` を知らせ、`wait` する | `WaitOutcome` |

引数(R-01): clippy の既定の `too_many_arguments`(8 個以上で警告)に当たらないよう、どの関数も引数を 7 個以下にする。`#[allow]` は足さない(team.md)。そのため、試行ごとの値を 1 つの private の構造体にまとめる。

```text
struct Attempt { env: <merge_env の戻り値>, started_at: Timestamp, number: u32 }   // number = retries_done + 1

job_log_dir(session) -> Option<PathBuf>                                              // 1 個
begin_attempt(ctx, session, job, state, pending_end, number) -> Result<Attempt, i32> // 6 個
run_attempt(ctx, session, job, line, state, log_dir, &Attempt)
    -> (JobExecution, LogOutcome, Option<Timestamp>)                                 // 7 個
wait_before_retry(ctx, signal, job_id, retry_number, wait_secs, last_exit_code, max)
    -> WaitOutcome                                                                   // 7 個
```

名前と型の細かな形(参照か所有か、`log_dir` を `Option<&Path>` で渡すか)は、コード生成の計画で決める。決めた形でも 7 個以下を守る。7 個を超える形しか無いときは、値を構造体にまとめる(`wait_before_retry` なら、`RetryDecision::Retry` の 3 つの値)。`deliver_*` と `run_pipeline` の腕の関数も、同じく 7 個以下にする。

`run_job_with_retry` に残すもの: ループ、3 つの可変の値(`retries_done`、`last_wait_secs`、`pending_end`)、`retry_decision`、リトライしないときの閉じと戻り、待ちの結果による分かれ(中断では `pending_end` で閉じて `NotStarted` を返す)。

変えないもの(R-01 で直した):
- 時計: `started_at` は試行ごとに 1 回。`ended_at` は `NotStarted` 以外(`StartFailed`、`Exited`)で 1 回。`NotStarted` では取らない。
- `NotStarted` では `cancel_attempt` を呼び、`end_attempt` は呼ばない。
- 時計を取る順: 環境を作った後に `started_at`、`run_job` の後に `ended_at`。
- ステートの書き込み: 試行ごとに起動の前の `Fast` 1 回だけ。待ちの間は書かない。
- 状態の更新の順: 前の試行を閉じる → 新しい試行を足す → 書く。
- 表示の順: ログの警告 → リトライの知らせ。
- 中断の戻り値: `JobExecution::not_started(number)` と `LogOutcome::default()`。
- 書き込みの失敗では起動しない(`?` で抜ける)。

### 4.3 `Walker::deliver`(`crates/converter/src/resolve.rs`)

| 出す関数 | 中身 |
|---|---|
| `Walker::deliver_key(&mut self, value)` | `Phase::Key` の腕。文字列でなければ `record(NON_STRING_KEY)`、その後で段階を `KeyDone` にする |
| `Walker::deliver_val(&mut self, key, value, pair)` | `Phase::Val` の腕。`next` を進め、段階を `Idle` にし、重複を調べて足す。重複なら、その後で `DUPLICATE_KEY` を返す |
| `Walker::deliver_merge(&mut self, node, value, pair)` | `Phase::MergeVal` の腕。`merge_maps` で並びに直し、できなければ `error_at(MERGE_NOT_MAP)` を返す。できれば `merges` に足し、`next` を進め、段階を `Idle` にする |
| `merge_maps(value) -> Option<Vec<Vec<(String, Value)>>>` | `self` を使わない関数。マップ 1 つ、またはマップだけの並びを、マップの並びに直す。ほかは `None` |

`deliver` に残すもの: いちばん内側のフレームを取る、`Seq` なら足して戻る、`Map` なら `(node, next, phase)` と `pair` を求め、段階で 3 つのメソッドに分ける。

変えないもの:
- `record` と `error_at` は、段階を書き換える前に呼ぶ(経路に `(非文字列キー)` と `<<` が付く)。
- 重複のときは、`next` を進めて段階を `Idle` にした後に、`DUPLICATE_KEY` を返す(行は `pair` のキーのノードから)。
- 誤りの優先(表せない値は記録して続け、文法の誤りは返す)。
- 値の所有: `value` は所有のまま渡す。`Value` の `.clone()` を増やさない。`phase.clone()` は今の 1 回だけ。

### 4.4 `run_pipeline`(`crates/cli/src/pipeline.rs`)

腕の関数は `std::ops::ControlFlow<i32, PipelineState>` を返す。`Continue` は次のステート、`Break` は終了コード。新しい型は足さない。

| 出す関数 | 中身 | 戻り値 |
|---|---|---|
| `enter_pipeline` | `enter_flow` と `prepare_session` | `Result<Session, i32>` |
| `skip_job` | `Skip` の腕。`record_skip` → `JobSkipped` の表示 → 完了なら `finish` | `ControlFlow<i32, PipelineState>` |
| `run_job` | `Run` の腕。`run_step` → エラーか分類なし → 完了 → `interrupt_between_jobs` の順に判定 | `ControlFlow<i32, PipelineState>` |
| `interrupt_between_jobs` | 合図が立っていれば、再開位置を `Durable` で書き、`Interrupted` を表示する | 終了コード(`Option<i32>`) |

`run_pipeline` に残すもの: 入口の呼び出し、`current`、ジョブのループ、`Reject` の腕(表示して 66)、完了を判定できないときの表示と 65。

`run_job` の名前は、`Runtime::run_job` と別のモジュールの private な関数で、呼ぶ側から見えない。読み違いを避けたければ `run_job_arm` でもよい(コード生成で決め、計画に書く)。

変えないもの:
- 判定の順: エラーか分類なし → 完了 → 合図。
- 表示と書き込みの順: `Skip` は記録 → 表示 → 削除。`Run` の中断は書き込み → 表示。
- ステートを書く回数(`record_skip`・`run_step`・中断の書き込み、それぞれ今と同じ)。
- 削除の文脈: `Skip` で完了なら `JobNotStarted`、`Run` で完了なら `run_step` の `after`。

### 4.5 足すテスト(Q2 A)

`crates/cli/tests/flow_pipeline.rs` に 1 つ足す。分ける前に足し、今のコードで通ることを確かめる。

- 名前: `最後のジョブの後に合図が立っても_完了を先に判定して_0`
- 形: `THREE_JOBS` で、`after_job` が `c` のときに `signal.raise(15)` する。`pipeline p -v` を実行する(中断の行 `DisplayEvent::Interrupted` は `-v` のときだけ出るので、無いことを確かめるには `-v` が要る。R-04)。
- 確かめること: 終了コード 0。3 つとも起動した。完了のステートが残り、再開位置が無い。標準エラーに `interrupted by signal` が無い。

### 4.6 変えないものと確かめるテスト(R-02)

| 関数 | 変えないもの | 確かめるテスト |
|---|---|---|
| `run_job_with_retry` | 時計の回数(`NotStarted` は 1 回) | `flow_run.rs` の `u6_br1_3_起動の前に合図が立っていた試行は取り除く` |
| | 時計の回数(1 試行で 2 回、リトライで試行ごとに 2 回) | `flow_run.rs` の `br1_2_log_dir_が無ければ指定は無く_時刻だけは試行の前に取る`、`flow_retry.rs` の `br2_3_リトライの試行ごとに時刻を取り_試行の番号が増える` |
| | `NotStarted` で `cancel_attempt` | `u6_br1_3_起動の前に合図が立っていた試行は取り除く`(試行が空) |
| | 書き込みの回数と時 | `flow_retry.rs` の `u7_br3_4_リトライ_1_回で_fast_2_回_durable_1_回`、`u7_br3_4_リトライの待ちの間のステートでは最後の試行が開いている` |
| | 状態の更新の順 | `u7_br3_4_次の試行の書き込みで前の試行を本当の終わりの時刻で閉じる`、`u6_br1_2_リトライの試行ごとに始まりと終わりを記録する` |
| | 警告とリトライの知らせの順 | `br5_2_警告は試行ごとに_リトライの知らせの前に出る` |
| | 中断の戻り値 | `run_待機中のシグナルで_128_足す番号で終わり_エラーとして記録しない`、`u7_br3_4_待ちの途中の中断では持っていた時刻で閉じて_durable_で書く`、`u6_br1_3_リトライの待ちの中断では新しい試行を足さない` |
| | 書き込みの失敗で起動しない | `u6_リトライの_2_回目の始まりの書き込みに失敗したら_65_で起動しない` |
| `deliver` | `record` が段階の書き換えより前 | `read_resolve.rs` の `null_の書き方と_ほかの表せない種類`(経路の `(非文字列キー)`) |
| | `error_at` が段階の書き換えより前 | `値がマップでないマージキーは表せない`(経路の `a.<<`)、`失敗の順_展開の上限は表せない値より先`(`b.<<`。R-03) |
| | 重複の扱い | `エイリアスを通した重複するキーは文法の誤り` |
| | マージの並びと優先 | `マージキーの単独と並びと優先順位`、`インラインのマップのマージキーと_マージより前の自身のキー` |
| | 誤りの優先 | `失敗の順_文法の誤りはその後のすべてより先`、`失敗の順_同じ段の中では入力の順で最初のもの`、`入力の順で最初の表せない値を_キーの場所つきで報告する` |
| | 値の写しを増やさない | テストでは確かめない。差分のレビューで、`.clone()` の数が増えていないことを見る |
| `run_pipeline` | 判定の順(エラー → 完了) | `flow_pipeline.rs` の `ジョブの実行中の合図は_そのジョブをエラーとして記録して停止する`、`エラーで停止し_再試行せず_ジョブの終了コードで終わる` |
| | 判定の順(完了 → 合図) | 4.5 で足すテスト |
| | 合図の書き込みと表示 | `ジョブのあいだの合図は_再開位置を記録して_128_足す番号`、`ジョブのあいだの再開位置を書けないときは_65` |
| | `Skip` の記録 → 表示 → 削除 | `br1_2_スキップで完了したときは_表示のあとで消し_削除の失敗は_65`、`fr1_1_スキップで完了した場合も_完了のステートを残す` |
| | 削除の文脈と書き込みの回数 | `fr2_1_remove_on_complete_を付けると_完了でステートを消して_0`、`書き込みの失敗は_65_で_以降のジョブを起動しない`、`初期ステートが書けないときは_65_でジョブを起動しない` |
| | 入口 | `パイプライン名の不一致は_64`、`pipeline_は引数のパイプライン名がないと_68`、`ステートの誤りと食い違いは_65_ジョブは起動しない` |
| | `Reject` の腕 | `pipeline` で 66 を確かめるテストは見当たらない。この腕は `run_pipeline` に残し、中身の行を変えないので、差分のレビューで確かめる |

分けた後も、これらのテストを名前と期待の値を変えずに通す。

## 5. 仕様書(FR3)

`docs/spec/rust/11-quality-and-build.md` を直す。

- `conductor-test-helper` の書式の行(321 行)を `[--out <file>] [--await-log <file>]` にし、`--await-log` の説明(`echo` と `streams` で、書いたバイト数がファイルに入るまで最大 10 秒待つ。超えたら 98。`--out` と一緒なら待たない)を足す。
- `conductor-cli-test-helper` の書式の行(337 行)を `[--out <file>] [--await-log <dir> <stem>]` にし、2 の説明を足す。`say` と `flood` の行に、待ちの口に従うことを書き足す。
- 239 行の `runner_log.rs` と、277 行の `binary_log.rs` の説明に、待ちの口を使うことを書き足す。

language-agnostic 版は、補助の名前を書いていない(確かめた)ので、変えない(FR3.2)。

## 6. team.md と版(FR5)

- team.md の Testing Posture の「テストの種類:」の行を、版を上げる前に数え直す。見込みは `#[test]` が 1,481(4.5 で 1 つ増える)。ファイルの数は変わらない見込み(`bin_support` は `tests/` の直下の `.rs` ではない)。直すのは計画の承認を経てから。
- 最後に版を 0.10.6 にする。範囲は f773a91 と同じ 22 ファイル。件名は「版を 0.10.6 にする」。

## 7. コミットの単位(NFR6)

| 順 | 件名 | 中身 |
|---|---|---|
| 1 | `cli: テスト用の補助に、ログを待つ口を足す` | 補助のバイナリ |
| 2 | `cli: binary_log の 5 つのテストが、ログを待つ口を使う` | `bin_support`、`binary_log.rs` |
| 3 | `docs: 仕様書の補助の表に、ログを待つ口を書き足す` | 11 章 |
| 4 | `cli: 最後のジョブの後の合図でも完了するテストを足す` | `flow_pipeline.rs` |
| 5 | `cli: run_job_with_retry を分ける` | `step.rs` |
| 6 | `converter: Walker::deliver を分ける` | `resolve.rs` |
| 7 | `cli: run_pipeline を分ける` | `pipeline.rs` |
| 8 | `aidlc: team.md のテストの数を数え直す` | team.md |
| 9 | `版を 0.10.6 にする` | 22 ファイル |

関数は同じファイルの中で分けるので、v0.10.4 のようなファイルを移すコミット(`git mv`)は生じない。NFR6 の「移すコミットと分けるコミットを分ける」は、ここでは関数ごとに 1 コミットとし、ファイルの外へ移すものは無い、と読む。

## 8. 規則のまとめ(`rules.md` から)

| 規則 | 中身 |
|---|---|
| BR1.1〜BR1.5 | 補助の待ちの口(書式、待ち方、形、98、Windows) |
| BR2.1〜BR2.4 | `binary_log.rs` の直しと合否、手での確かめ |
| BR3.1 | 仕様書 |
| BR4.1〜BR4.6 | 関数の分け方、分け終わりの基準、変えないもの、足すテスト |
| BR5.1〜BR5.2 | team.md と版 |
| BR6.1〜BR6.2 | 動きを変えない、品質の関門 |
