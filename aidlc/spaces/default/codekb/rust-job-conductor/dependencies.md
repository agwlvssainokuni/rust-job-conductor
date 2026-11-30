# 依存関係

## クレートのあいだの依存

```mermaid
flowchart LR
    cli["conductor-cli"] --> core["conductor-core"]
    cli --> rt["conductor-runtime"]
    cli --> conv["conductor-converter"]
    rt --> core
```

テキストの代替: `conductor-cli` は `conductor-core`、`conductor-runtime`、`conductor-converter` の 3 つに依存する。`conductor-runtime` は `conductor-core` に依存する。`conductor-core` と `conductor-converter` は、ほかのクレートに依存しない。循環は無い。

| 依存する側 | 依存される側 | 使うもの |
|------------|--------------|----------|
| runtime | core | 共有の型(`JobExecution`、`ExecutionResult`、`Timestamp` など)、`format_compact`、`.env` の解析 |
| cli | core | 定義の型、判断と記録、試行(`start_attempt`・`end_attempt`・`cancel_attempt`)、`retry_decision`、`merge_env`、照合、`graph`、`plan`、`RunId`、`escape_display` |
| cli | runtime | 起動(`run_job` と `LogTarget`・`LogOutcome`)、時計、待ち、command の検査、`.env` の読み取り、ステート(`Durability`)、`create_file`、エラー型 |
| cli | converter | `convert`、`TargetFormat`、`ConversionError`・`ConversionErrorKind` |

## クレートの中のモジュールの依存(要点)

- core: `definition` → {`error`、`run_id`、`envfile`、`types`}。`graph::edges` → `flow`。`plan::simulate` → {`flow`、`envfile`}。
- runtime: `runner` → {`log`(`open_log_file`、`LogOutcome`)、`platform`、`types`}。`state`・`file_create` → `temp_file` → `platform`。`state::reader`・`envfile` → `bounded_read`。
- cli: `lib` → {`args`、`ctx`、`report`}。`lib` の振り分け → {`run`、`pipeline`、`aux_commands`}。`run`・`pipeline` → {`step`、`dry_run::enter_flow`、`ctx`、`exit`}。`step` → {`ctx`(`write`・`show`・`runtime`)、`report`、`exit`}。`pipeline::finish` → `step::remove_if_requested`。
- converter: `lib` → `resolve`(`root_check`、`resolve`)→ {`raw`、`scalar`、`error`、`types`、`yaml_read`}。`resolve` の中は `resolve` → `resolve_with_budget` → `Walker::run` → {`enter`、`deliver`、`next_child`、`finish_frame`}。`deliver` → {`record`、`error_at`}(どちらも `path()` で今の段階から経路を作る)。

## この intent の対象の呼び出しの関係

| 関数 | 呼ぶ側 | 主に呼ばれる側 |
|------|--------|----------------|
| `run_pipeline`(`crates/cli/src/pipeline.rs:41`) | `lib.rs:179` | `enter_flow`、`Ctx::prepare_session`、`decide_from_state`、`record_skip`、`run_step`、`resume_point_on_interrupt`、`apply_interrupt`、`Ctx::write`・`show`、`finish`、`outcome_exit_code`・`signal_exit_code` |
| `run_job_with_retry`(`crates/cli/src/step.rs:189`) | `run_step`(`step.rs:137`) | `resolve_log_dir`、`merge_env`、`Runtime::now`・`run_job`・`wait`、`start_attempt`・`end_attempt`・`cancel_attempt`、`Ctx::write`(`Fast`)、`report_log_warnings`、`retry_decision`、`Ctx::show`(`RetryScheduled`) |
| `Walker::deliver`(`crates/converter/src/resolve.rs:315`) | `Walker::run`(`resolve.rs:531`) | `record`、`error_at`、`ConversionError::new`、`RawTree::line_of` |

## テストの側の依存

| テスト | 依存するもの |
|--------|--------------|
| `crates/cli/tests/binary_log.rs` | `bin_support`(`Project`、`helper_command`、`helper_command_out`、`job_block`、`text`)、実バイナリ `conductor` と `conductor-cli-test-helper`(`say`・`exit`・`run`・`flood`)、`tempfile`、`conductor_core::format_compact`・`conductor_runtime::now`(`fr5_2` の時刻の範囲) |
| `crates/runtime/tests/runner_log.rs` | 公開の `run_job`・`LogTarget`・`LogOutcome`、`tests/common/mod.rs`、補助 `conductor-test-helper`(`--await-log` を使う `helper_awaiting`) |
| `crates/cli/tests/flow_*.rs` | cli の公開の口(`run_cli_with`)と差し替え口、`tests/common`(`mod.rs` の偽の `Runtime` の `now` は呼ばれた回数で時刻を決める(`fake_now(n)`、324-328)。書き込みと表示を記録する) |
| `crates/converter/src/tests/read_resolve.rs` ほか | crate の中の `yaml_read::read`、`resolve::root_check`・`resolve`(`src/tests/` から) |
| `crates/cli/tests/spec_numbers.rs`、`crates/cli/src/tests/docs.rs` | ソースのファイル、デモ、仕様書、README を文字列として読む |

## 外部の依存(直接)

版と目的は `technology-stack.md` の表を参照。

| クレート | 種類 | 依存する側 | 対象 |
|----------|------|------------|------|
| `toml` | 実行時 | core、runtime、converter | 全 OS |
| `thiserror` | 実行時 | core、runtime、converter | 全 OS |
| `lexopt` | 実行時 | cli | 全 OS |
| `saphyr-parser` | 実行時 | converter | 全 OS |
| `signal-hook` | 実行時 | cli | `cfg(unix)` |
| `ctrlc` | 実行時 | cli | `cfg(windows)` |
| `libc` | 実行時 | runtime | `cfg(unix)` |
| `tempfile` | 開発時 | 4 クレート | 全 OS |

## 推移的な依存(`Cargo.lock`、ワークスペースの外の 42 パッケージ)

| 系統 | パッケージ(版) |
|------|-----------------|
| `toml` の系 | `toml_parser`(1.1.5)、`toml_writer`(1.2.0)、`toml_datetime`(1.1.3)、`serde_spanned`(1.1.3)、`serde_core`(1.0.229)、`winnow`(1.0.5)、`indexmap`(2.14.2)、`hashbrown`(0.17.1)、`equivalent`(1.0.3) |
| `thiserror` の系 | `thiserror-impl`(2.0.21)、`syn`(3.0.10)、`quote`(1.0.47)、`proc-macro2`(1.0.107)、`unicode-ident`(1.0.27)、`serde_derive`(1.0.229) |
| `saphyr-parser` の系 | `arraydeque`(0.5.1) |
| `signal-hook` の系 | `signal-hook-registry`(1.4.8)、`errno`(0.3.15)、`libc`(0.2.191) |
| `ctrlc` の系 | `nix`(0.31.3)、`windows-sys`(0.61.2)、`dispatch2`(0.3.1)、`objc2`(0.6.5)、`objc2-encode`(4.1.0)、`block2`(0.6.2)、`bitflags`(2.13.2)、`cfg-if`(1.0.5)、`cfg_aliases`(0.2.2) |
| `tempfile` の系(開発時) | `fastrand`(2.5.0)、`getrandom`(0.4.3)、`rustix`(1.1.6)、`linux-raw-sys`(0.12.1)、`once_cell`(1.21.4)、`r-efi`(6.0.0)、`windows-link`(0.2.1) |

v0.10.4 → v0.10.5 の `Cargo.lock` の差は 4 クレートの版だけで、パッケージの増減は無い。

## 依存の方針と検査

- 新しい外部の依存を加えない(`project.md` の Forbidden、`team.md` の Code Style)。この intent の作業(補助の待ちの口、関数の分割)にも依存は要らない。
- C のコンパイルを要する依存と `-sys` クレート(`linux-raw-sys`・`windows-sys` を除く)を実行時の依存に持たない(`build-check`)。
- ネットワークのライブラリを持たない(`nfr_source.rs`)。

## 文書と実装の依存

- 仕様書(`docs/spec/`)は実装を書き起こしたもので、実装が正。`rust/02-architecture.md`(`step.rs` 406、`pipeline.rs` 408、`resolve.rs` 387)と `rust/07-process-and-signals.md:253` は関数の名前を書く。分割で既存の関数の名前を変えなければ、これらは変わらない。補助の表は `rust/11-quality-and-build.md:319-350`。
- README は `docs.rs`・`msrv_consistency.rs`・CI の `docs-check` が結ぶ。
- デモのスクリプトは `unix_demo.rs`・`windows_demo.rs` が実行して結ぶ。

## 外部のシステムへの依存

プロセスの起動、ファイルシステム、環境変数、シグナル、時計、端末だけ。データベース、ネットワークのサービス、クラウドの資源は無い。
