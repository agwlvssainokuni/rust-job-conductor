# コードの構成

## リポジトリの配置

```text
./
├── Cargo.toml              ワークスペース(members = crates/*、resolver 3、edition 2024、rust-version 1.100、release の最適化)
├── Cargo.lock              追跡する。CI は常に --locked
├── README.md               利用者向けの説明(日本語、955 行)。CI の docs-check が必須の語句を検査
├── LICENSE                 Apache-2.0
├── .gitattributes          crates/cli/tests/fixtures/*.toml を LF に固定
├── .github/workflows/      ci.yml、release.yml、audit.yml
├── crates/
│   ├── core/               conductor-core
│   ├── runtime/            conductor-runtime
│   ├── cli/                conductor-cli(実行ファイル conductor)
│   └── converter/          conductor-converter
├── demo/                   デモ(UNIX の sh と Windows の cmd)
└── docs/spec/              再構築用の仕様(7 版 × 13 文書)
```

`target/`(ビルド出力)と `local-docs/`(個人の参照文書)は `.gitignore` で除かれる。`.idea/`(IDE の設定)は追跡されているが、この走査では開いていない。

## 仕様書の配置(`docs/spec/`)

| ディレクトリ | 内容 | 版の記述 |
|--------------|------|----------|
| `rust/` | Rust 版の構成(クレート、公開の口、モジュール)と挙動。00〜12 の 13 文書 | v0.10.5 |
| `language-agnostic/` | 言語に依らない挙動と受け入れテスト(AC 番号)。13 文書 | 「v0.10.5 までの挙動」 |
| `csharp/`、`go/`、`powershell/`、`python/`、`typescript/` | 各言語での再構築の案内。各 13 文書 | v0.8.0・v0.9.0 |

この intent に関わる章: `rust/11-quality-and-build.md` の補助の実行ファイルの表(319-350)と `binary_log.rs` の説明(277)、`rust/02-architecture.md` の `step.rs`・`pipeline.rs`・`resolve.rs` の行(406、408、387)、`rust/07-process-and-signals.md:253`(`run_job_with_retry` の名前)。版の記述の場所は `code-quality-assessment.md` の「版を 0.10.6 にする」。

## クレートごとのモジュール

分類は `code-analysis-guide.md` の分類。責務と依存の詳細は `component-inventory.md` に 1 度だけ書く。行の数は `8098a94`。

### crates/core/src(conductor-core)

| パス | 分類 | 内容 |
|------|------|------|
| `lib.rs`(129) | 構成 | 公開の口の再公開とモジュールの表(`//!`)。`#![forbid(unsafe_code)]`。`#[cfg(test)] mod test_support;` |
| `types.rs`(630)、`time.rs`(290)、`error.rs`(347)、`run_id.rs`(186)、`consistency.rs`(130) | Model/Utility/Service | 共有の型、時刻、`DefinitionErrorKind`(34)、`RunId`、照合(`MismatchKind` 3) |
| `definition/mod.rs`、`intake.rs`、`parse.rs`、`depth.rs`、`version.rs`、`duration.rs` | Service/Repository | 定義の読み込みの段 |
| `definition/walk/mod.rs`(411)、`values.rs`、`transition.rs`、`cross_check.rs`、`retry.rs`、`env.rs` | Service | キー・値・遷移・ジョブをまたぐ検査と組み立て(`Walker`)。`PIPELINE_KEYS`(56)・`JOB_KEYS`(67) |
| `envfile/`(`mod.rs`、`parse.rs`、`merge.rs`) | Model/Service | `.env`(`EnvFileErrorKind` 14)、`merge_env`(自動の変数 `CONDUCTOR_*` は `merge.rs:120-127`) |
| `flow/`(9 ファイル)、`graph/`(4)、`plan/`(2) | Service/Model | 判断・記録・試行、図、計画 |
| `test_support.rs`(49) | Test | 単体テストの補助(`#[cfg(test)]`) |

### crates/runtime/src(conductor-runtime)

| パス | 分類 | 内容 |
|------|------|------|
| `lib.rs`(148) | 構成 | 公開の口。`#![deny(unsafe_code)]` |
| `types.rs`(204)、`error.rs`(193) | Model/Utility | `CommandLine`、`InterruptSignal` ほか。`CommandErrorKind` 2、`StateErrorKind` 6、固定の理由の文 `pub(crate) mod reason` |
| `split.rs`(305)、`runner.rs`(709)、`wait.rs`(53) | Service | command の分割、起動・待ち・出力の写し(`DRAIN_LIMIT` 48、`run_with_log` 200-241、`copy_stream` 311-336、`wait_copiers` 339-349)、待機 |
| `log.rs`(209)、`clock.rs`、`envfile.rs`、`bounded_read.rs`、`temp_file.rs`、`file_create.rs`(136) | Repository/Utility | ログのファイル(名前 `file_name` 117-123、`open_log_file` 134)と `LogOutcome`、時計、`.env`、上限つきの読み取り、一時ファイル、`CreateError` 5 |
| `state/reader.rs`(636)、`writer.rs`(380)、`reset_all.rs`(156) | Repository | ステートの読み書き(`TOP_KEYS` 186、`JOB_KEYS` 199、`ATTEMPT_KEYS` 202) |
| `platform/mod.rs`、`unix.rs`(136)、`windows.rs` | Configuration/OS | プロセスグループ、シグナルの送信(`#![allow(unsafe_code)]` 20) |
| `bin/conductor-test-helper.rs`(213) | Test | テスト専用の補助バイナリ(モード `echo`・`run`・`exit`・`env`・`cwd`・`pid`・`sleep`・`streams`・`orphan`、v0.10.5 の `--await-log`) |

### crates/cli/src(conductor-cli)

| パス | 分類 | 内容 |
|------|------|------|
| `main.rs`(28)、`lib.rs`(191) | Controller | `run_cli`、`run_cli_with`(コマンドの振り分け。`Pipeline` は 179)。最後が `#[cfg(test)]\nmod tests;` |
| `args/mod.rs`、`options.rs`、`tokens.rs`、`values.rs` | Controller | 引数の解釈 |
| `types.rs`(322) | Model | `CommandKind`(`ALL`)、`GraphFormat`、`--interval` の定数、`UsageErrorKind` |
| `ctx.rs`(440)、`run.rs`(96)、`pipeline.rs`(148)、`step.rs`(423)、`dry_run.rs`(102)、`aux_commands.rs`(379)、`run_id.rs` | Service | 流れ。`run_pipeline`(`pipeline.rs:41-139`)、`run_step`(`step.rs:124-155`)、`run_job_with_retry`(`step.rs:189-302`) |
| `deps.rs`(303) | Configuration | 差し替え口の trait と本番の実装 |
| `exit.rs`、`panic_hook.rs` | Utility | 終了コード、パニックのフック |
| `platform/` | Configuration/OS | シグナルの監視、色と画面の消去の可否 |
| `report/`(`mod.rs`、`event.rs`、`render.rs`、`lines.rs`、`escape.rs`、`messages.rs`(780)、整形の子 6 つ) | Controller(表示)/Static | `Reporter`、出来事の型と水準、英日の文言 |
| `bin/conductor-cli-test-helper.rs`(162) | Test | テスト専用の補助バイナリ(モード `exit`・`run`・`echo`・`env`・`say`・`sleep`・`timing`・`burn`・`flood`。`--await-log` は無い) |
| `tests/`(12 ファイル) | Test | 単体テスト |

### crates/converter/src(conductor-converter)

`lib.rs`(`convert`、`convert_text`。`resolve::root_check`・`resolve::resolve` を 153・157 で呼ぶ。最後が `#[cfg(test)] mod tests;`)、`types.rs`、`error.rs`(300。`ConversionErrorKind` 6 種)、`intake.rs`、`raw.rs`、`yaml_read.rs`(418)、`toml_read.rs`、`scalar.rs`(321)、`resolve.rs`(630。`Walker` の `deliver` 315-423、`run` 518-538、`resolve_with_budget` 549-574、末尾の `mod tests` 576-630)、`yaml_write.rs`、`toml_write.rs`、`tests/`(4 ファイル)。合わせて 3,024 行(`src/*.rs`)。

## テストの配置

| 場所 | 内容 |
|------|------|
| `crates/core/tests/`(36。補助 `common/`、`graph_common/`、`fixtures/`) | 定義、`.env`、流れ、試行、時刻、図、計画、性能、NFR |
| `crates/runtime/tests/`(16。補助 `common/`) | 起動(`runner_basic`・`runner_log`・`runner_signal`)、ログのファイル、ステート、`.env`、待ち、NFR |
| `crates/cli/tests/`(27。補助 `common/`(`mod.rs`、`fakes.rs`)、`bin_support/`、`signal_support/`、`fixtures/`) | 流れのテスト(`flow_*.rs`)、実バイナリのテスト(`binary_*.rs`、`signals_real.rs`)、デモ、NFR、MSRV、仕様書の数 |
| `crates/converter/tests/`(2) | 受け入れ(`convert_ac.rs`)、安全性(`nfr_security.rs`) |
| ファイルの末尾の `#[cfg(test)] mod tests { … }`(38 ファイル: core 16、runtime 12、converter 9、cli 1(`panic_hook.rs`)) | 単体テスト。すべてファイルの最後の項目 |
| `crates/cli/src/tests/`(12)、`crates/converter/src/tests/`(4) | 単体テスト。`lib.rs` の最後の `#[cfg(test)] mod tests;` から読む |

`bin_support/mod.rs` は cli の 12 の統合テストのファイルが `mod bin_support;` で使う。補助のパスは `env!("CARGO_BIN_EXE_conductor")`・`env!("CARGO_BIN_EXE_conductor-cli-test-helper")` で得る(同じパッケージの bin だけ。runtime の補助のパスは cli のテストからは得られない)。

## コードの型(パターン)

- **純粋な中核と入出力の殻**: 判断・記録・時刻・図・計画は core の純粋な関数。入出力は runtime と cli の `deps` に限る。
- **差し替え口(依存の注入)**: `Deps { runtime, sink, env, signals }` を `run_cli_with` に渡す。
- **誤りは終了コードの `Err`**: cli の流れは `Result<_, i32>` を返し、`match` で `return code` するか `?` で上へ渡す(`run_pipeline` は `match`、`run_job_with_retry` は `?`)。
- **明示のスタックの状態機械**: converter の `Walker` はフレーム(`Seq`・`Map`)と段階(`Phase`)で、再帰を使わずに展開する。
- **private のモジュールと `pub use`**: cli の全モジュールと core の `walk` は private。
- **表に性質を 1 か所**: `args/options.rs` の `OPTIONS` と `CHECKS`、`walk` のキーの表、`state/reader.rs` のキーの表。
- **固定の文のエラー**: 種類ごとの文を `messages.rs` か `reason` の 1 か所に持つ。
- **リポジトリのファイルを読むテスト**: `CARGO_MANIFEST_DIR` からの相対パスで README・`Cargo.toml`・`ci.yml`・ソース・仕様書・デモを読む。
- **テスト専用の補助バイナリ**: 実際の子プロセスの動き(出力、シグナル、孫、ログへの到着の待ち)を、配布しないバイナリのモードで作る。
- **文書の規則番号**: `//!`・`///` に BR/NFR/FR の番号と、版の Unit を書く。
