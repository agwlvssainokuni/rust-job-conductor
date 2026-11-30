# API の文書

`conductor` には、ネットワークの API(HTTP、gRPC など)は無い。外部の面は、(1) コマンドライン、(2) 定義ファイルの書式、(3) `.env` の書式、(4) ステートファイルの書式、(5) ジョブへ渡す環境変数、(6) 終了コードと標準出力・標準エラー、(7) ログのファイル、の 7 つ。内部の面は、4 クレートの公開の関数と型(8)、crate の中の口(9)、テスト専用の補助バイナリのコマンドライン(10)。この intent は外部の面と公開の範囲を変えない(関数の分割は crate の中、補助の口はテスト専用)。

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
- オプションは 13(`args/options.rs` の `OPTIONS`)。検査の順は表 `CHECKS`。誤りは最初の 1 つだけを報告する。
- 使い方の誤り(`UsageErrorKind`、`types.rs:267`、8 種)は終了コード 68。
- `--help`・`-h`: 使い方の全文(`crates/cli/src/report/messages.rs:73-145` の `USAGE`)を標準出力に出して 0。
- `--version`: `conductor <版>`(今は `conductor 0.10.5`。期待値は `crates/cli/tests/binary_basic.rs:267`)。

## 2. 定義ファイル(TOML。`crates/core/src/definition/`)

| 場所 | キー | 数 |
|------|------|----|
| 根 | `format_version`、`pipeline`、`job` | 3 |
| `[pipeline]` | `name`、`description`、`run_id_env`、`remove_on_complete`、`env`、`env_file`、`retry`、`log_dir`、`unset_env` | 9(`PIPELINE_KEYS`、`walk/mod.rs:56`) |
| `[[job]]` | `id`、`command`、`warning_exit_codes`、`success_exit_codes`、`transitions`、`retry`、`env`、`env_file`、`unset_env` | 9(`JOB_KEYS`、`walk/mod.rs:67`) |
| 遷移 | `on`、`next` | 2 |
| `[job.retry]`・`[pipeline.retry]` | `exit_codes`、`max`、`interval`、`multiplier`、`max_interval` | 5 |

誤りは `DefinitionErrorKind` の 34 種。表示は `<ファイル>:<行>: <種類>: <理由>`。大きさの上限 1 MiB、入れ子 32 段。`log_dir` の相対パスは定義ファイルのディレクトリで解決する(`crates/cli/src/step.rs:306-316` の `resolve_log_dir`)。

## 3. `.env` の書式

`KEY=VALUE`、`#` のコメント、引用符。展開しない。上限 1 MiB、10,000 項目。誤りは `EnvFileErrorKind` の 14 種。

## 4. ステートファイル(TOML。`crates/runtime/src/state/`)

- 場所: `<定義ファイル名>.state`、run ID があれば `<定義ファイル名>.<run-id>.state`。
- キー: 最上位 10(`TOP_KEYS`)、ジョブ 5(`JOB_KEYS`)、試行 2(`ATTEMPT_KEYS`)。読み取りは厳格、書き込みは原子的。
- 書き込みの耐久性: 試行の始まりは `Fast`、ジョブの結果と中断の記録は `Durable`。
- `StateErrorKind` 6 種(終了コード 65)、`CommandErrorKind` 2 種、`MismatchKind` 3 種、`CreateError` 5 種。

## 5. ジョブへ渡す環境変数

親の環境から `unset_env` を除き、`[pipeline].env_file` < `[pipeline.env]` < `[job].env_file` < `[job.env]` < 自動の変数(`CONDUCTOR_PIPELINE`、`CONDUCTOR_JOB_ID`、`CONDUCTOR_RUN_ID`、`CONDUCTOR_ATTEMPT`。`crates/core/src/envfile/merge.rs:120-127`)の順に足す。`CONDUCTOR_ATTEMPT` は、その呼び出しの中のリトライの回数 + 1(再開すると 1 に戻る)。ログのファイルのパスを渡す変数は無い。

## 6. 終了コードと出力(`crates/cli/src/exit.rs`、`report/`)

| コード | 意味 |
|--------|------|
| 0 | 成功、警告、スキップ、補助のコマンドの成功、`--help`、`--version`、`watch --follow` の完了・止まった・消えた・中断 |
| ジョブの値 | エラーのジョブの終了コード(0〜255 に合わせる。0 になるなら 1) |
| 1 | 成功コードに含まれない 0 |
| 64 | 定義の誤り(`.env`、command、`unset_env` の重なりを含む) |
| 65 | ステートの誤り、食い違い、標準出力に書けない、`init` が作れない、完了を判定できない |
| 66 | 拒否(順序外) |
| 67 | 変換の誤り(`ConversionErrorKind` 6 種) |
| 68 | 使い方の誤り |
| 69 | `init` の作る先が既にある |
| 70 | 内部の誤り(パニック、シグナルの準備の失敗) |
| 127 | 起動できなかった(ログのファイルを作れなかったときを含む) |
| 128 + 番号 | シグナルによる終了、または中断 |

表示の水準: Error と Notice は常に標準エラー、Verbose は `-v` のときだけ標準エラー、Output は標準出力。言語は `LC_ALL` → `LC_MESSAGES` → `LANG`(`ja` で始まれば日本語)。リトライの知らせ(`RetryScheduled`)とログの警告(`LogWriteFailed`、`LogOutputCutShort`)は Notice、ジョブの結果は Verbose(`report/event.rs:262-293`)。

## 7. ログのファイル(`crates/runtime/src/log.rs`、`runner.rs`)

- 名前: `<safe_log_stem(ジョブID)>.<format_compact(開始の時刻)>.<試行の番号>.log`。同じ名前があれば `-2`〜`-1000` を足す。UNIX 系は 0600。`conductor` は消さない。
- 開始の時刻は cli が試行ごとに `Runtime::now` で取る(`step.rs:225`)。ファイルは起動の前に作る(`runner.rs:159`)。
- `run_job` は `(JobExecution, LogOutcome)` を返す。`LogOutcome { log_not_created, write_failed, output_cut_short }`(どれも `Option<PathBuf>`)。子の終了の後、写すスレッドの終わりを `DRAIN_LIMIT`(2 秒、`runner.rs:48`)まで待ち、待ち切れたら `output_cut_short`(cli は Notice の 1 行 `output continued after the job ended; the rest is not in the log file` を出す。終了コードは変わらない)。

## 8. ライブラリの公開の口(4 クレート)

| クレート | 公開の口 |
|----------|----------|
| conductor-core | `load_definition`、`parse_definition`、判断・記録・試行の関数(`decide_from_state`、`classify_and_decide`、`apply_outcome`、`apply_skip`、`apply_interrupt`、`resume_point_on_interrupt`、`start_attempt`、`end_attempt`、`cancel_attempt`、`retry_decision`、`initial_state`)、`merge_env`、`pipeline_activity`、`check_consistency`、時刻、`graph`、`plan_pipeline`・`plan_run`、`RunId`、`escape_display`、誤りの種類 |
| conductor-runtime | `check_command`、`run_job`、`LogTarget`・`LogOutcome`、`now`、`open_log_file`・`safe_log_stem`、`wait_for`、`load_env_files`、ステートの読み書きと削除、`create_file`、誤りの型。`DRAIN_LIMIT` と `mod reason` は crate の中だけ |
| conductor-converter | `convert`、`convert_text`、`ConversionError`・`ConversionErrorKind` |
| conductor-cli | `run_cli`、`run_cli_with`、`install_panic_hook`、trait `Runtime`・`Sink`・`Env`・`Signals` と本番の実装、`Deps`、`SignalError` |

## 9. crate の中の口(この intent の分割の対象)

| 関数 | 可視性 | 呼ぶ側 |
|------|--------|--------|
| `run_pipeline(ctx, cmd) -> i32`(`crates/cli/src/pipeline.rs:41`) | `pub(crate)` | `lib.rs:179` |
| `run_job_with_retry(ctx, session, job, line, state) -> Result<(JobExecution, LogOutcome), i32>`(`crates/cli/src/step.rs:189`) | private | `run_step`(`step.rs:137`) |
| `Walker::deliver(&mut self, value) -> Result<(), ConversionError>`(`crates/converter/src/resolve.rs:315`) | private(`impl` の中) | `Walker::run`(`resolve.rs:531`) |

分けて足す関数も、元と同じか狭い可視性(private)に置けば、公開の範囲は変わらない。cli は全モジュールが private、converter の `resolve` は crate の中なので、どれもクレートの外からは見えない。

## 10. テスト専用の補助バイナリのコマンドライン(配布しない)

| 補助 | 書式 | 使う側 |
|------|------|--------|
| `conductor-test-helper`(`crates/runtime/src/bin/conductor-test-helper.rs`) | `[--out <file>] [--await-log <file>] <mode> [args...]`。`--await-log` は `echo`・`streams` だけが使い、標準出力と標準エラーに書いた合計のバイト数以上にログの大きさがなるまで 10ms ごとに待つ(10 秒で 98)。`--out` と一緒なら待たない | runtime の統合テスト(`CARGO_BIN_EXE_conductor-test-helper`) |
| `conductor-cli-test-helper`(`crates/cli/src/bin/conductor-cli-test-helper.rs`) | `[--out <file>] <mode> [args...]`。モード `exit`・`run`・`echo`・`env`・`say <out> <err> [n]`・`sleep`・`timing`・`burn`・`flood <bytes>`。待ちの口は無い | cli の統合テスト(`CARGO_BIN_EXE_conductor-cli-test-helper`) |

仕様書 `docs/spec/rust/11-quality-and-build.md:319-350` は両方の表を持つが、runtime の `--await-log` は書かれていない。
