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

| ディレクトリ | 内容 | 大きさ | 版の記述 |
|--------------|------|--------|----------|
| `rust/` | Rust 版の構成(クレート、公開の口、モジュール)と挙動。00〜12 の 13 文書 | 7,380 行 | v0.10.4 |
| `language-agnostic/` | 言語に依らない挙動と受け入れテスト(AC 番号)。13 文書 | 8,467 行 | 「v0.10.4 までの挙動」 |
| `csharp/`、`go/`、`powershell/`、`python/`、`typescript/` | 各言語での再構築の案内。各 13 文書 | — | v0.8.0・v0.9.0 |

この intent が読む主な章: 08(`--help` の全文は R08:519-602、L08:544-626)、10(誤りの種類の数)、04(コマンドの数)、06・09・12。

## クレートごとのモジュール

分類は `code-analysis-guide.md` の分類。責務と依存の詳細は `component-inventory.md` に 1 度だけ書く。行の数は `946c009`。

### crates/core/src(conductor-core)

| パス | 分類 | 内容 |
|------|------|------|
| `lib.rs`(129) | 構成 | 公開の口の再公開とモジュールの表(`//!`)。`#![forbid(unsafe_code)]`。`#[cfg(test)] mod test_support;`(97) |
| `types.rs`(630)、`time.rs`(290)、`error.rs`(347)、`run_id.rs`(186)、`consistency.rs`(130) | Model/Utility/Service | 共有の型、時刻、`DefinitionErrorKind`(34)、`RunId`、照合(`MismatchKind` 3) |
| `definition/mod.rs`、`intake.rs`、`parse.rs`、`depth.rs`、`version.rs`、`duration.rs` | Service/Repository | 定義の読み込みの段 |
| `definition/walk/mod.rs`(411)、`values.rs`(171)、`transition.rs`(90)、`cross_check.rs`(115)、`retry.rs`(366)、`env.rs`(281) | Service | キー・値・遷移・ジョブをまたぐ検査と組み立て(`Walker`。v0.10.4 で 3 つの子を足した)。`PIPELINE_KEYS`(56)・`JOB_KEYS`(67)は `mod.rs` |
| `envfile/`(`mod.rs`、`parse.rs`、`merge.rs`) | Model/Service | `.env`(`EnvFileErrorKind` 14) |
| `flow/`(9 ファイル)、`graph/`(4)、`plan/`(2) | Service/Model | 判断・記録・試行、図、計画 |
| `test_support.rs`(49) | Test | 単体テストの補助(`#[cfg(test)]`) |

### crates/runtime/src(conductor-runtime)

| パス | 分類 | 内容 |
|------|------|------|
| `lib.rs`(148) | 構成 | 公開の口。`#![deny(unsafe_code)]` |
| `types.rs`(204)、`error.rs`(193) | Model/Utility | `CommandLine`、`InterruptSignal` ほか。`CommandErrorKind` 2、`StateErrorKind` 6、固定の理由の文 `pub(crate) mod reason`(97-133) |
| `split.rs`(305)、`runner.rs`(709)、`wait.rs`(53) | Service | command の分割、起動・待ち・出力の写し(`DRAIN_LIMIT` 48)、待機 |
| `log.rs`(209)、`clock.rs`、`envfile.rs`、`bounded_read.rs`、`temp_file.rs`、`file_create.rs`(136) | Repository/Utility | ログのファイルと `LogOutcome`、時計、`.env`、上限つきの読み取り、一時ファイル、`CreateError` 5 |
| `state/reader.rs`(637)、`writer.rs`(380)、`reset_all.rs`(156) | Repository | ステートの読み書き(`TOP_KEYS` 192、`JOB_KEYS` 205、`ATTEMPT_KEYS` 208) |
| `platform/mod.rs`、`unix.rs`(136)、`windows.rs` | Configuration/OS | プロセスグループ、シグナルの送信(`#![allow(unsafe_code)]` 20) |
| `bin/conductor-test-helper.rs`(141) | Test | テスト専用の補助バイナリ(モード `echo`・`run`・`exit`・`env`・`cwd`・`pid`・`sleep`・`streams`・`orphan`) |

### crates/cli/src(conductor-cli)

| パス | 分類 | 内容 |
|------|------|------|
| `main.rs`(28)、`lib.rs`(191) | Controller | `run_cli`、`run_cli_with`。最後が `#[cfg(test)]\nmod tests;`(190-191) |
| `args/mod.rs`(341)、`options.rs`(323)、`tokens.rs`(62)、`values.rs`(100) | Controller | 引数の解釈(v0.10.4 で `args.rs` を分けた)。入口と文法の表と `build_command` の手順、オプションの表と検査の順、字句、値の解釈 |
| `types.rs`(322) | Model | `CommandKind`(53。`ALL` 68)、`GraphFormat`(148)、`--interval` の定数(215-219)、`UsageErrorKind`(267) |
| `ctx.rs`、`step.rs`、`run.rs`、`pipeline.rs`、`dry_run.rs`、`aux_commands.rs`、`run_id.rs` | Service | 流れ |
| `deps.rs`(303) | Configuration | 差し替え口の trait と本番の実装 |
| `exit.rs`、`panic_hook.rs` | Utility | 終了コード、パニックのフック(`mod tests` 50) |
| `platform/` | Configuration/OS | シグナルの監視、色と画面の消去の可否 |
| `report/mod.rs`(195)、`event.rs`(293)、`render.rs`(351)、`lines.rs`(184)、`escape.rs`(39) | Controller(表示) | `Reporter` と振り分け、出来事の型、変種ごとの組み立て(`help` 348)、1 行の組み立て、エスケープ(v0.10.4 で分けた) |
| `report/messages.rs`(780) | Static | 英日の文言(`Text` 33、`USAGE` 73-145、`HEADER_*`) |
| `report/watch.rs`、`graph_text.rs`、`graph_mermaid.rs`、`graph_dot.rs`、`plan_text.rs`、`init_template.rs` | Utility(整形) | 表、図、計画、ひな形 |
| `bin/conductor-cli-test-helper.rs`(162) | Test | テスト専用の補助バイナリ |
| `tests/`(12 ファイル) | Test | 単体テスト(下の「テストの配置」) |

### crates/converter/src(conductor-converter)

`lib.rs`(`convert`、`convert_text`。最後が `#[cfg(test)] mod tests;` 160-161)、`types.rs`、`error.rs`(`ConversionErrorKind` 41-48、6 種)、`intake.rs`、`raw.rs`、`yaml_read.rs`、`toml_read.rs`、`scalar.rs`、`resolve.rs`、`yaml_write.rs`、`toml_write.rs`、`tests/`(4 ファイル)。

## テストの配置

| 場所 | 内容 |
|------|------|
| `crates/core/tests/`(36。補助 `common/`(`mod.rs`、`kinds.rs`)、`graph_common/`、`fixtures/`) | 定義、`.env`、流れ、試行、時刻、図、計画、性能、NFR |
| `crates/runtime/tests/`(16。補助 `common/`) | 起動(`runner_basic`・`runner_log`・`runner_signal`)、ステート、`.env`、待ち、NFR |
| `crates/cli/tests/`(27。補助 `common/`(`mod.rs`、`fakes.rs`)、`bin_support/`、`signal_support/`、`fixtures/`) | 流れのテスト、実バイナリのテスト、シグナル、デモ、NFR、MSRV、仕様書の数(`spec_numbers.rs`) |
| `crates/converter/tests/`(2) | 受け入れ、安全性 |
| ファイルの末尾の `#[cfg(test)] mod tests { … }`(38 か所: core 16、runtime 12、converter 9、cli 1(`panic_hook.rs`)) | 単体テスト。すべてファイルの最後の項目 |
| `crates/cli/src/tests/`(12)、`crates/converter/src/tests/`(4) | 単体テスト。`lib.rs` の最後の `#[cfg(test)] mod tests;` から読む(合わせて `mod tests` は 40 か所) |

### 単体テストの置き場所の実態(この intent の A-2)

- core と runtime は、すべてファイルの末尾の `mod tests`。core の `flow/*`・`consistency`・`types` の `mod tests` は `crate::test_support` を使い、runtime の `runner.rs` の `mod tests` は `crate::split::check_command` を使う(ほかのモジュールを使うものもファイルの末尾にある)。
- cli は、本体のモジュール(`args/`、`report/`、流れ)に `mod tests` を持たず、`src/tests/` にまとめる(例外は `panic_hook.rs`)。`src/tests/` の各ファイルが使うモジュール:

| ファイル | 使うモジュール |
|----------|----------------|
| `args_grammar.rs`(69 テスト) | `args`、`run_id`、`types`、`common` |
| `docs.rs`(22) | `report::{init_template, messages, graph_text, plan_text}`、`types`、README |
| `escape_table.rs`(3) | `report` のエスケープ(core の `escape_display` と比べる) |
| `exit_codes.rs`(7) | `exit` だけ |
| `graph_dot.rs`(9)、`graph_report.rs`(31) | `report` の図の子と `types` |
| `init_template.rs`(7)、`plan_report.rs`(10) | `report` の子 1 つと `types` |
| `report_messages.rs`(45) | `report`、`types`、`common` |
| `common/mod.rs`・`common/kinds.rs` | `deps`、`types`。`#[path = "../../../tests/common/fakes.rs"]` で統合テストの偽の実装を共有 |

- converter は、往復・受け入れ・ランダムな入力・展開のように木を比べるテストを `src/tests/`(`convert_roundtrip` 15、`nfr_security` 2、`read_resolve` 28)、ほかはファイルの末尾の `mod tests`(9 か所)。
- 置き場所に関わる検査: cli の `tests/nfr_source.rs` は `src/tests/` を OS の分岐と `panic!(` の検査から除き、`#[path]`・`include!` 系を `src/tests/` の外で禁じ、`lib.rs` の最後の宣言を確かめる。runtime の `tests/nfr_source.rs` は、ファイルの最初の `#[cfg(test)]` より前を製品のコードとして検査する(末尾に置く前提)。
- `team.md` の Testing Posture(`aidlc/spaces/default/memory/team.md:32`)は、両方の置き場所があることを数とともに書くが、どちらに置くかの決まりは書いていない。

## コードの型(パターン)

- **純粋な中核と入出力の殻**: 判断・記録・時刻・図・計画は core の純粋な関数。入出力は runtime と cli の `deps` に限る。
- **差し替え口(依存の注入)**: `Deps { runtime, sink, env, signals }` を `run_cli_with` に渡す。
- **private のモジュールと `pub use`**: cli の全モジュールと core の `walk` は private。分けた子は親の `pub use` で今のパスを保つ。
- **`impl` の子モジュール**: `walk/` の子は `impl Walker<'_>` を持ち、親が呼ぶものだけを `pub(super)` にする。
- **表に性質を 1 か所**: `args/options.rs` の `OPTIONS` と `CHECKS`、`walk` のキーの表、`state/reader.rs` のキーの表。
- **固定の文のエラー**: 種類ごとの文を `messages.rs` か `label()`/`reason()` の 1 か所に持つ。
- **リポジトリのファイルを読むテスト**: `CARGO_MANIFEST_DIR` からの相対パスで根を求め、README・`Cargo.toml`・`ci.yml`・ソース・仕様書・デモを読む(`docs.rs`、`msrv_consistency.rs`、`nfr_source.rs`、`spec_numbers.rs`)。
- **テスト専用の補助バイナリ**: 実際の子プロセスの動き(出力、シグナル、孫)を、配布しないバイナリのモードで作る。
- **文書の規則番号**: `//!`・`///` に BR/NFR/FR の番号と、版の Unit を書く。
