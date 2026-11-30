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
| runtime | core | 共有の型(`JobExecution`、`ExecutionResult`、`Timestamp` など)、`.env` の解析 |
| cli | core | 定義の型、判断と記録、試行、照合(`MismatchKind`)、`.env`、`graph`、`plan`、`RunId`、`escape_display` |
| cli | runtime | 起動(`run_job` と `LogOutcome`)、時計、待ち、command の検査、`.env` の読み取り、ステート、`create_file`、エラー型(`CommandErrorKind`、`StateErrorKind`、`CreateError`) |
| cli | converter | `convert`、`TargetFormat`、`ConversionError`・`ConversionErrorKind` |

## クレートの中のモジュールの依存(要点)

- core: `definition` → {`error`、`run_id`、`envfile`、`types`}。`definition::walk` の中は `mod.rs` ↔ 子(`values`、`transition`、`cross_check`、`retry`、`env`。子は親の `Walker` と中間の型を `super::` で使い、親は子の `pub(super)` を呼ぶ)。`graph::edges` → `flow`。`plan::simulate` → {`flow`、`envfile`}。単体テストの `crate::test_support` は `flow/*`・`consistency`・`types` の `mod tests` が使う。
- runtime: `runner` → {`log`(`open_log_file`、`LogOutcome`)、`platform`(`configure_spawn`、`forward_signal`、`termination_signal`)、`types`}。`runner` の `mod tests` → `split`。`state`・`file_create` → `temp_file` → `platform`。`state::reader`・`envfile` → `bounded_read`。`error::reason` の `const _` → `state::reader::MAX_STATE_BYTES`。
- cli: `lib` → {`args`、`ctx`、`report`}。`ctx` → {流れ、`deps`、`run_id`、`report`}。`run`・`pipeline` → {`step`、`dry_run`}。`step` → `report`(`LogOutputCutShort` など)。`report/mod.rs` → {`event`、`render`、`lines`、`escape`、`messages`、整形の子}。`render::help` と `lines::usage_text` → `messages::USAGE`。`args/mod.rs` → {`options`、`tokens`、`values`}。`args` → `types`。

## テストの側の依存

| テスト | 依存するもの |
|--------|--------------|
| `crates/runtime/tests/runner_log.rs` | 公開の `run_job`・`LogTarget`・`LogOutcome`・`InterruptSignal`、`tests/common/mod.rs`(`run_with_limit`、`helper_path`、`helper_command`、`force_kill` など)、補助バイナリ `conductor-test-helper`(`streams`・`echo`・`exit`・`run`・`orphan`・`sleep`) |
| `crates/cli/tests/spec_numbers.rs` | クレートの関数を使わない。ソースのファイル(`walk/mod.rs`、`state/reader.rs`、`runtime/src/error.rs`、`report/messages.rs`、`cli/src/types.rs`、`core/src/error.rs`、`envfile/mod.rs`)、デモのスクリプト、仕様書 `docs/spec/rust/`・`language-agnostic/` の全 `.md` を文字列として読む |
| `crates/cli/src/tests/docs.rs` | README、`crate::report::{messages, init_template, graph_text, plan_text}`、`crate::types`、core の公開の口 |
| `crates/cli/src/tests/common/` | `crate::deps`、`crate::types`、`#[path]` で `crates/cli/tests/common/fakes.rs` |
| `crates/cli/tests/*`(流れ・実バイナリ) | cli の公開の口、`tests/common`(偽の実装)、`tests/bin_support`、補助バイナリ `conductor-cli-test-helper` |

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

v0.10.3 → v0.10.4 の `Cargo.lock` の差は 4 クレートの版だけで、パッケージの増減は無い。

## 依存の方針と検査

- 新しい外部の依存を加えない(`project.md` の Forbidden、`team.md` の Code Style)。この intent のテストの直しにも依存は要らない(正規表現や Markdown の解析器を使わず、`str` の検索で書く今の形を続けられる)。
- C のコンパイルを要する依存と `-sys` クレート(`linux-raw-sys`・`windows-sys` を除く)を実行時の依存に持たない(`build-check`)。
- ネットワークのライブラリを持たない(`nfr_source.rs`)。

## 文書と実装の依存

- 仕様書(`docs/spec/`)は実装を書き起こしたもので、実装が正。仕様書の数は `spec_numbers.rs` が結ぶ(実装のソースのパスと決まった行の形に依存する)。`--help` の全文(R08・L08 の 8 節)は `messages.rs` の `USAGE` の写しで、今は検査が無い。
- README は `crates/cli/src/tests/docs.rs`・`msrv_consistency.rs`・CI の `docs-check` が結ぶ。
- デモのスクリプトは `unix_demo.rs`・`windows_demo.rs` が実行して結び、場面の数は `spec_numbers.rs` が数える。

## 外部のシステムへの依存

プロセスの起動、ファイルシステム、環境変数、シグナル、時計、端末だけ。データベース、ネットワークのサービス、クラウドの資源は無い。
