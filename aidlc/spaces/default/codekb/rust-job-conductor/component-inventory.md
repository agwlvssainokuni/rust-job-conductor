# コンポーネント一覧

見出しの名前は、`reverse-engineering-timestamp.md` の Scope of Analysis の `components` と一致させる。ファイルの配置と行の数は `code-structure.md`、外部の版は `technology-stack.md` を参照。

## conductor-core

- 責務: 定義ファイルの読み込み・検証と、純粋な判断、ステートの更新と試行の時刻、時刻の整形、照合、`.env` の解析と層の統合、図の構造と配置、`--dry-run` の計画、`watch --follow` の終わりの判定。
- 依存: 外部は `toml`、`thiserror` のみ。ほかのクレートには依存しない。`#![forbid(unsafe_code)]`。
- 場所: `crates/core/`

## core::types

- 責務: 共有の型(`PipelineDefinition`、`JobDefinition`、`JobExecution`、`ExecutionResult`、`JobState`、`Attempt`、`PipelineState`、遷移、`RetryPolicy`、判断の結果)。`EnvVar` の `Debug` は値を伏せ字にする。
- 依存: `core::time`
- 場所: `crates/core/src/types.rs`

## core::time

- 責務: `Timestamp`、RFC 3339 と詰めた形(`format_compact`。ログの名前に使う)の整形・読み取り、所要時間。暦の計算は自前。
- 依存: `core::types`
- 場所: `crates/core/src/time.rs`

## core::error

- 責務: `DefinitionErrorKind`(34 変種)と `DefinitionError`、行番号の変換、`quote_key`、表示の escape(`escape_display`)。
- 依存: `thiserror`
- 場所: `crates/core/src/error.rs`

## core::run_id

- 責務: `RunId` の検査、環境変数の名前の規則。
- 依存: `toml`
- 場所: `crates/core/src/run_id.rs`

## core::definition

- 責務: Intake → Parse → Depth → VersionCheck → Walk の順で、定義を `PipelineDefinition` にする。Walk(`definition/walk/`。private)は `mod.rs`(キーの表、`Walker`、入口、組み立て)と `values`・`transition`・`cross_check`・`retry`・`env` の子。誤りは位置で安定に並べる。
- 依存: `core::error`、`core::run_id`、`core::envfile`、`core::types`、`toml`
- 場所: `crates/core/src/definition/`

## core::envfile

- 責務: `.env` の解析、層の統合(`merge_env` → `EffectiveEnv { entries, removals }`。自動の変数 `CONDUCTOR_PIPELINE`・`CONDUCTOR_JOB_ID`・`CONDUCTOR_RUN_ID`・`CONDUCTOR_ATTEMPT`)、`check_unset_conflicts`、`EnvFileErrorKind`(14 変種)。
- 依存: `core::error`、`core::run_id`、`core::types`、`thiserror`
- 場所: `crates/core/src/envfile/`

## core::flow

- 責務: 純粋な判断(`decide_from_state`、`classify_and_decide`、`retry_decision`)、ステートの記録(`apply_outcome`、`apply_skip`、`apply_interrupt`、`resume_point_on_interrupt`、`initial_state`)、試行の時刻(`start_attempt`、`end_attempt`、`cancel_attempt`)、動きの様子(`pipeline_activity`)。
- 依存: `core::types`、`core::time`
- 場所: `crates/core/src/flow/`

## core::consistency

- 責務: ステートと定義の照合(`MismatchKind` 3 種)。
- 依存: `core::types`
- 場所: `crates/core/src/consistency.rs`

## core::graph

- 責務: 図の構造(`FlowGraph`)、辺、状態の重ね合わせ、レーンの配置。
- 依存: `core::flow`、`core::types`
- 場所: `crates/core/src/graph/`

## core::plan

- 責務: `--dry-run` の計画の型と模擬。
- 依存: `core::flow`、`core::envfile`、`core::types`
- 場所: `crates/core/src/plan/`

## conductor-runtime

- 責務: ジョブの起動と待ち、出力の写し、シグナルの転送、ログのファイル、時計、ステートの読み書きと削除、`.env` の読み取り、`init` のファイルの作成。
- 依存: `conductor-core`、`toml`、`thiserror`、`libc`(UNIX)。`#![deny(unsafe_code)]`。
- 場所: `crates/runtime/`

## runtime::types

- 責務: `CommandLine`、`InterruptSignal`、`StateLocation`、`Durability`(`Fast`・`Durable`)。
- 依存: `conductor-core`
- 場所: `crates/runtime/src/types.rs`

## runtime::error

- 責務: `CommandErrorKind`(2 種)と `CommandError`、`StateErrorKind`(6 種)と `StateError`、固定の理由の文 `pub(crate) mod reason`。
- 依存: `thiserror`
- 場所: `crates/runtime/src/error.rs`

## runtime::split

- 責務: `check_command`(文字列の command を状態機械で分割)。
- 依存: `conductor-core`、`runtime::types`、`runtime::error`
- 場所: `crates/runtime/src/split.rs`

## runtime::runner

- 責務: `run_job`(直接起動、1〜10ms の `try_wait` のくり返し、シグナルの 1 回の転送)。ログの指定があれば、起動の前にファイルを作り(`open_log_file`)、`run_with_log`(200-241)で標準出力と標準エラーをパイプにし、流れごとの写すスレッド(`copy_stream`、311-336。8 KiB ずつ、端末へ書いて flush してからファイルへ)を動かし、子の終了の後に `wait_copiers(&done_rx, DRAIN_LIMIT)`(228)で最大 2 秒待つ。待ち切れたら `stop` を立てて `output_cut_short`。`DRAIN_LIMIT`(48)は private の `const` で、差し替えの口は無い(この intent でも変えない)。
- 依存: `runtime::log`、`runtime::platform`、`runtime::types`、`conductor-core`
- 場所: `crates/runtime/src/runner.rs`

## runtime::log

- 責務: `LogTarget { dir, job_id, started_at, attempt }`、`LogOutcome`(`log_not_created`・`write_failed`・`output_cut_short`)、`safe_log_stem`、`open_log_file`(名前 `<stem>.<詰めた時刻>.<試行>.log`、`create_new`、`-2`〜`-1000`)。
- 依存: `conductor-core`、`runtime::platform`
- 場所: `crates/runtime/src/log.rs`

## runtime::clock

- 責務: `now`。現在の時刻を取る唯一の場所(`runner.rs` の待ちの締め切りは `Instant` を直接使う)。
- 依存: `conductor-core`
- 場所: `crates/runtime/src/clock.rs`

## runtime::wait

- 責務: `wait_for`(合図を 50ms 以下の間隔で確認)。
- 依存: `runtime::types`
- 場所: `crates/runtime/src/wait.rs`

## runtime::envfile

- 責務: `load_env_files`。
- 依存: `conductor-core`、`runtime::bounded_read`
- 場所: `crates/runtime/src/envfile.rs`

## runtime::bounded_read

- 責務: 通常のファイルだけを、上限 + 1 バイトまで読む。
- 依存: 標準ライブラリ
- 場所: `crates/runtime/src/bounded_read.rs`

## runtime::temp_file

- 責務: 一時ファイルと `replace_via_temp`。
- 依存: `runtime::platform`
- 場所: `crates/runtime/src/temp_file.rs`

## runtime::file_create

- 責務: `create_file`(`init` の排他的な作成。`CreateError` 5 種)。
- 依存: `runtime::temp_file`
- 場所: `crates/runtime/src/file_create.rs`

## runtime::state

- 責務: `read_state`・`read_state_raw`(キーの表 `TOP_KEYS` 10・`JOB_KEYS` 5・`ATTEMPT_KEYS` 2)、`write_state`、`reset_state`、`reset_all_states`。
- 依存: `conductor-core`、`runtime::bounded_read`、`runtime::temp_file`、`toml`
- 場所: `crates/runtime/src/state/`

## runtime::platform

- 責務: プロセスグループ、シグナルの送信(`unsafe` の `libc::kill` 1 か所。`#![allow(unsafe_code)]` は本番で唯一の `allow`)、ディレクトリの同期、0600。
- 依存: `libc`(UNIX)
- 場所: `crates/runtime/src/platform/`

## conductor-converter

- 責務: YAML と TOML の相互変換。`ConversionErrorKind` 6 種。展開(`resolve.rs`)は `Walker` の明示のスタックで行う: `enter`(ノードに入り、上限を確かめる)、`deliver`(315-423。完了した値をいちばん内側のフレームに渡す。並びは足すだけ、マップは段階 `Key`・`Val`・`MergeVal` ごとに、文字列でないキーの記録、重複キーの誤り `DUPLICATE_KEY`、マージの値の誤り `MERGE_NOT_MAP`)、`next_child`、`finish_frame`(マージの合わせ)、`run`(518-538)。単体テストは末尾の `mod tests`(9 ファイル)と `src/tests/`(4 ファイル)。
- 依存: `toml`、`thiserror`、`saphyr-parser`。`#![forbid(unsafe_code)]`。
- 場所: `crates/converter/`

## conductor-cli

- 責務: 実行ファイル `conductor`。引数、流れの組み立て、シグナル、表示(英日)、終了コード。モジュールはすべて private。単体テストは `src/tests/`(`lib.rs` の最後の宣言から)。
- 依存: `conductor-core`、`conductor-runtime`、`conductor-converter`、`lexopt`、`signal-hook`(UNIX)、`ctrlc`(Windows)。`#![forbid(unsafe_code)]`。
- 場所: `crates/cli/`

## cli::types

- 責務: `CommandKind`(8 種、公開の `ALL`)、`CliCommand`、`ParsedArgs`、`GraphFormat`(3)、`UsageError`・`UsageErrorKind`(8 種)、`Language`、`Level`、`--interval` の定数。
- 依存: `conductor-core`、`conductor-converter`
- 場所: `crates/cli/src/types.rs`

## cli::args

- 責務: 引数の解釈。`args/mod.rs`(入口 `parse_args`、`build_command` と手順の関数)、`options.rs`(`OPTIONS`、`CHECKS`)、`tokens.rs`、`values.rs`。
- 依存: `cli::types`、`lexopt`、`conductor-core`、`conductor-converter`
- 場所: `crates/cli/src/args/`

## cli::ctx

- 責務: `Ctx`、`Session`、実行の前の検査(`prepare_session`、`check_pipeline` ほか)、シグナルの準備、ステートの書き込み(`write`。失敗は表示して 65 を `Err`)と削除、表示の取り次ぎ(`show`)。
- 依存: `cli::deps`、`cli::report`、`cli::run_id`、`conductor-core`、`conductor-runtime`
- 場所: `crates/cli/src/ctx.rs`

## cli::step

- 責務: 1 つのジョブの手順。`record_skip`、`run_step`(124-155。`run_job_with_retry` → 分類 → `report_execution` → `apply_outcome` → `Durable`)、`remove_if_requested`。private の `run_job_with_retry`(189-302、114 行。試行ごとの環境・時刻・`Fast` の書き込み・`LogTarget`・起動・終わりの時刻・ログの警告・リトライの判断・知らせ・待機。可変の値 `retries_done`・`last_wait_secs`・`pending_end` と `&mut PipelineState`)、`resolve_log_dir`、`report_log_warnings`、`report_execution`、`result_detail`。この intent の依頼 2 の対象(`run_job_with_retry`)。
- 依存: `cli::ctx`、`cli::report`、`cli::exit`、`conductor-core`、`conductor-runtime`
- 場所: `crates/cli/src/step.rs`

## cli::flows

- 責務: `run`(`run_individual`)、`pipeline`(`run_pipeline`、41-139、99 行。入口、記述順のループ、Reject・Skip・Run の腕、エラーでの停止、完了、ジョブのあいだの中断、完了を判定できない 65。可変の値は `current: Option<PipelineState>`。`finish`)、`dry_run`(`enter_flow`)、`aux_commands`(`watch`・`reset`・`validate`・`convert`・`graph`・`init`)。この intent の依頼 2 の対象(`run_pipeline`)。
- 依存: `cli::ctx`、`cli::step`、`cli::report`、`cli::platform`、`conductor-core`、`conductor-runtime`
- 場所: `crates/cli/src/run.rs`、`pipeline.rs`、`dry_run.rs`、`aux_commands.rs`

## cli::run_id

- 責務: run ID の解決。
- 依存: `cli::ctx`、`cli::deps`、`conductor-core`
- 場所: `crates/cli/src/run_id.rs`

## cli::report

- 責務: 表示。`Reporter`、`DisplayEvent` と水準、変種ごとの組み立て、1 行の組み立て、エスケープ、英日の文言(`messages.rs`。`USAGE`、`LOG_OUTPUT_CUT_SHORT` 507)、整形の子(`watch`、`graph_text`、`graph_mermaid`、`graph_dot`、`plan_text`、`init_template`)。
- 依存: `cli::types`、`cli::deps`、`cli::platform`、`conductor-core`、`conductor-runtime`、`conductor-converter`
- 場所: `crates/cli/src/report/`

## cli::deps

- 責務: 差し替え口の trait(`Runtime`(`now`・`run_job`・`wait`・ステートの読み書きほか)、`Sink`、`Env`、`Signals`)と本番の実装。
- 依存: `cli::platform`、`conductor-core`、`conductor-runtime`、`conductor-converter`
- 場所: `crates/cli/src/deps.rs`

## cli::platform

- 責務: シグナルの監視、`color_supported`、`clear_screen_supported`。cli の `cfg(unix)`/`cfg(windows)` はここだけ。
- 依存: `signal-hook`、`ctrlc`、`conductor-runtime`
- 場所: `crates/cli/src/platform/`

## cli::exit

- 責務: 終了コードの定数と、0〜255 への合わせ(`outcome_exit_code`、`signal_exit_code`)。
- 依存: `conductor-core`
- 場所: `crates/cli/src/exit.rs`

## cli::panic_hook

- 責務: パニックのとき固定の英語の文を出し、70 で終わる。cli の本体で唯一、ファイルの末尾に `mod tests` を持つ。
- 依存: `cli::report`(`messages`)
- 場所: `crates/cli/src/panic_hook.rs`

## test-helpers

- 責務: テスト専用の補助バイナリと補助のモジュール。
  - `conductor-test-helper`(runtime。213 行): モード `echo`・`run`・`exit`・`env`・`cwd`・`pid`・`sleep`・`streams <n>`・`orphan <秒>`。v0.10.5 の `--await-log <file>`(`echo`・`streams` で、標準出力と標準エラーに書いた合計のバイト数以上にファイルが育つまで 10ms ごとに待つ。10 秒で 98。`--out` と一緒なら待たない)。
  - `conductor-cli-test-helper`(cli。162 行): モード `exit`・`run`・`echo`・`env`・`say <out> <err> [n]`・`sleep`・`timing`・`burn`・`flood <bytes>`。待ちの口は無い(この intent の依頼 1 で要る)。
  - 補助のモジュール: `crates/core/tests/{common,graph_common}/`、`crates/runtime/tests/common/`(`helper_path` は `CARGO_BIN_EXE_conductor-test-helper`)、`crates/cli/tests/common/`(偽の実装)、`crates/cli/tests/bin_support/`(`conductor_path`・`helper_path`・`helper_command`・`helper_command_out`・`job_block`・`Project`・`run_limited`。30 秒の `LIMIT`。12 ファイルが使う)、`crates/cli/tests/signal_support/`。6 つとも `#![allow(dead_code)]`。
  - 配布せず、カバレッジから除く。
- 依存: 標準ライブラリ
- 場所: `crates/runtime/src/bin/conductor-test-helper.rs`、`crates/cli/src/bin/conductor-cli-test-helper.rs`、`crates/*/tests/{common,graph_common,bin_support,signal_support}/`

## repo-file-tests

- 責務: リポジトリのファイルを文字列として読み、実装と文書の一致やソースの性質を確かめるテスト。`crates/cli/tests/spec_numbers.rs`(1,280 行、19 テスト。仕様書の数と実装の値)、`crates/cli/src/tests/docs.rs`(581 行、23 テスト。README と、v0.10.5 で足した仕様書の `--help` の全文)、`crates/cli/tests/msrv_consistency.rs`、`crates/cli/tests/nfr_source.rs`・`crates/runtime/tests/nfr_source.rs`・`crates/converter/tests/nfr_security.rs`。
- 依存: 標準ライブラリだけ(`CARGO_MANIFEST_DIR` からの相対のパス)
- 場所: 上の各ファイル

## demo

- 責務: 主な動きを場面 0〜15 で見せるスクリプト(UNIX の `run-demo.sh`、Windows の `run-demo.cmd`)と、その定義・`.env`・ジョブのスクリプト。場面 15 は `log.toml`(`log_dir`)。
- 依存: ビルドした `conductor`
- 場所: `demo/`

## spec-docs

- 責務: 再構築用の仕様書。`rust/`、`language-agnostic/`(v0.10.5)、5 つの言語版の案内。数は `spec_numbers.rs`、`--help` の全文は `docs.rs` が実装と突き合わせる。
- 依存: なし(実装を書き起こしたもの。実装が正)
- 場所: `docs/spec/`

## ci-workflows

- 責務: マージの関門(`ci.yml`。`coverage` は `cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only`)、リリース(`release.yml`)、脆弱性の検査(`audit.yml`)。
- 依存: GitHub Actions
- 場所: `.github/workflows/`
