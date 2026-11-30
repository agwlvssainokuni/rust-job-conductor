# API の文書

`conductor` には、ネットワークの API(HTTP、gRPC など)は無い。外部の面は、(1) コマンドライン、(2) 定義ファイルの書式、(3) `.env` の書式、(4) ステートファイルの書式、(5) ジョブへ渡す環境変数、(6) 終了コードと標準出力・標準エラー、(7) ログのファイル、の 7 つ。内部の面は、4 クレートの公開の関数と型(8)と、テストが使う crate の中の口(9)。仕様書の数と全文の現れ方は 10 にまとめる。この intent は外部の面を変えない。

## 1. コマンドライン(`crates/cli/src/args/`、`types.rs`)

```text
conductor run      [-v] [--config <パス>] [--run-id <ID>] [--remove-on-complete] [--dry-run [--assume <ジョブID>=<終了コード>]...] <ジョブID>
conductor pipeline [-v] [--config <パス>] [--run-id <ID>] [--remove-on-complete] [--dry-run [--assume <ジョブID>=<終了コード>]...] <パイプライン名>
conductor watch    [--config <パス>] [--run-id <ID>] [--follow [--interval <秒>]]
conductor reset    [--config <パス>] [--run-id <ID> | --all]
conductor validate [-v] [--config <パス>] [<パイプライン名>]
conductor graph    [-v] [--config <パス>] [--format <text|mermaid|dot>] [--state [--run-id <ID>]] [<パイプライン名>]
conductor init     [--config <パス>|-] [--force] [<パイプライン名>]
conductor convert  <ファイル> --to <yaml|toml>
conductor --help | -h | --version | -V
```

- コマンドは 8 つ(`CommandKind`、`crates/cli/src/types.rs:53`。公開の `ALL: [CommandKind; 8]` は `:68`)。
- オプションは 13(`args/options.rs` の `Opt` と表 `OPTIONS`)。検査の順は表 `CHECKS`。誤りは最初の 1 つだけを報告する。
- `--interval <秒>` は `--follow` と一緒のときだけ、1〜3600、既定 2(`types.rs:215-219`)。`--format` は `text`・`mermaid`・`dot`(`GraphFormat`、`types.rs:148`)。
- 使い方の誤り(`UsageErrorKind`、`types.rs:267`、8 種): `UnknownCommand`、`MissingArgument`、`UnexpectedArgument`、`UnknownOption`、`OptionNotAllowed`、`MissingValue`、`InvalidValue`、`UnknownJob`。終了コード 68。
- `--help`・`-h`: 使い方の全文を標準出力に出して 0。全文は `crates/cli/src/report/messages.rs:73-145` の `USAGE: Text { en, ja }`(英語 34 行、日本語 33 行。末尾は改行)。出力は `report/render.rs:348-350` の `help()` = `USAGE.get(言語)` そのもの。使い方の誤りでは、誤りの行 + 空行 + 同じ全文を標準エラーへ(`report/lines.rs:108` の `usage_text`)。
- `--version`: `conductor <版>`(今は `conductor 0.10.4`。期待値は `crates/cli/tests/binary_basic.rs:267`)。

## 2. 定義ファイル(TOML。`crates/core/src/definition/`)

| 場所 | キー | 数(表) |
|------|------|----------|
| 根 | `format_version`、`pipeline`、`job` | 3(`ROOT_KEYS`) |
| `[pipeline]` | `name`、`description`、`run_id_env`、`remove_on_complete`、`env`、`env_file`、`retry`、`log_dir`、`unset_env` | 9(`PIPELINE_KEYS`、`walk/mod.rs:56`) |
| `[[job]]` | `id`、`command`、`warning_exit_codes`、`success_exit_codes`、`transitions`、`retry`、`env`、`env_file`、`unset_env` | 9(`JOB_KEYS`、`walk/mod.rs:67`) |
| 遷移 | `on`、`next` | 2 |
| `[job.retry]`・`[pipeline.retry]` | `exit_codes`、`max`、`interval`、`multiplier`、`max_interval` | 5(`RETRY_KEYS`、`walk/retry.rs`) |

誤りは `DefinitionErrorKind` の 34 種(`crates/core/src/error.rs:34`)。表示は `<ファイル>:<行>: <種類>: <理由>`。大きさの上限 1 MiB、入れ子 32 段。

## 3. `.env` の書式

`KEY=VALUE`、`#` のコメント、引用符。展開しない。上限 1 MiB、10,000 項目。誤りは `EnvFileErrorKind` の 14 種(`crates/core/src/envfile/mod.rs:74`)。

## 4. ステートファイル(TOML。`crates/runtime/src/state/`)

- 場所: `<定義ファイル名>.state`、run ID があれば `<定義ファイル名>.<run-id>.state`。
- キー: 最上位 10(`TOP_KEYS`)、ジョブ 5(`JOB_KEYS`)、試行 2(`ATTEMPT_KEYS`)。読み取りは厳格、書き込みは原子的。
- `StateErrorKind`(6 種、`crates/runtime/src/error.rs:52`): `Unreadable`、`TooLarge`、`Corrupt`、`VersionMismatch`、`WriteFailed`、`RemoveFailed`。終了コード 65。理由の文は `error.rs` の `mod reason`(27 個。試行の 3 つは `NO_ATTEMPT` 124、`BAD_TIME` 126、`UNFINISHED_ATTEMPT` 128)。
- `CommandErrorKind`(2 種、`error.rs:25`)、`MismatchKind`(3 種、`crates/core/src/consistency.rs:21`)、`CreateError`(5 種、`crates/runtime/src/file_create.rs:39`)。

## 5. ジョブへ渡す環境変数

親の環境から `unset_env` を除き、`[pipeline].env_file` < `[pipeline.env]` < `[job].env_file` < `[job.env]` < 自動の変数(`CONDUCTOR_PIPELINE`、`CONDUCTOR_JOB_ID`、`CONDUCTOR_RUN_ID`、`CONDUCTOR_ATTEMPT`)の順に足す。

## 6. 終了コードと出力(`crates/cli/src/exit.rs`、`report/`)

| コード | 意味 |
|--------|------|
| 0 | 成功、警告、スキップ、補助のコマンドの成功、`--help`、`--version`、`watch --follow` の完了・止まった・消えた・中断 |
| ジョブの値 | エラーのジョブの終了コード(0〜255 に合わせる。0 になるなら 1) |
| 1 | 成功コードに含まれない 0 |
| 64 | 定義の誤り(`.env`、command、`unset_env` の重なりを含む) |
| 65 | ステートの誤り、食い違い、標準出力に書けない、`init` が作れない |
| 66 | 拒否(順序外) |
| 67 | 変換の誤り(`ConversionErrorKind` 6 種、`crates/converter/src/error.rs:41`) |
| 68 | 使い方の誤り |
| 69 | `init` の作る先が既にある |
| 70 | 内部の誤り(パニック、シグナルの準備の失敗) |
| 127 | 起動できなかった(ログのファイルを作れなかったときを含む) |
| 128 + 番号 | シグナルによる終了、または中断 |

表示の水準: Error と Notice は常に標準エラー、Verbose は `-v` のときだけ標準エラー、Output は標準出力。言語は `LC_ALL` → `LC_MESSAGES` → `LANG`(`ja` で始まれば日本語)。

## 7. ログのファイル(`crates/runtime/src/log.rs`、`runner.rs`)

- 名前: `<safe_log_stem(ジョブID)>.<format_compact(開始の時刻)>.<試行の番号>.log`。UNIX 系は 0600。`conductor` は消さない。
- `run_job` は `(JobExecution, LogOutcome)` を返す。`LogOutcome { log_not_created, write_failed, output_cut_short }`(どれも `Option<PathBuf>`)。作れなければ起動せず 127(`log_not_created`)。ファイルへの書き込みの失敗は `write_failed`。子の終了の後、写すスレッドの終わりを `DRAIN_LIMIT`(2 秒、`runner.rs:48`)まで待ち、待ち切れたら `output_cut_short`(cli は `LogOutputCutShort` の警告の 1 行を出す。終了コードは変わらない)。

## 8. ライブラリの公開の口(4 クレート)

| クレート | 公開の口 |
|----------|----------|
| conductor-core | `load_definition`、`parse_definition`、判断・記録・試行の関数、`pipeline_activity`、`check_consistency`、`.env` の関数、時刻、`graph`、`plan_pipeline`・`plan_run`、`RunId`、`escape_display`、誤りの種類(`DefinitionErrorKind`、`EnvFileErrorKind`、`MismatchKind`) |
| conductor-runtime | `check_command`、`run_job`、`LogTarget`・`LogOutcome`、`now`、`open_log_file`・`safe_log_stem`、`wait_for`、`load_env_files`、ステートの読み書きと削除、`create_file`、誤りの型(`CommandErrorKind`、`StateErrorKind`、`CreateError`)。`DRAIN_LIMIT` と `mod reason` は crate の中だけ |
| conductor-converter | `convert`、`convert_text`、`ConversionError`・`ConversionErrorKind` |
| conductor-cli | `run_cli`、`run_cli_with`、`install_panic_hook`、trait `Runtime`・`Sink`・`Env`・`Signals` と本番の実装、`Deps`、`SignalError` |

## 9. テストが使う crate の中の口

- cli の `src/tests/`(単体テスト)は `crate::args::parse_args`、`crate::report::{DisplayEvent, Reporter, StateContext, ResultDetail, FramePrefix, escape_name, escape_full}`、`crate::report::messages::*`(`USAGE` を含む)、`crate::report::{graph_text, graph_mermaid, graph_dot, plan_text, init_template}`、`crate::types::*`、`crate::exit::*`、`crate::deps::{Env, Sink}` を使う。
- cli の統合テスト(`tests/`)は、公開の口(`run_cli_with` と差し替え口)、実バイナリ、リポジトリのファイル(文字列として読む)だけを使う。`UsageErrorKind`・`USAGE` などの crate の中の値は、統合テストからはソースの文字列でしか取れない。
- runtime の `mod tests` は `runner.rs` の private の `wait_loop`・`copy_stream`・`wait_copiers`・`Shared` を直接試す。統合テスト(`runner_log.rs`)は公開の `run_job` だけを使う。

## 10. 仕様書の中の数と全文(この intent の B-1・B-2)

行は `946c009`。`R` = `docs/spec/rust/`、`L` = `docs/spec/language-agnostic/`。

| 数 | 実装 | 仕様書の主な現れ方 |
|----|------|--------------------|
| 使い方の誤り 8 | `UsageErrorKind`(`cli/src/types.rs:267`) | R10:222「(8 種)」、R08:111 の 4.2 の表(115-122、8 行)、L10:232「8 種:」、L08:113 の表(117-124)、L11:784(AC-348)「8 種類」 |
| ステートの誤り 6 | `StateErrorKind`(`runtime/src/error.rs:52`) | R10:139、R08:187 の表(193-198)、R06:325-330 の表、L10:156、L08:199-204、L06:418-423 |
| 変換の誤り 6 | `ConversionErrorKind`(`converter/src/error.rs:41`) | R10:181、R02:157(同じ行に版の注記)、R09:303 と表 307-312、R08:256-261、L10:194、L09:400 と表 404-409、L08:269-274 |
| `command` の誤り 2 | `CommandErrorKind`(`runtime/src/error.rs:25`) | R10:137、R08:184-185、L10:154、L08:188-189 |
| ファイルの作成の誤り 5 | `CreateError`(`runtime/src/file_create.rs:39`) | R10:142、L10:150、L06:616 と表 620-624。R08・L08 の 4.13 の表は成功の行などが混ざる(R08 は本体 370-377 の 8 行) |
| 食い違い 3 | `MismatchKind`(`core/src/consistency.rs:21`) | R10:141、L10:158、R08・L08 の 4.6 の表(`MISMATCH` の行 + 3 行) |
| コマンド 8 | `CommandKind`(`cli/src/types.rs:53`、`ALL` 68) | R04:10「8 つ」と「v0.8.0 以前は 6 つ」が同じ行、R04:107「8 コマンド(v0.8.0 以前は 6 コマンド)」、R12:254、L04:8、L04:125、L12:280 |
| 試行の理由 3 | `mod reason` の `NO_ATTEMPT`・`BAD_TIME`・`UNFINISHED_ATTEMPT`(`runtime/src/error.rs:124-128`) | R10:168-170(名前つきの表の行)、R12:200(名前)、L12:224「試行の 3 つの理由」(名前なし) |

`--help` の全文: R08:519「## 8. 使い方(`--help`)全文」の 8.1 英語(` ```text ` 527-562)と 8.2 日本語(566-600)、L08:544 の 8.1(552-587)と 8.2(591-625)。4 つのブロックの中身は、`USAGE.en`・`USAGE.ja` と 1 文字も違わない(`946c009` で比べた)。前置きの版の履歴(v0.9.x、v0.8.0 以前)は 8.1 の前の文にあり、ブロックの中には無い。
