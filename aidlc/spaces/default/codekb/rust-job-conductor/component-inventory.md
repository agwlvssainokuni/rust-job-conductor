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

- 責務: `Timestamp`、RFC 3339 と詰めた形の整形・読み取り、所要時間。暦の計算は自前。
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

- 責務: Intake → Parse → Depth → VersionCheck → Walk の順で、定義を `PipelineDefinition` にする。Walk(`definition/walk/`。private。外の入口は `walk::walk`)は v0.10.4 で `mod.rs`(キーの表 `PIPELINE_KEYS`・`JOB_KEYS`、`Walker` の基本、`[pipeline]`、`job`、入口、組み立て)、`values.rs`(値の読み取り)、`transition.rs`(遷移)、`cross_check.rs`(ジョブをまたぐ検査)、`retry.rs`、`env.rs` に分かれる。誤りは位置で安定に並べる。
- 依存: `core::error`、`core::run_id`、`core::envfile`、`core::types`、`toml`
- 外からの参照: `walk/mod.rs` の `const PIPELINE_KEYS`・`const JOB_KEYS` を `crates/cli/tests/spec_numbers.rs` がソースの文字列として読む(`WALK_SRC`、`:440`)。
- 場所: `crates/core/src/definition/`

## core::envfile

- 責務: `.env` の解析、層の統合、`check_unset_conflicts`、`EnvFileErrorKind`(14 変種。`spec_numbers.rs` が数える)。
- 依存: `core::error`、`core::run_id`、`core::types`、`thiserror`
- 場所: `crates/core/src/envfile/`

## core::flow

- 責務: 純粋な判断、ステートの記録、試行の時刻、動きの様子(`pipeline_activity`)、計画の模擬のための crate の中の入口。
- 依存: `core::types`、`core::time`
- 場所: `crates/core/src/flow/`

## core::consistency

- 責務: ステートと定義の照合(`MismatchKind` 3 種。`consistency.rs:21`。この intent の B-1 の対象の数)。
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

- 責務: `CommandLine`、`InterruptSignal`、`StateLocation`、`Durability`。
- 依存: `conductor-core`
- 場所: `crates/runtime/src/types.rs`

## runtime::error

- 責務: `CommandErrorKind`(2 種、25)と `CommandError`、`StateErrorKind`(6 種、52)と `StateError`、固定の理由の文 `pub(crate) mod reason`(97-133。`pub const` 27 個)。試行の 3 つ(`NO_ATTEMPT` 124、`BAD_TIME` 126、`UNFINISHED_ATTEMPT` 128)だけが `///` を持ち、`spec_numbers.rs` の `attempt_reasons` が「`///` に試行を含む」で選ぶ(この intent の A-4)。
- 依存: `thiserror`
- 場所: `crates/runtime/src/error.rs`

## runtime::split

- 責務: `check_command`(文字列の command を状態機械で分割)。
- 依存: `conductor-core`、`runtime::types`、`runtime::error`
- 場所: `crates/runtime/src/split.rs`

## runtime::runner

- 責務: `run_job`(直接起動、1〜10ms の `try_wait` のくり返し `wait_loop`、シグナルの 1 回の転送)。ログの指定があれば `run_with_log`: 標準出力と標準エラーをパイプにし、流れごとの写すスレッド(`start_copier`、`copy_stream`。8 KiB ずつ端末とファイルへ書く。`Shared { stop, file_failed, file }`)を動かし、子の終了の後に `wait_copiers(&done_rx, DRAIN_LIMIT)` で終わりの合図(全員の送り手の `drop` によるチャネルの切断)を最大 2 秒待つ。待ち切れたら `stop` を立てて `output_cut_short`。`DRAIN_LIMIT`(48)は private の `const` で、差し替えの口は無い(この intent の A-1)。
- 依存: `runtime::log`、`runtime::platform`、`runtime::types`、`conductor-core`
- 場所: `crates/runtime/src/runner.rs`

## runtime::log

- 責務: `LogTarget`、`LogOutcome`(`log_not_created`・`write_failed`・`output_cut_short`)、`safe_log_stem`、`open_log_file`。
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

- 責務: `create_file`(`init` の排他的な作成。`CreateError` 5 種、39)。
- 依存: `runtime::temp_file`
- 場所: `crates/runtime/src/file_create.rs`

## runtime::state

- 責務: `read_state`・`read_state_raw`(キーの表 `TOP_KEYS` 10・`JOB_KEYS` 5・`ATTEMPT_KEYS` 2。`spec_numbers.rs` が読む)、`write_state`、`reset_state`、`reset_all_states`。
- 依存: `conductor-core`、`runtime::bounded_read`、`runtime::temp_file`、`toml`
- 場所: `crates/runtime/src/state/`

## runtime::platform

- 責務: プロセスグループ、シグナルの送信(`unsafe` の `libc::kill` 1 か所。`#![allow(unsafe_code)]` は本番で唯一の `allow`)、ディレクトリの同期、0600。
- 依存: `libc`(UNIX)
- 場所: `crates/runtime/src/platform/`

## conductor-converter

- 責務: YAML と TOML の相互変換。`ConversionErrorKind` 6 種(`error.rs:41`)。単体テストは末尾の `mod tests`(9)と `src/tests/`(4 ファイル)。
- 依存: `toml`、`thiserror`、`saphyr-parser`。`#![forbid(unsafe_code)]`。
- 場所: `crates/converter/`

## conductor-cli

- 責務: 実行ファイル `conductor`。引数、流れの組み立て、シグナル、表示(英日)、終了コード。モジュールはすべて private。単体テストは `src/tests/`(`lib.rs` の最後の宣言から)。
- 依存: `conductor-core`、`conductor-runtime`、`conductor-converter`、`lexopt`、`signal-hook`(UNIX)、`ctrlc`(Windows)。`#![forbid(unsafe_code)]`。
- 場所: `crates/cli/`

## cli::types

- 責務: `CommandKind`(8 種、公開の `ALL`)、`CliCommand`、`ParsedArgs`、`GraphFormat`(3)、`UsageError`・`UsageErrorKind`(8 種、267)、`Language`、`Level`、`--interval` の定数(`pub(crate)`。`spec_numbers.rs` が読む)。
- 依存: `conductor-core`、`conductor-converter`
- 場所: `crates/cli/src/types.rs`

## cli::args

- 責務: 引数の解釈。`args/mod.rs`(入口 `parse_args`、文法の表の `//!`、`build_command` と手順の関数)、`options.rs`(`Opt`、`OPTIONS`、`CHECKS`、`Given`、`operand_rule`)、`tokens.rs`(字句)、`values.rs`(値の解釈)。
- 依存: `cli::types`、`lexopt`、`conductor-core`、`conductor-converter`
- 外からの参照: `parse_args` だけ(`lib.rs`、`src/tests/args_grammar.rs`)。
- 場所: `crates/cli/src/args/`

## cli::ctx

- 責務: `Ctx`、実行の前の検査、シグナルの準備、ステートの書き込みとその失敗の表示。
- 依存: `cli::deps`、`cli::report`、`cli::run_id`、`conductor-core`、`conductor-runtime`
- 場所: `crates/cli/src/ctx.rs`

## cli::step

- 責務: 1 つのジョブの手順(`record_skip`、`run_step`、`run_job_with_retry`)。`LogOutcome` の 3 つを表示に変える(`output_cut_short` → `LogOutputCutShort`、`step.rs:323`)。
- 依存: `cli::ctx`、`cli::report`、`cli::exit`、`conductor-core`、`conductor-runtime`
- 場所: `crates/cli/src/step.rs`

## cli::flows

- 責務: `run`、`pipeline`、`dry_run`、`aux_commands`(`watch`・`follow_watch`、`reset`、`validate`、`convert`、`graph`、`init`)。
- 依存: `cli::ctx`、`cli::step`、`cli::report`、`cli::platform`、`conductor-core`、`conductor-runtime`
- 場所: `crates/cli/src/run.rs`、`pipeline.rs`、`dry_run.rs`、`aux_commands.rs`

## cli::run_id

- 責務: run ID の解決。
- 依存: `cli::ctx`、`cli::deps`、`conductor-core`
- 場所: `crates/cli/src/run_id.rs`

## cli::report

- 責務: 表示。`report/mod.rs`(`Reporter`、言語・色の遅延の判定、`show`、`render` の振り分け、`detect_language`。子の型とエスケープを `pub use`)、`event.rs`(`StateContext`、`ResultDetail`、`DisplayEvent`、`FramePrefix`、`level`)、`render.rs`(変種ごとのメソッド。`help` 348 は `USAGE` をそのまま返す)、`lines.rs`(1 行の組み立て、`usage_text`)、`escape.rs`(`escape_name`、`escape_full`、`push_line`)、`messages.rs`(英日の文言、`USAGE` 73-145、`HEADER_*`)、整形の子(`watch`、`graph_text`、`graph_mermaid`、`graph_dot`、`plan_text`、`init_template`)。
- 依存: `cli::types`、`cli::deps`、`cli::platform`、`conductor-core`、`conductor-runtime`、`conductor-converter`
- 外からの参照: 流れの各ファイルと `src/tests/`(`report_messages`、`escape_table`、`docs`、`graph_*`、`plan_report`、`init_template`)。`messages.rs` の `pub const HEADER_` を `spec_numbers.rs` が数える。
- 場所: `crates/cli/src/report/`

## cli::deps

- 責務: 差し替え口の trait(`Runtime`、`Sink`、`Env`、`Signals`)と本番の実装。
- 依存: `cli::platform`、`conductor-core`、`conductor-runtime`、`conductor-converter`
- 場所: `crates/cli/src/deps.rs`

## cli::platform

- 責務: シグナルの監視、`color_supported`、`clear_screen_supported`。cli の `cfg(unix)`/`cfg(windows)` はここだけ。
- 依存: `signal-hook`、`ctrlc`、`conductor-runtime`
- 場所: `crates/cli/src/platform/`

## cli::exit

- 責務: 終了コードの定数と、0〜255 への合わせ。単体テストは `src/tests/exit_codes.rs`(`exit` だけを使う)。
- 依存: `conductor-core`
- 場所: `crates/cli/src/exit.rs`

## cli::panic_hook

- 責務: パニックのとき固定の英語の文を出し、70 で終わる。cli の本体で唯一、ファイルの末尾に `mod tests` を持つ。
- 依存: `cli::report`(`messages`)
- 場所: `crates/cli/src/panic_hook.rs`

## test-helpers

- 責務: テスト専用の補助バイナリ。`conductor-test-helper`(runtime。モード `echo`・`run`・`exit`・`env`・`cwd`・`pid`・`sleep`・`streams <n>`・`orphan <秒>`。`streams` は `out <i>`・`err <i>` を交互に書いて flush し、読み終えを待たずに 0 で終わる)、`conductor-cli-test-helper`(cli。`say`・`timing`・`burn`・`flood` など)。配布せず、カバレッジから除く。テストの補助のモジュール(`tests/common/` など 6 つ)は `#![allow(dead_code)]` を持つ。
- 依存: 標準ライブラリ
- 場所: `crates/runtime/src/bin/conductor-test-helper.rs`、`crates/cli/src/bin/conductor-cli-test-helper.rs`、`crates/*/tests/{common,graph_common,bin_support,signal_support}/`

## repo-file-tests

- 責務: リポジトリのファイルを文字列として読み、実装と文書の一致やソースの性質を確かめるテスト。`crates/cli/tests/spec_numbers.rs`(930 行、12 テスト。補助: `enum_variants`、`array_strings`、表の行の数、「N 種」の取り出し、`has_version_note`(行ごとに履歴を除く)、`Checker`、`bound_numbers`。実装の値: `attempt_reasons`、`watch_columns`、`cli_const`、`demo_scenes`)、`crates/cli/src/tests/docs.rs`(README。`readme`、`block_after_heading`)、`crates/cli/tests/msrv_consistency.rs`、`crates/cli/tests/nfr_source.rs`・`crates/runtime/tests/nfr_source.rs`・`crates/converter/tests/nfr_security.rs`。
- 依存: 標準ライブラリだけ(`CARGO_MANIFEST_DIR` からの相対のパス)
- 場所: 上の各ファイル

## demo

- 責務: 主な動きを場面 0〜15 で見せるスクリプト(UNIX の `run-demo.sh`、Windows の `run-demo.cmd`)と、その定義・`.env`・ジョブのスクリプト。
- 依存: ビルドした `conductor`
- 場所: `demo/`

## spec-docs

- 責務: 再構築用の仕様書。`rust/`、`language-agnostic/`(v0.10.4)、5 つの言語版の案内。数の記述の一部は `spec_numbers.rs` が実装と突き合わせる。`--help` の全文(08 章 8 節)は今は検査されない。
- 依存: なし(実装を書き起こしたもの。実装が正)
- 場所: `docs/spec/`

## ci-workflows

- 責務: マージの関門(`ci.yml`。`coverage` は `cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only`)、リリース(`release.yml`)、脆弱性の検査(`audit.yml`)。
- 依存: GitHub Actions(`actions/checkout@v6`、`dtolnay/rust-toolchain`、`taiki-e/install-action@v2` ほか)
- 場所: `.github/workflows/`
