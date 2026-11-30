# 開発者のコードの走査(v0106-log-tests-split)

- 対象: リポジトリ `rust-job-conductor` の全体(Full rescan、深さ Minimal)
- commit: `8098a94e0fd7aec80deac21b3465a412c66b4b08`(走査の前の snapshot。paths は `./`)
- 日付: 2026-12-01
- 走査は読むだけ。テスト・ビルド・プログラムは走らせていない。数は `grep`・`find`・`wc`・`git` で数えた。

## Developer Code Scan Results

### Scan Coverage

- **Analyzed deeply**:
  - `./`(リポジトリの全体。前回の知識ベース(`946c009`、v0.10.5 の intent)と突き合わせ、`946c009..8098a94` の変更を確かめた。差はテストの補助と版と仕様書の版の記述だけで、本番のコードの差は無い)
  - `crates/cli/tests/binary_log.rs`(全 254 行)
  - `crates/cli/tests/bin_support/mod.rs`(全 160 行)
  - `crates/cli/src/bin/conductor-cli-test-helper.rs`(全 162 行)
  - `crates/runtime/src/bin/conductor-test-helper.rs`(全 213 行)
  - `crates/runtime/src/runner.rs`(`run_with_log`・`copy_stream`・`wait_copiers`、196-350)
  - `crates/runtime/src/log.rs`(15-144。ファイルの名前の決め方)
  - `crates/cli/src/step.rs`(全 423 行)
  - `crates/cli/src/pipeline.rs`(全 148 行)
  - `crates/converter/src/resolve.rs`(全 630 行)
  - 覆うテストの名前の一覧: `crates/cli/tests/flow_retry.rs`、`flow_pipeline.rs`、`flow_run.rs` の該当、`crates/converter/src/tests/read_resolve.rs`
  - 版の場所: `git show f773a91` の全差分と、`git grep -F 0.10.5` の全行
- **Skimmed only**:
  - `docs/spec/csharp/`、`docs/spec/go/`、`docs/spec/powershell/`、`docs/spec/python/`、`docs/spec/typescript/`(ファイルの数だけ)
  - `crates/core/tests/fixtures/`、`crates/cli/tests/fixtures/`、`crates/converter/tests/fixtures/`(構成だけ)
  - `demo/scripts/`、`demo/windows/scripts/`(構成だけ)
- **Left out**:
  - `target/`(ビルド出力。`.gitignore`)
  - `local-docs/`(個人の参照文書。`.gitignore`)
  - `.idea/`(IDE の設定)
  - `.claude/`、`aidlc/`(AI-DLC の導入物と作業場所。前回の知識ベースとこの intent の記録だけを読んだ)

### Packages Found

- `conductor-core` — lib — Rust — 定義の読み込みと検証、純粋な判断・記録・時刻・図・計画
- `conductor-runtime` — lib + テスト専用の bin `conductor-test-helper` — Rust — 起動・出力の写し・ログ・ステートの入出力
- `conductor-converter` — lib — Rust — YAML と TOML の変換
- `conductor-cli` — lib + bin `conductor` + テスト専用の bin `conductor-cli-test-helper` — Rust — 引数・流れ・表示・終了コード

### Build System

- **Type**: Cargo ワークスペース(`resolver = "3"`、edition 2024、`rust-version = "1.100"`)
- **Config Files**: `Cargo.toml`、`Cargo.lock`、`crates/{core,runtime,converter,cli}/Cargo.toml`
- **Build Dependencies**: cli → core、runtime、converter。runtime → core。循環なし。

### APIs Discovered

- コマンドライン — `crates/cli/src/args/` — 8 コマンド、13 オプション
- ライブラリの公開の口 — 4 クレートの `lib.rs`(詳細は staged の `api-documentation.md`)
- ネットワークの API は無い

### Frameworks & Libraries

- `toml` — 1.2.1 — 定義・ステート
- `thiserror` — 2.0.21 — エラー型
- `lexopt` — 0.3.2 — 引数の字句
- `saphyr-parser` — 0.3.4 — YAML
- `signal-hook` — 0.4.6 — シグナル(UNIX)
- `ctrlc` — 3.5.2 — Ctrl+C(Windows)
- `libc` — 0.2(ロック 0.2.191)— `kill`(UNIX)
- `tempfile` — 3.27.0 — 開発時
- `Cargo.lock` の差は `946c009` から 4 クレートの版だけ(パッケージの増減なし)

### Test Coverage

- **Test Directories**: `crates/*/tests/`、`crates/cli/src/tests/`、`crates/converter/src/tests/`、ファイルの末尾の `mod tests`
- **Test Frameworks**: Rust 標準の `#[test]` だけ
- **Coverage Config**: あり(CI の `coverage`。`cargo llvm-cov --fail-under-lines 80`。2 つのテスト専用の補助を除く)

今のテストの数(`8098a94`):

| クレート | `tests/` の直下の `.rs` | `src/tests/` の `.rs` | `#[test]` |
|----------|------------------------|------------------------|-----------|
| core | 36 | 0 | 472 |
| runtime | 16 | 0 | 259 |
| cli | 27 | 12 | 633 |
| converter | 2 | 4 | 116 |
| 合計 | 81 | 16 | 1,480 |

- `#[test]` は `grep -rE '^\s*#\[test\]' crates --include='*.rs'` の行の数(1,480)。v0.10.5 の前(`946c009`)の 1,472 から cli が 8 増えた(`spec_numbers.rs` 12 → 19、`src/tests/docs.rs` 22 → 23)。`team.md` の Testing Posture の数(1,480、81、12、4)と一致する。
- `src/tests/` の数は `mod.rs` と `common/` を含むすべての `.rs`。

### Code Quality Indicators

- **Linting**: `rustfmt`・`clippy -D warnings`(設定ファイルなし)。CI の `lint`
- **CI/CD**: `.github/workflows/ci.yml`、`release.yml`、`audit.yml`
- **Documentation**: `README.md`(955 行)、各モジュールの `//!`、`docs/spec/`(7 版 × 13 文書)

### Technical Debt Signals

- `crates/cli/tests/binary_log.rs` の 5 つのテストが、子の終了の後 2 秒(`DRAIN_LIMIT`)のうちに写すスレッドが終わることに頼る(下の 1)。
- 同じ前提は `crates/cli/tests/windows_demo.rs` の場面 15(405-427。ログの中身を `contains` で見る)、`crates/cli/tests/signals_real.rs:64` にもある(この intent の依頼の外)。
- `docs/spec/rust/11-quality-and-build.md:319-333` の runtime の補助の表に、v0.10.5 で足した `--await-log` が書かれていない(書式の行 321 も `[--out <file>] <モード>` のまま)。
- 長い関数: `run_job_with_retry`(114 行)、`Walker::deliver`(109 行)、`run_pipeline`(99 行)(下の 2)。
- `TODO`/`FIXME`/`HACK` は 0。

## この intent のための詳細

### 1. `crates/cli/tests/binary_log.rs`(254 行、`#[test]` 9)

#### 1.1 仕組み(何が 2 秒に頼るか)

- `crates/runtime/src/runner.rs:200-241` の `run_with_log` は、子の標準出力と標準エラーをパイプにし、流れごとの写すスレッド(`copy_stream`、311-336)が読んだ分を**先に端末へ書いて flush し、その後にファイルへ書く**(328-334)。
- 子の終了を観測した後(`wait_child`、227)、`wait_copiers(&done_rx, DRAIN_LIMIT)`(228、`DRAIN_LIMIT` は 48 の 2 秒)で写すスレッドの終わりを待つ。待ち切れたら `stop` を立て(230)、`output_cut_short` にログのパスを入れる。以後、写すスレッドは読んだ分をどこにも書かない(315・324)。
- cli は試行の後に `report_log_warnings`(`step.rs:319-326`)で `LogOutputCutShort` を出す。水準は Notice(`report/event.rs:277`)で、常に標準エラーに 1 行が足される。文は `output continued after the job ended; the rest is not in the log file`(`report/messages.rs:507-510`)。終了コードは変わらない。
- したがって、待ち切れたとき落ちうる確かめは 3 種: (a) 標準エラーの全文の比較(警告の行が足される)、(b) 端末(標準出力・標準エラー)の中身(残りが書かれない)、(c) ログのファイルの中身(残りが書かれない)。終了コードは変わらない。

#### 1.2 テストごとの表

起動するもの: どのテストも `conductor` の実バイナリ(`bin_support::Project::run` → `run_limited`、30 秒の上限)を動かし、定義の中のジョブの command は cli の補助 `conductor-cli-test-helper`(`helper_command`・`helper_command_out`)。runtime の補助 `conductor-test-helper` を使うテストは無い。

| 行 | テスト | ジョブの command(補助のモード) | `log_dir` | 2 秒に頼るか | 落ちうる確かめ | `--await-log` を付けられるか |
|----|--------|-------------------------------|-----------|--------------|----------------|------------------------------|
| 69-97 | `fr5_2_ファイルの中身はジョブの出力で_名前は安全な_id_時刻_試行の番号` | `say hello oops`(ジョブ ID `a/b`、`pipeline p`) | あり | 頼る | 標準出力 `"hello"`(80)、標準エラーの全文 `"oops"`(81)、ファイルの中身 `hellooops`/`oopshello`(92-96) | 付けられる(`say` に待ちを足す。待つ量は 4 + 5 = 9 バイト。ファイルは `logs/a_b.<時刻>.1.log`) |
| 99-112 | `br3_4_unix_系のログのファイルは_0600`(`cfg(unix)`) | `exit 0`(`run a`) | あり | 頼らない | 終了コード 0 と権限だけを見る。待ち切れても警告の行が出るだけで、どちらも変わらない | 不要(出力が無い) |
| 114-137 | `fr5_3_リトライで試行ごとに_3_つのファイルができる` | `say try- '' 75`(`[job.retry]` `exit_codes = [75]`、`max = 2`、`interval = "1s"`、`run flaky`) | あり | 頼る | 標準出力の全文 `"try-try-try-"`(126)、3 つのファイルの中身 `"try-"`(135)。標準エラー(リトライの知らせ)は見ない | 付けられる。ただし試行ごとに別のファイル(`flaky.<時刻>.<1〜3>.log`)で、前の試行のファイルも同じ大きさ(4 バイト)なので、試行の番号で選ぶ必要がある |
| 139-165 | `br5_1_ログを作れなければ起動せず_127_と_1_行` | `--out <marker> run a 0`(`log_dir` が定義ファイルそのもの) | 作れない | 頼らない | ジョブは起動せず、写すスレッドも無い | 不要 |
| 167-184 | `fr5_5_log_dir_のあり_なしで端末の出力が同じ` | `say out-1 err-1`、`say out-2 err-2 3`(`pipeline p`。2 つの Project で同じ `jobs` を共有) | あり・なし | 頼る(ありの側) | ありとなしの標準出力・標準エラーの全文の一致(179-180)、`"out-1out-2"`・`"err-1err-2"`(181-182) | ありの側だけに付けられる。なしの側に付けると、ファイルが現れず 10 秒待って 98 で終わる。`jobs` の共有をやめ、2 つの定義を作り分ける必要がある。2 つのジョブのファイルは同じ大きさ(10 バイト)なので、ジョブで選ぶ必要がある |
| 186-206 | `nfr1_3_16_mib_の出力でも端末とファイルが一致する` | `flood 16777216`(`run big`) | あり | 頼る | 標準出力の長さと中身(200-201)、ファイルの長さと中身(204-205)。待ち切れれば標準エラーに警告(198 の失敗の文に出るだけ) | 付けられる(`flood` に待ちを足す。待つ量は 16 MiB) |
| 208-225 | `nfr1_9_v_の行はジョブの出力の後に出る` | `say A-out A-err`、`say B-out B-err`(`pipeline -v p`) | あり | 頼る | 標準エラーの全文(219-223。警告の行が足されれば落ち、`A-err` の欠けでも落ちる)、標準出力 `"A-outB-out"`(224) | 付けられる。2 つのジョブのファイルは同じ大きさ(10 バイト)なので、ジョブで選ぶ必要がある |
| 227-243 | `br5_4_validate_graph_dry_run_はログのディレクトリを作らない` | `exit 0`(ジョブは起動しない) | あり | 頼らない | — | 不要 |
| 245-254 | `br1_1_log_dir_の誤りは_64` | `exit 0`(定義の誤り) | 誤り | 頼らない | — | 不要 |

補助の関数(テストではない): `definition_with`(28-34)、`names`(36-45)、`time_part`(47-57)、`flood_bytes`(59-67)。

頼るのは 5 つ(`fr5_2`、`fr5_3`、`fr5_5`、`nfr1_3`、`nfr1_9`)。モードは `say`(4 つ)と `flood`(1 つ)。

#### 1.3 ログのパスはテストから前もって分かるか

- 名前は `<safe_log_stem(ジョブID)>.<format_compact(started_at)>.<試行の番号>.log`(`crates/runtime/src/log.rs:117-123`、`134-137`)。同じ名前があれば `-2`〜`-1000` を足す(`MAX_SUFFIX`、32)。
- `started_at` は `conductor` のプロセスの中で `ctx.runtime.now()`(`step.rs:225`、本番は `conductor_runtime::now`)が試行ごとに取る。テストの側では決まらない(`fr5_2` は前後の時刻で挟んで確かめているだけ。75-77)。
- ディレクトリは分かる: 相対の `log_dir = "logs"` は定義ファイルのディレクトリで解決される(`step.rs:306-316`)。テストは `project.dir.path().join("logs")` で同じパスを持つ(`--config` に渡すのも `project.def_path()`)。
- ジョブ ID と試行の番号も分かる。ジョブには `CONDUCTOR_JOB_ID` と `CONDUCTOR_ATTEMPT` が渡る(`crates/core/src/envfile/merge.rs:120-127`。`CONDUCTOR_ATTEMPT` は `run_job_with_retry` の呼び出しの中のリトライの回数 + 1)。ログのパスそのものを渡す環境変数は無い。
- したがって、ファイルの完全なパスを command に書くことはできない。待つ側は「`log_dir` の中で、名前が `<stem>.` で始まり `.<試行の番号>.log` で終わる 1 つのファイル」を探して待つ形にする必要がある。
  - ディレクトリの中の「どれか 1 つのファイル」では足りない: `fr5_3` は前の試行のファイルが、`fr5_5`・`nfr1_9` は前のジョブのファイルが、同じ大きさで既にある(上の表)。
  - 選び方の候補: (i) 補助が `CONDUCTOR_ATTEMPT` を読んで試行の番号を決め、stem はテストが引数で渡す(ID `a/b` の stem は `a_b`。ほかのテストの ID はそのまま)。(ii) 補助が `CONDUCTOR_JOB_ID` も読み、stem を自分で作る(`conductor_runtime::safe_log_stem` は公開の関数なので cli のパッケージの bin から呼べるが、補助を本番のクレートに結ぶことになる)。(iii) テストが接頭辞(`<dir>/<stem>.`)と試行の番号を引数で渡す(`fr5_3` は 1 つの command を 3 回使うので、試行の番号は環境変数から取るしかない)。
  - ディレクトリはジョブの起動の前に作られ、ファイルも起動の前に `create_new` で作られる(`runner.rs:159` の `open_log_file` が spawn より前)。子が探す時点でファイルは必ずある。
- 端末とファイルの順: 写すスレッドは 1 かたまりごとに端末へ書いてからファイルへ書く(`runner.rs:328-334`)。ファイルの大きさが書いた量に届いた時点で、端末にもすべて書かれている。

#### 1.4 runtime の補助の `--await-log` の今の実装(`crates/runtime/src/bin/conductor-test-helper.rs`)

- 書式: `conductor-test-helper [--out <file>] [--await-log <file>] <mode> [args...]`(17)。`--out` の後に `--await-log` を読む(84-93)。`--out` と一緒なら待たない(94-97。R-01)。
- 待つ量: 標準出力と標準エラーに書いた合計のバイト数(`Cell<u64>`、100)。`emit` の標準出力(1 行 + 改行)と、`streams` の各行の成功した書き込みを数える(108-111、173-190)。
- 待ち方: `await_log(path, expected)`(58-75)。10 ms ごと(`AWAIT_INTERVAL`、52)に `std::fs::metadata(path).len()` を見て(無ければ 0)、`expected` 以上で戻る。10 秒(`AWAIT_LIMIT`、50)を超えたら、期待と実際のバイト数を標準エラーに書き、終了コード 98(`AWAIT_EXIT_CODE`、54)で終わる。
- 使うモードは `echo` と `streams` だけ(207-212)。待つのは `match` の後なので、`process::exit` で終わるモード(`run`・`exit`・`sleep`)では使えない。パスは完全なファイルのパス 1 つだけを受ける(ディレクトリや名前の型は受けない)。
- 使っているのは `crates/runtime/tests/runner_log.rs`(`helper_awaiting`、77-88)。runtime のテストは `LogTarget` を自分で作り、`started_at` を固定の値(`STARTED`、39)にするので、ログのパスを前もって計算できる(`log_path`、73)。
- cli のテストから使えるか: 使えない。
  - パスの得方: `env!("CARGO_BIN_EXE_<name>")` は同じパッケージの bin にしか定義されない。cli のテストからは `CARGO_BIN_EXE_conductor-test-helper` が無い(使っているのは `crates/runtime/tests/common/mod.rs:50` だけ)。
  - モード: `binary_log.rs` が使う `say`(標準出力と標準エラーに改行なしで書き、終了コード n で終わる)と `flood` は runtime の補助に無い。
  - パス: 完全なパスしか受けないので、時刻の決まらない cli のログには使えない(1.3)。
- よって、cli の補助 `conductor-cli-test-helper` に同じ働きの口が要る。足すときの要点:
  - `say` は `process::exit(number(2, 0))`(`conductor-cli-test-helper.rs:107`)で終わるので、待ちは flush(105-106)の後、`exit` の前に入れる。待つ量は `<out>` と `<err>` のバイト数の和(改行なし)。
  - `flood` は書いた量(`total`)を待つ。書き込みは子のパイプが写すスレッドに読まれるまで進まないので、終わる時点で残りはパイプの中の分だけ。待ちで詰まることは無い。
  - 待ち切れの扱い(10 秒、98)を runtime の補助に合わせるなら、`fr5_3` は 3 回の試行と 2 回の 1 秒の待ちがあり、最悪で 30 秒の `LIMIT` を超えうる(待ちが尽きるのは異常のときだけ)。
  - `#![forbid(unsafe_code)]`(37)を保つ。`cfg(unix)`/`cfg(windows)` は不要。cli の `nfr_source.rs` は `bin/` を `panic!(` の検査から除く(150)。
  - カバレッジは `bin/conductor-(cli-)?test-helper` を除く(`ci.yml`)ので、補助の行は数に入らない。
  - 仕様書 `docs/spec/rust/11-quality-and-build.md:335-350` の cli の補助の表と書式の行(337)、`binary_log.rs` の説明(277)を合わせる。runtime の補助の表(319-333)も `--await-log` を欠いている。

#### 1.5 `crates/cli/tests/bin_support/mod.rs` の補助のパスの得方

- `conductor_path()`(26-28): `env!("CARGO_BIN_EXE_conductor")`。
- `helper_path()`(30-32): `env!("CARGO_BIN_EXE_conductor-cli-test-helper")`。どちらもコンパイル時に Cargo が渡す、同じパッケージ(`conductor-cli`)の bin のパス(`crates/cli/Cargo.toml` の 2 つの `[[bin]]`。補助は `test = false`、`doc = false`)。
- `helper_command(rest)`(35-37): `'<helper_path>' <rest>`(パスを一重引用符で囲む)。`helper_command_out(out, rest)`(40-42): `'<helper>' --out '<out>' <rest>`。
- `--await-log` 用の組み立て(例: `helper_command_await(dir, stem, rest)`)は、まだ無い。足すなら、ここか `binary_log.rs` の中。`bin_support` は 8 つのテストのファイルが共有し、`#![allow(dead_code)]`(16)を持つ。
- `Project::run`(151-155)は `conductor <args> --config <def_path>` を `run_limited`(84-105、30 秒の `LIMIT`)で動かす。

### 2. 3 つの関数

#### 2.1 cli の `run_job_with_retry`(`crates/cli/src/step.rs:189-302`、114 行。`///` は 157-188)

まとまり:

| 行 | 役目 |
|----|------|
| 196-205 | 前置き: `signal`、`path`、`run_id` を借り、`log_dir` を `resolve_log_dir` で解決する(試行の外で 1 回) |
| 206-209 | ループの外の可変の状態: `retries_done: u32`、`last_wait_secs: u64`、`pending_end: Option<Timestamp>` |
| 213-224 | 試行の環境: `merge_env(..., EnvContext { attempt: retries_done + 1, .. })`(純粋) |
| 225-238 | 試行の始め: `started_at = ctx.runtime.now()`。`pending_end` があれば `end_attempt` で閉じ、`start_attempt` で足し、`ctx.write(.., Fast, JobNotStarted)?` |
| 239-249 | 起動: `LogTarget { dir, job_id, started_at, attempt }` を作り、`unset` を作って `ctx.runtime.run_job(line, &env.additions(), &unset, signal, target)` |
| 250-261 | 試行の終わり: `NotStarted` なら `cancel_attempt` で `None`、それ以外は `Some(ctx.runtime.now())`。続けて `report_log_warnings(ctx, &log)` |
| 262-274 | 判断: `retry_decision(job, &execution, retries_done, last_wait_secs)`。`Retry` でなければ `ended_at` で `end_attempt` して `return Ok((execution, log))` |
| 276-286 | リトライの準備: `pending_end = ended_at`(書かない)、`RetryScheduled` を表示 |
| 288-300 | 待機: `ctx.runtime.wait(wait_secs, signal)`。`Elapsed` なら `retries_done += 1`、`last_wait_secs = wait_secs`。`Interrupted(n)` なら `pending_end` で閉じて `return Ok((JobExecution::not_started(n), LogOutcome::default()))` |

値と受け渡し:

- 引数: `ctx: &mut Ctx`(時計・起動・待ち・書き込み・表示)、`session: &Session`(定義、パス、run ID、`.env`、合図)、`job`、`line`、`state: &mut PipelineState`(試行の記録をここで書き換え、呼び出し側が続けて使う)。
- 戻り値: `Result<(JobExecution, LogOutcome), i32>`。`?` は 1 か所(238、`Fast` の書き込みの失敗 → 65。起動の前なので起動しない)。早い `return` は 2 か所(273 リトライしない、298 待ちの中断)。
- 試行をまたいで持つのは `retries_done`、`last_wait_secs`、`pending_end` と `*state`。

呼ぶ側と呼ばれる側:

- 呼ぶ側: `run_step`(`step.rs:137`)だけ。`run_step` は `run.rs` の `run_individual` と `pipeline.rs` の `run_pipeline` から呼ばれる。
- 呼ばれる側: core の `merge_env`、`start_attempt`、`end_attempt`、`cancel_attempt`、`retry_decision`、`JobExecution::not_started`。cli の `resolve_log_dir`(306-316)、`report_log_warnings`(319-326)、`Ctx::write`(`ctx.rs:414-426`)、`Ctx::show`。差し替え口の `Runtime::now`・`run_job`・`wait`(`deps.rs:96-109`)。

覆うテスト(偽の `Runtime`/`Sink`/`Signals` を注入する流れのテスト):

- `crates/cli/tests/flow_retry.rs`(33 テスト): 回数と終わり方、`Durable` 1 回と試行の境目の `Fast`(132、307)、待ち時間の列(204)、知らせの言語(226)、待ちの中断(236、250、332)、再開で数え直し(264)、同じ分割済みのコマンド(438)、試行ごとの時刻と番号(470)、警告がリトライの知らせの前(495)、ログを作れない 127 はリトライしない(526、550)、試行の始まりと終わり(594)、待ちの間は試行が開いている(610)、次の試行の書き込みで閉じる(633)、中断で閉じて `Durable`(661)、リトライ 1 回で `Fast` 2 回と `Durable` 1 回(674)、中断で試行を足さない(684)、2 回目の始まりの書き込みの失敗で 65・起動しない(706)。
- `crates/cli/tests/flow_run.rs`: 試行の始まりの `Fast`(77、913)、`log_dir` の解決と時刻(518、537、548)、ログを作れない 127(558、583)、警告の 1 行ずつ(607)、偽の時計の値(905)、始まりの書き込みの失敗(930)、起動の失敗・ログを作れない試行(944、953)、起動前の合図で取り除く(969)、前の試行を残す(983、998)。
- `crates/cli/tests/flow_pipeline.rs`: 試行ごとのログの指定と時刻(507)、`log_dir` 無し(530)、途中で作れない(539)、待ち切れの警告(566)、試行の時刻(602、622)。
- 実バイナリ: `binary_log.rs` の `fr5_3`、`binary_basic.rs`・`unix_demo.rs`・`windows_demo.rs` のリトライの場面。

分け目の候補:

- (a) 前置きの `log_dir` の解決(199-205)→ `fn job_log_dir(session) -> Option<PathBuf>`。
- (b) 試行の環境(213-224)→ `fn attempt_env(session, job, attempt) -> EffectiveEnv`。
- (c) 試行の始め(225-238)→ `fn begin_attempt(ctx, session, job, state, pending_end: Option<Timestamp>) -> Result<Timestamp, i32>`(`started_at` を返す)。
- (d) 起動と終わりの時刻(239-261)→ `fn run_attempt(...) -> (JobExecution, LogOutcome, Option<Timestamp>)`。`report_log_warnings` をこの中に置くか外に置くか。
- (e) 待機(288-300)→ `fn wait_retry(ctx, signal, wait_secs) -> Result<(), i32 /* 合図の番号 */>`、または `WaitOutcome` のまま返して呼び出し側で閉じる。
- ループ自体と 3 つの可変の値は残す。あるいは `retries_done`・`last_wait_secs`・`pending_end` を 1 つの構造体(例: `RetryProgress`)にまとめる。

分けると変わりうること:

- 時計の呼び出しの回数と順: 1 試行につき `now()` は `started_at`(225)と、`NotStarted` 以外の `ended_at`(258)の 2 回。偽の時計は呼ばれた順に値を返すので、順や回数が変わると `flow_run.rs:905`・`flow_retry.rs:470`・`594`・`633` の時刻が変わる。`merge_env` と `now()` の前後は観測されない(`merge_env` は純粋)。
- ステートの書き込みの回数と時: 試行ごとに起動の前の `Fast` 1 回だけ。リトライの待ちの間は書かない(`pending_end` をメモリに持つ)。最後の `Durable` は呼び出し側(`run_step`、148)。`flow_retry.rs:674` が数を、`610`・`633` が中身を確かめる。
- 状態の更新の順: 次の試行では `end_attempt`(前の試行を閉じる)→ `start_attempt` → `write`。逆にすると開いた試行が 2 つになる。
- 表示の順: `report_log_warnings`(261)は `RetryScheduled`(280)より前(`flow_retry.rs:495`)。リトライしないときも警告は `return` の前に出る。
- 誤りの順: `?` は `Fast` の書き込みだけで、起動の前。書き込みの失敗の表示は `Ctx::write` の中。
- 中断の戻り値: 待ちの中断は `LogOutcome::default()` を返す(最後の試行のログの結果を捨てる)。これを変えると `report_execution` の `log_not_created` の扱いが変わる。

#### 2.2 converter の `Walker::deliver`(`crates/converter/src/resolve.rs:315-423`、109 行)

まとまり:

| 行 | 役目 |
|----|------|
| 316-319 | いちばん内側のフレームを取る。無ければ何もしない(`Ok(())`) |
| 320-328 | `Seq` なら `items.push(value)` して戻る。`Map` なら `node`・`next`・`phase.clone()` を写す |
| 329-332 | 今の組 `pair = pairs.get(next)`(行番号の取り出しに使う) |
| 334-346 | `Phase::Key`: 値が `Str` ならキー、違えば `record(NON_STRING_KEY)`。その後 `phase = KeyDone(key)` |
| 347-377 | `Phase::Val(key)`: `next += 1`、`phase = Idle`、`seen` に入れば `entries.push`、入らなければ重複。重複なら `DUPLICATE_KEY`(`Syntax`、行はキーのノード、経路なし)を返す |
| 378-419 | `Phase::MergeVal`: 値がマップか、マップだけの配列なら `maps` に集める。違えば `error_at(.., Unrepresentable, MERGE_NOT_MAP)` を返す。良ければ `merges.extend`、`next += 1`、`phase = Idle` |
| 420 | `Idle`・`KeyDone`: 何もしない |

値と受け渡し:

- `&mut self`(`stack`、`first_unrep`)、`value: Value`(所有を移す)。戻り値 `Result<(), ConversionError>`。`?` は無い。早い `return` は 3 か所(323 の `Seq`、369 の重複、402 のマージの誤り)。
- `self.stack.last_mut()` を 3 回借り直す(317、343、349、408)。`self.record`・`self.error_at` は `&self`/`&mut self` 全体を借りるので、フレームの可変の借りを手放してから呼ぶ形になっている(`phase` を写してから `match`)。

呼ぶ側と呼ばれる側:

- 呼ぶ側: `Walker::run`(531)だけ。`run` は `resolve_with_budget`(549-574)から、`resolve`(544-546)は `lib.rs:157` から。
- 呼ばれる側: `self.record`(220-224、経路は `self.path()` で今の `phase` から作る)、`self.error_at`(180-193、同じく `path()`)、`ConversionError::new`、`tree.line_of`。

覆うテスト:

- `crates/converter/src/tests/read_resolve.rs`(28 テスト): キーに使ったエイリアス(67)、マージキーの単独と並びと優先順位(73)、インラインのマップのマージキー(90)、引用符つきのマージキー(96)、値がマップでないマージキー(108)、エイリアスを通した重複するキー(123)、最初の表せない値とキーの場所(283)、失敗の順(393、406、422、439)、誤りの文に入力の値を含まない(448)。
- `resolve.rs` の末尾の `mod tests`(576-630、4 テスト。大きさの予算)、`crates/converter/src/tests/convert_roundtrip.rs`(15)、`crates/converter/tests/convert_ac.rs`(9)、`crates/converter/tests/nfr_security.rs`(11)、`crates/converter/src/tests/nfr_security.rs`(2)。

分け目の候補:

- `Phase` の 3 つの腕をそれぞれ関数に出す: `fn deliver_key(&mut self, value)`(334-346)、`fn deliver_val(&mut self, key, value, line_node)`(347-377)、`fn deliver_merge(&mut self, node, pair, value)`(378-419)。
- マージの値をマップの並びに直す部分(379-399)を、`self` を使わない関数 `fn merge_maps(value: Value) -> Option<Vec<Vec<(String, Value)>>>` に出す。
- 「次の組へ進む」(`next += 1; phase = Idle`。357-358、416-417)を 1 つのメソッドにまとめる。

分けると変わりうること:

- 経路の付き方: `record(NON_STRING_KEY)`(341)は `phase` が `Key` のうちに呼ぶので経路に `(非文字列キー)` が付く。`MERGE_NOT_MAP` の `error_at`(402)は `phase` が `MergeVal` のうちに呼ぶので経路に `<<` が付く。`phase` を先に書き換えると経路が変わる(`read_resolve.rs:283`・`108` が確かめる)。
- 重複の誤りの前の状態の更新: 重複のときも `next += 1`・`phase = Idle` を先に済ませてから返す(357-358)。誤りの経路は `None` なので表示は変わらないが、順を変えるなら同じ結果になるか確かめる。
- 誤りの優先: `first_unrep`(表せない値)は最初の 1 つだけを記録し、上限の超過や文法の誤りより後に返す(`resolve_with_budget` の 564-572)。`deliver` の中の `return Err` は即座に返る。`read_resolve.rs` の「失敗の順」の 4 テストが確かめる。
- 値の所有: `value` を移すので、腕を関数に分けても複製は増やさない(大きさの予算はスカラーの複製の前に数えている)。

#### 2.3 cli の `run_pipeline`(`crates/cli/src/pipeline.rs:41-139`、99 行)

まとまり:

| 行 | 役目 |
|----|------|
| 42-52 | 入口: `enter_flow`(`dry_run.rs:35`。`--dry-run` ならここで計画を出して終わる)と `ctx.prepare_session(check_pipeline)`(`ctx.rs:134`、`182`)。どちらも `Err(code)` で即 `return` |
| 53-58 | `definition`・`path`・`run_id` を借り、`current: Option<PipelineState>` を `session.checked.state.clone()` で作る |
| 60-61 | 記述順のループと `decide_from_state` |
| 62-68 | `Reject`: `Rejected` を表示して 66 |
| 69-84 | `Skip`: `record_skip`(`Err` なら return)、`JobSkipped` を表示、`current = Some(recorded)`、完了なら `finish(.., JobNotStarted)` |
| 85-107 | `Run`: `run_step(.., current.take(), .., RunMode::Pipeline)`(`Err` なら return)、分解、エラーか分類なしなら `outcome_exit_code` |
| 108-110 | 完了なら `finish(.., after)` |
| 112-127 | ジョブのあいだの中断: `signal_number()` があれば `resume_point_on_interrupt` → `apply_interrupt` → `ctx.write(Durable, JobNotStarted)`(失敗は return)→ `Interrupted` を表示 → `signal_exit_code` |
| 128 | `current = Some(recorded)` |
| 133-138 | ループの後(起こらない想定): `CompletionUndetermined` を表示して 65 |

値と受け渡し:

- 可変の状態は `current` だけ。`Run` では `take()` で `run_step` に移し、結果の `recorded` を戻す(128)。`Skip` では `as_ref()` で貸し、結果で置き換える(80)。中断と完了とエラーでは戻さずに返る。
- `?` は無い。誤りはすべて `Result<_, i32>` を `match` で受けて `return code`(早い `return` は 9 か所: 44、51、67、73、82、95、106、109、123、126。数え方は `return` の文 10 個)。
- `ctx: &mut Ctx` と `session` の借り(`definition` などは `session` から借りる)。

呼ぶ側と呼ばれる側:

- 呼ぶ側: `lib.rs:179`(`CommandKind::Pipeline => pipeline::run_pipeline(&mut ctx, &cmd)`)だけ。
- 呼ばれる側: `enter_flow`、`Ctx::prepare_session`・`check_pipeline`・`show`・`write`、core の `decide_from_state`・`resume_point_on_interrupt`・`apply_interrupt`、`step` の `record_skip`・`run_step`、`finish`(143-148)→ `remove_if_requested`、`exit` の `outcome_exit_code`・`signal_exit_code`、`StateLocation::of`。

覆うテスト:

- `crates/cli/tests/flow_pipeline.rs`(41 テスト): 記述順と完了(24、56、161)、削除の組み合わせ(66-110、270-308)、完了のステートの書き込みの失敗(130)、警告の遷移とスキップ(144、234)、エラーで停止(171)と再開(190、211)、スキップで完了(220、290、308)、書き込みの失敗(244、259)、ジョブのあいだの合図(329、360)、実行中の合図(376)、起動前の中断の書き込みの失敗(390)、起動の前の合図(404)、名前の不一致 64(417)、起動できない(430)、完了を判定できない 65(440)、ステートの誤り 65(480)、引数なし 68(488)、シグナルの準備(495)、ログ(507-589)、試行の時刻(602、622)、古い形のステート(632)。
- `crates/cli/tests/flow_retry.rs` の `pipeline_*`(284-345、404)、`flow_dry_run.rs`(`--dry-run` の入口)、`signals_order.rs`、実バイナリの `binary_*.rs`・デモ。

分け目の候補:

- (a) 入口(42-52)→ `fn open_pipeline(ctx, cmd) -> Result<Session, i32>`。
- (b) `Skip` の腕(69-84)→ `fn skip_job(...) -> Result<Flow, i32>`。
- (c) `Run` の腕(85-128)→ `fn run_job_step(...) -> Result<Flow, i32>`。
- (d) ジョブのあいだの中断(113-127)→ `fn stop_between_jobs(ctx, session, &recorded, number) -> i32`。
- (e) ループの後(133-138)→ `fn completion_undetermined(ctx, path, run_id) -> i32`。
- 腕の結果は「続ける(次の `current`)/ 終える(終了コード)」の 2 つなので、`std::ops::ControlFlow<i32, PipelineState>` か小さな enum で返す形にできる。

分けると変わりうること:

- 判定の順: `Run` の後は「エラーか分類なし → 停止」(104)→「完了 → `finish`」(108)→「合図 → 中断」(113)の順。中断より完了が先(最後のジョブの実行中の合図で完了したときは 0)。順を入れ替えると `flow_pipeline.rs:329`・`376` などの終了コードが変わる。
- 表示と書き込みの順: `Skip` は書き込み(`record_skip` の中)→ `JobSkipped` → 完了なら削除(`flow_pipeline.rs:308` の「表示のあとで消し」)。中断は書き込み → `Interrupted` の表示 → 終了コード。
- ステートの書き込みの回数: 中断の `Durable` は 1 回(`run_step` の `Durable` の後にもう 1 回)。`Skip` は変わったときだけ書く(`record_skip`)。`current` の `take()` を `clone()` にしても動きは同じだが、写しが増える。
- 削除の文脈: `finish` に渡す `StateContext` は、`Skip` では `JobNotStarted`、`Run` では `run_step` の `after`(起動したか)。
- `run.rs` の `run_individual`(36-96、61 行)は同じ形の小さな版で、今回の対象ではない。

### 3. 版を 0.10.6 にする場所

前の版のコミット `f773a91`(「版を 0.10.5 にする」)は 22 ファイル、37 行を変えた。今の `0.10.5` の行は `git grep -F 0.10.5`(`aidlc/`・`.claude/` を除く)で 43 行あり、うち版の記述は次の 38 行(22 ファイル)。残りの 5 行は「v0.10.5 の BR…」という履歴の注記で、変えない(`crates/cli/src/tests/docs.rs:540`、`crates/cli/tests/spec_numbers.rs:16`・`446`・`592`、`crates/runtime/tests/runner_log.rs:79`。`crates/runtime/src/bin/conductor-test-helper.rs:22` の「v0.10.5 の BR1.1〜BR1.3」も同じく注記)。

| ファイル | 行 |
|----------|----|
| `Cargo.lock` | 40、53、63、72(4 クレートの `version`) |
| `crates/cli/Cargo.toml`、`crates/core/Cargo.toml`、`crates/runtime/Cargo.toml`、`crates/converter/Cargo.toml` | 各 3 |
| `crates/cli/tests/binary_basic.rs` | 267(`conductor 0.10.5\n`) |
| `docs/spec/language-agnostic/00-README.md` | 3、10 |
| `docs/spec/language-agnostic/01-overview.md`、`02-architecture.md`、`05-execution-flow.md`、`06-state-file.md`、`07-process-and-signals.md`、`12-rebuild-guide.md` | 各 3 |
| `docs/spec/language-agnostic/04-cli.md` | 306、310 |
| `docs/spec/language-agnostic/08-output-and-i18n.md` | 111 |
| `docs/spec/language-agnostic/11-quality-and-build.md` | 3、781(AC-345) |
| `docs/spec/rust/00-README.md` | 3、10 |
| `docs/spec/rust/03-definition-format.md`、`09-converter.md` | 各 1 |
| `docs/spec/rust/04-cli.md` | 1、268、274 |
| `docs/spec/rust/11-quality-and-build.md` | 23-26、28、562 |
| `docs/spec/rust/12-rebuild-guide.md` | 13、362 |

`f773a91` の差分の hunk と一致する(`04-cli.md` の 306/268 の hunk は `--version` の例の文脈の行)。`README.md` に版は無い。

## Handoff Summary

- **Intent-relevant finding**: `binary_log.rs` の 9 テストのうち、2 秒の `DRAIN_LIMIT`(`crates/runtime/src/runner.rs:48`、`228`)に頼るのは `fr5_2`(69-97)、`fr5_3`(114-137)、`fr5_5`(167-184)、`nfr1_3`(186-206)、`nfr1_9`(208-225)の 5 つで、どれも cli の補助 `conductor-cli-test-helper` の `say` か `flood` を使う。runtime の補助の `--await-log`(`crates/runtime/src/bin/conductor-test-helper.rs:58-75`、`207-212`)は、cli のテストからパス(`CARGO_BIN_EXE_*` は同じパッケージだけ)もモード(`say`・`flood` が無い)も使えず、完全なファイルのパスしか受けない。cli のログの名前は `conductor` が取る時刻(`step.rs:225`)を含み、テストからは決まらない。cli の補助に、`log_dir` の中の「stem と試行の番号で選んだ 1 つのファイル」を待つ口を足す必要がある(試行の番号は `CONDUCTOR_ATTEMPT` から取れる。前の試行・前のジョブのファイルが同じ大きさで並ぶため、ディレクトリの中のどれかでは足りない)。3 つの関数は、`run_job_with_retry`(`step.rs:189-302`)、`Walker::deliver`(`resolve.rs:315-423`)、`run_pipeline`(`pipeline.rs:41-139`)で、どれも呼ぶ側は 1 か所。
- **Risks / follow-up**:
  - 本番のコードと `DRAIN_LIMIT` は変えない(`project.md` の NEVER)。待ちの口はテスト専用の補助バイナリにだけ足す。
  - `fr5_5` は 2 つの Project で `jobs` を共有している。待つのは `log_dir` のある側だけにし、定義を作り分ける(なしの側で待つと 10 秒後に 98)。
  - 待ちを足しても、子の終了の後に写すスレッドが EOF を読んで終わるまでの時間は残る(v0.10.5 の runtime と同じ、小さな残りの危険)。
  - 分けるときに守る順: `run_job_with_retry` の `now()` の回数と順、`Fast` の書き込みの時と回数、警告 → リトライの知らせの順。`deliver` の `record`/`error_at` を `phase` の書き換えの前に呼ぶ順。`run_pipeline` の「エラー → 完了 → 中断」の判定の順。
  - 仕様書 `docs/spec/rust/11-quality-and-build.md` の補助の表(319-350)は、runtime の `--await-log` を欠く。cli の補助に口を足すなら、ここと `binary_log.rs` の説明(277)を合わせる。
  - 同じ 2 秒の前提は `windows_demo.rs` の場面 15 と `signals_real.rs:64` にもある(依頼の外)。
  - 版は `f773a91` と同じ 22 ファイル・38 行を 0.10.6 にする。履歴の注記の「v0.10.5」は変えない。
