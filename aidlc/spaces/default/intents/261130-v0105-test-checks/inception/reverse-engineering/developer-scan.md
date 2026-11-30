# 開発者のコードの走査(v0105-test-checks)

- 走査の日: 2026-12-01
- 対象: リポジトリ `rust-job-conductor`(`./`)、コミット `946c009a726e61b673cd2de7436e3369195d7d37`
- 広さと深さ: Full rescan(リポジトリ全体)、深さ Minimal。テスト・ビルド・プログラムは走らせていない(数は `find`・`grep`・`wc`・`git` の読むだけのコマンドで数えた)。

## Developer Code Scan Results

### Scan Coverage
- **Analyzed deeply**:
  - `./`(リポジトリ全体。下のうち、この intent に関わる部分を行の単位で読んだ)
  - `crates/runtime/src/runner.rs`(全行)、`crates/runtime/src/bin/conductor-test-helper.rs`(全行)、`crates/runtime/tests/runner_log.rs`(全行)、`crates/runtime/tests/common/mod.rs`(`run_with_limit`・`LIMIT`)
  - `crates/runtime/src/error.rs`(`mod reason` を含む全行)
  - `crates/cli/tests/spec_numbers.rs`(全行)、`crates/cli/tests/nfr_source.rs`、`crates/runtime/tests/nfr_source.rs`
  - `crates/cli/src/tests/`(12 ファイルの `use` と `//!`)、`crates/converter/src/tests/`(4 ファイルの `use` と `//!`)、`crates/cli/src/tests/docs.rs`(補助と `USAGE` の検査)
  - `crates/cli/src/report/messages.rs`(`USAGE`)、`crates/cli/src/report/render.rs`(`help`)、`crates/cli/src/lib.rs`
  - 数の取り出し口の列挙: `crates/cli/src/types.rs`(`CommandKind`、`UsageErrorKind`)、`crates/runtime/src/error.rs`(`StateErrorKind`、`CommandErrorKind`)、`crates/converter/src/error.rs`(`ConversionErrorKind`)、`crates/runtime/src/file_create.rs`(`CreateError`)、`crates/core/src/consistency.rs`(`MismatchKind`)
  - 仕様書 `docs/spec/rust/`・`docs/spec/language-agnostic/` の 04・06・08・09・10・12 章の該当の行(数の語、表、`--help` の全文)
  - `#[allow`・`#![allow` の全箇所、`mod tests` の全 40 か所、`.github/workflows/ci.yml`
  - v0.10.4 の分割(`9376cb7..946c009`)で変わった `crates/cli/src/args/`、`crates/cli/src/report/`、`crates/core/src/definition/walk/` の構成(宣言と関数の一覧)
- **Skimmed only**:
  - `crates/core/src/`、`crates/runtime/src/`、`crates/cli/src/`、`crates/converter/src/` の上記以外(前回の知識ベースと突き合わせ、`git diff 9376cb7..946c009` で変わっていないことを確かめた)
  - `docs/spec/csharp/`、`docs/spec/go/`、`docs/spec/powershell/`、`docs/spec/python/`、`docs/spec/typescript/`(ファイルの数だけ)
  - `crates/*/tests/` の上記以外(ファイルの一覧と `#[test]` の数)、`crates/*/tests/fixtures/`、`demo/`(構成だけ)
  - `README.md`(`## 使い方` の節と、`docs.rs` が見る見出し)
- **Left out**:
  - `target/`(ビルド出力。`.gitignore` が無視)
  - `local-docs/`(`.gitignore` が無視)
  - `.claude/`、`aidlc/`(AI-DLC の導入物と作業場所。前回の知識ベース、前回の引き渡し、この intent の record だけを読んだ)
  - `.idea/`(IDE の設定)

### Packages Found
- `conductor-core` — library — Rust — 定義の読み込みと検証、純粋な判断・記録・時刻・図・計画
- `conductor-runtime` — library(+ テスト専用の補助バイナリ `conductor-test-helper`)— Rust — 起動と待ち、出力の写し、ステート、`.env`、時計
- `conductor-converter` — library — Rust — YAML と TOML の変換
- `conductor-cli` — binary `conductor`(+ テスト専用の補助バイナリ `conductor-cli-test-helper`)— Rust — 引数、流れ、表示、終了コード

### Build System
- **Type**: Cargo ワークスペース(`resolver = "3"`、edition 2024、`rust-version = "1.100"`)
- **Config Files**: `Cargo.toml`、`Cargo.lock`(追跡)、`crates/*/Cargo.toml`(4 つとも版 0.10.4)
- **Build Dependencies**: cli → {core, runtime, converter}、runtime → core。core と converter は内部の依存なし

### APIs Discovered
- コマンドライン — `crates/cli/src/args/`、`crates/cli/src/types.rs` — 8 コマンド(`CommandKind::ALL`)、13 オプション
- ライブラリの公開の口 — 4 クレートの `lib.rs` — core・runtime・converter の関数と型、cli の `run_cli`・`run_cli_with` と差し替え口
- ネットワークの API — なし

### Frameworks & Libraries
- `toml` — 1.2.1 — 定義・ステートの読み書き
- `thiserror` — 2.0.21 — エラー型
- `lexopt` — 0.3.2 — 引数の字句
- `saphyr-parser` — 0.3.4 — YAML の読み取り
- `signal-hook` — 0.4.6(UNIX)— シグナルの監視
- `ctrlc` — 3.5.2(Windows)— Ctrl+C の監視
- `libc` — 0.2.191(UNIX)— `kill` 1 か所
- `tempfile` — 3.27.0(開発時)— テストの一時ディレクトリ

`Cargo.lock` は前回(`9376cb7`)から 4 クレートの版の差だけ(パッケージの増減なし)。

### Test Coverage
- **Test Directories**: `crates/core/tests/`(36)、`crates/runtime/tests/`(16)、`crates/cli/tests/`(27)、`crates/converter/tests/`(2)、`crates/cli/src/tests/`(12)、`crates/converter/src/tests/`(4)、各モジュールの `mod tests`(40 か所。うち 2 か所は `src/tests/` を読む宣言)
- **Test Frameworks**: Rust 標準の `#[test]` だけ(テスト名は日本語)
- **Coverage Config**: CI の `coverage` ジョブ(`cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only`)

### Code Quality Indicators
- **Linting**: `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`(CI の `lint`)。設定ファイルなし
- **CI/CD**: `.github/workflows/ci.yml`(lint、build-check、test 3 OS、msrv-test、coverage、docs-check、startup-bench)、`release.yml`、`audit.yml`
- **Documentation**: `README.md`(955 行)、`demo/README.md`(69 行)、`docs/spec/`(7 版 × 13 文書。rust は 7,380 行、language-agnostic は 8,467 行。どちらも v0.10.4 を名乗る)。各モジュールの `//!` は日本語で規則の番号を持つ

### Technical Debt Signals
- `crates/runtime/tests/runner_log.rs:73` の `br4_1` ほか、ログつきの `run_job` の統合テストが、子の終了の後の読み取りの待ち `DRAIN_LIMIT`(2 秒、`runner.rs:48`)に、負荷のもとで間に合うことを前提にしている(この intent の A-1。下の 1)
- `aidlc/spaces/default/memory/team.md:60` の「lint の抑止(`#[allow]`)は `platform/unix.rs` の `unsafe_code` の 1 つだけ」は、テストの補助の `#![allow(dead_code)]` 6 つと合わない(A-3。下の 3)
- `crates/cli/tests/spec_numbers.rs:445` の `attempt_reasons` は、`///` の行に「試行」を含むかで理由を選ぶ(A-4。下の 4)
- `spec_numbers.rs` の全体の探しは、版の注記のある行を行ごと除くため、今の数と古い数が同じ行にある箇所(`R04:10`・`R04:107`・`L04:8`・`L04:125`・`R02:157`)の今の数を全体の探しでは見られない(B-1。下の 5)
- `TODO`/`FIXME`/`HACK` は 0。500 行を超える本体のファイルは `messages.rs`(780)、`runner.rs`(709)、`state/reader.rs`(637)、core の `types.rs`(630)、`resolve.rs`(630)、`flow/record.rs`(590)。v0.10.4 で `report/mod.rs`(195)、`walk/mod.rs`(411)、`args/mod.rs`(341)に分けた

以下は、この intent のための詳細。行は `946c009` のもの。`R` = `docs/spec/rust/`、`L` = `docs/spec/language-agnostic/`。

## 1. A-1: `runner_log` の `br4_1` と、出力の写しの仕組み

### 1.1 テストの形(`crates/runtime/tests/runner_log.rs`、243 行)

| テスト | 行 | 起動するもの | 時間に頼るところ |
|--------|----|--------------|------------------|
| `br4_1_標準出力と標準エラーの両方がファイルに残り_各流れの中の順を保つ` | 72-95 | 補助 `streams 20`、ログあり | `assert_eq!(log, LogOutcome::default())`(77)。待ち切れれば `output_cut_short` が付いて落ち、ファイルの行も 40 に満たない(80) |
| `br4_2_ファイルにはジョブの出力だけを書く` | 97-104 | `echo 'a b' c`、ログあり | `LogOutcome` は見ない。待ち切れればファイルの中身が欠けて落ちうる |
| `br4_4_終了コードはログの有無で変わらない` | 106-118 | `exit 7`、ログあり・なし | `log == default`(113)。出力が無いので待ちは短い |
| `br1_2_…ファイルを作らない` | 120-129 | `run plain 0`、ログなし | なし |
| `br5_1_ログを作れなければ起動せず…` | 131-150 | 起動しない | なし |
| `br3_1_ディレクトリが無ければ作ってから起動する` | 152-164 | `streams 1`、ログあり | `log == default`(158)。`br4_1` と同じ形の危うさ(出力は 2 行) |
| `br4_5_孫が出力を持ち続けても_10_秒以内に戻り_待ち切れを返す`(`cfg(unix)`) | 166-194 | `orphan 30`、ログあり | 経過が 2 秒以上(185。上限を待つことの確かめ)、10 秒未満(184)。`output_cut_short` が付くこと(186-192)。待ち切れることが期待なので、負荷で遅くなっても上限 10 秒までは通る |
| `br4_4_ログありでもシグナルは今と同じく転送され_出力を待って戻る`(`cfg(unix)`) | 196-243 | `sleep 25`、ログあり、合図 15 | `ready` を 20 秒待つ(220)。合図から戻るまで 10 秒未満(241)。`log == default`(240) |

- `run_logged`(44-57)は `run_with_limit`(`tests/common/mod.rs:189`。別のスレッドで動かし 30 秒の `LIMIT` を超えたら失敗)で `run_job` を呼ぶ。テストのスレッドは結果を待つだけで、途中を見られない。
- `TIME`(33)は `STARTED`(32)を詰めた形。ログのファイル名は `<id>.<TIME>.1.log`。

### 1.2 本番の仕組み(`crates/runtime/src/runner.rs`、709 行)

- 定数: `FIRST_INTERVAL_MS = 1`・`MAX_INTERVAL_MS = 10`(41-42)、`COPY_CHUNK_BYTES = 8 KiB`(45)、`DRAIN_LIMIT = 2 秒`(48。private の `const`)。
- `run_job`(130-170): 空の program → `StartFailed`、起動前の合図 → `NotStarted`、`unset` を除き `env` を足す、ログの指定が無ければ `spawn_and_wait`。あれば `open_log_file`(作れなければ `StartFailed` と `log_not_created`)→ `run_with_log`。
- `run_with_log`(200-241):
  1. 標準出力と標準エラーをパイプにして起動(206-210)。
  2. `Shared { stop, file_failed, file: Mutex<Option<File>> }` を作り、終わりの合図の `mpsc::channel::<()>()` を作る(211-212)。
  3. 流れごとに `start_copier`(214-219)。送り手 `done_tx` の写しを各スレッドに渡し、自分の送り手は `drop`(221)。スレッドを作れなければ `mark_file_failed`(222-225)。
  4. `wait_child`(227。`wait_loop` で 1〜10ms の `try_wait`。合図があれば 1 回だけ転送)。
  5. **子の終了を観測した後で** `wait_copiers(&done_rx, DRAIN_LIMIT)`(228)。待ち切れたら `stop` を立てる(229-231)。
  6. `LogOutcome { log_not_created: None, write_failed, output_cut_short: cut_short.then_some(path) }`(232-239)。
- 写すスレッド(`start_copier` 287-303、名前 `conductor-log-copier`): `copy_stream` を終えたら送り手を `drop` する(300)。`copy_stream`(311-336)は 8 KiB ずつ読み、読む前と読んだ後に `stop` を見て、端末(`io::stdout()`/`io::stderr()`。書くたびに flush)とファイル(`Mutex` の中。失敗したら以後書かない)へ同じバイト列を書く。`read` が 0 を返す(全員がパイプの書き手を閉じた)か、割り込み以外の誤りで終わる。
- 終わりの合図(`wait_copiers` 339-349): 締め切り = 今 + `limit`。`recv_timeout` が `Disconnected`(全部の送り手が `drop` された = 全部の写すスレッドが終わった)なら `true`、締め切りで `Timeout` なら `false`。チャネルに値は送らない(`Ok(())` は来ない前提で `continue`)。
- **`cut_short` が付く条件**: 子の終了を観測してから 2 秒のうちに、写すスレッドの全員が終わらないこと。原因は 2 つ: (a) 孫など、パイプの書き手を持つプロセスが残っていて EOF が来ない(`br4_5` が狙う正しい場合)、(b) EOF は来るが、写すスレッドが残りを読み、端末とファイルへ書き、終わるまでに 2 秒かかる(スレッドが割り当てられない、書き込みが遅い)。`br4_1` が落ちるのは (b)(推論。カバレッジの計測で、テストのバイナリと補助のバイナリの両方が計装され、CI の 2 コアの上で多くのテストが並んで動く)。
- 時計は `Instant::now()` を直接使う(340、342)。`DRAIN_LIMIT` も時計も、外から差し替える口は無い。

### 1.3 補助のバイナリの `streams`(`crates/runtime/src/bin/conductor-test-helper.rs:109-126`)

- `streams <n>`(既定 1): `out <i>\n` を標準出力へ、`err <i>\n` を標準エラーへ、交互に n 回、1 行を 1 回の `write_all` で書き、毎回 flush する(116-117 の注記: `writeln!` では Windows で行が混ざった)。その後、終了コード 0 で終わる(`main` の終わり)。
- 終わる前に、読み手が読み終えたかを待たない。書いた分はパイプのバッファに残ったまま終わりうる。
- ほかのモード: `echo`、`run`、`exit`、`env`、`cwd`、`pid`、`sleep [秒]`(`pid=` と `ready` を書いて眠る)、`orphan <秒>`(孫の `sleep` を残して `parent done` を書き、すぐ終わる)。不明なモードは 2。配布しない(`release.yml`)、カバレッジから除く(`--ignore-filename-regex`)。

### 1.4 上限を緩めずに負荷に強くする手がかり

- **差し替えられないもの**: `DRAIN_LIMIT` は private の `const`、時計は `Instant::now()`。統合テスト(`tests/`)は `cfg(test)` を付けずにライブラリをコンパイルするので、`#[cfg(test)]` の別の値も効かない。`run_with_log`・`wait_copiers` は private。上限を引数・環境変数・`cfg(coverage)` で変えられるようにするのは、`project.md` の NEVER「テストの都合で本番のコードを曲げない(テスト専用の引数・`pub`・関数を本番に残さない)」に当たる。
- **本番を曲げずに書ける形**(どれもテストの側か、テスト専用の補助のバイナリの側だけの変更):
  1. **子の終了を、写し終えた後にする**: 補助のバイナリに、書いた後で終わりを待つモードを足す(例: ログのファイルのパスを渡し、そのファイルに全部の行が入るまで、短い間隔で読み直してから終わる。またはテストが置く印のファイルを待つ)。こうすると、`DRAIN_LIMIT` の 2 秒の中で写すスレッドがすることは、EOF を読んで終わるだけになる。補助のバイナリはテスト専用(配布しない)なので、本番のコードではない。残る時間の前提は「EOF の後、2 秒のうちにスレッドが 1 回動く」だけ。
  2. **待ち切れを「この回は判定できない」として、やり直す**: `output_cut_short` が付いた回は、負荷による待ち切れとみなして、同じテストを決めた回数まで繰り返し、付かなかった回の中身(40 行、流れごとの順)を厳しく確かめる。全部の回で付いたら落とす。上限は緩めず、確かめる性質(BR4.1)も弱めない。1 と組み合わせられる。
  3. **性質を分けて確かめる**: 流れの中の順と、端末とファイルへ同じバイト列を書くことは、`runner.rs` の `mod tests` の `copy_stream` のテスト(581-684。偽の読み手と書き手)が時間に頼らずに確かめている。統合テストは「実際の子の出力がファイルに残る」ことに絞れる。
- **同じ形の危うさがあるテスト**: `runner_log.rs` の `br3_1`(`streams 1`)、`br4_2`、`br4_4`(2 つ)と、cli の `crates/cli/tests/binary_log.rs`(実バイナリ。ログありで標準エラーの全文を比べるテスト `fr5_5`・`nfr1_9` など。待ち切れれば警告の 1 行が足される)。`nfr1_3`(16 MiB の `flood`)は、子の終了の時点で残るのがパイプのバッファの分だけなので、残りは小さい。
- 時間の下限を確かめるテスト(`br4_5` の 2 秒以上、`runner.rs` の `スレッドの終わりを待ち_待ち切れなければ_false` の 50ms 以上、`wait_interruptible.rs:28` の 1 秒以上)は、負荷で遅くなる向きには落ちない。上限の側(`br4_5` の 10 秒、`wait_interruptible.rs:36`・`45` の 500ms、`:68` の 1200ms)は、負荷で落ちうる。

## 2. A-2: 単体テストの置き場所

### 2.1 `mod tests` を持つファイル(40 か所)

`grep -rnE '^\s*(pub(\(crate\))? )?mod tests\b' crates --include='*.rs'` の 40 行。38 か所はファイルの中の `#[cfg(test)] mod tests { … }` で、すべてファイルの最後の項目(後ろに本番のコードは無い)。2 か所は別のファイルを読む宣言。

| クレート | ファイル(`mod tests` の行、`#[test]` の数) |
|----------|---------------------------------------------|
| core(17) | `consistency.rs`(67、4)、`definition/depth.rs`(84、3)、`definition/duration.rs`(44、4)、`definition/intake.rs`(159、13)、`definition/parse.rs`(45、4)、`definition/version.rs`(66、5)、`error.rs`(259、9)、`flow/classify.rs`(103、10)、`flow/decide.rs`(170、5)、`flow/mod.rs`(207、5)、`flow/next_step.rs`(211、13)、`flow/record.rs`(243、17)、`flow/resume.rs`(54、6)、`run_id.rs`(95、8)、`time.rs`(263、3)、`types.rs`(514、11)。ほかに `lib.rs:97` の `#[cfg(test)] mod test_support;`(補助。`mod tests` ではない)。数は 16 ファイル(下の注) |
| runtime(13) | `bounded_read.rs`(90、2)、`clock.rs`(39、4)、`error.rs`(136、4)、`log.rs`(156、3)、`platform/unix.rs`(79、6)、`runner.rs`(352、17)、`split.rs`(163、17)、`state/reader.rs`(394、14)、`state/reset_all.rs`(117、2)、`state/writer.rs`(253、7)、`temp_file.rs`(119、5)、`types.rs`(135、7) |
| converter(10) | `error.rs`(234、4)、`intake.rs`(123、9)、`lib.rs`(161、`mod tests;` → `src/tests/`)、`resolve.rs`(577、4)、`scalar.rs`(204、6)、`toml_read.rs`(142、7)、`toml_write.rs`(60、5)、`types.rs`(89、3)、`yaml_read.rs`(286、8)、`yaml_write.rs`(198、5) |
| cli(2) | `lib.rs`(191、`mod tests;` → `src/tests/`)、`panic_hook.rs`(50、2) |

注: core は 16、runtime は 12、converter は 10、cli は 2 で、合計 40(上の表の括弧の数は大まかな見出しで、ファイルの数はこの注が正)。cli の本体のモジュール(`args/`、`report/`、`ctx.rs`、`step.rs` など)は、`panic_hook.rs` を除いて `mod tests` を持たず、単体テストを `src/tests/` に置く。

中の `mod tests` がほかのモジュールを使うもの: core の `consistency`・`flow/*`・`types` は `crate::test_support`(定義とジョブの組み立て)、`runner.rs` は `crate::split::check_command`、converter の `resolve.rs` は `crate::yaml_read::read`、`scalar.rs` は `crate::types`。

### 2.2 `src/tests/` の各ファイルが使うモジュール

| ファイル | `#[test]` | 使う crate の中のモジュール | またぐか |
|----------|-----------|------------------------------|----------|
| `crates/cli/src/tests/mod.rs` | 0 | (下位の宣言) | — |
| `cli/src/tests/common/mod.rs`・`common/kinds.rs` | 0 | `deps`(`Env`・`Sink`)、`types`。`#[path = "../../../tests/common/fakes.rs"] mod fakes;` で統合テストの偽の実装を共有 | またぐ(補助) |
| `args_grammar.rs` | 69 | `args::parse_args`、`run_id::resolve_run_id`、`types` | またぐ |
| `docs.rs` | 22 | `report::{init_template, messages, graph_text, plan_text}`、`types`。README を読む | またぐ |
| `escape_table.rs` | 3 | `report::{escape_name, escape_full}`(と core の `escape_display`) | `report` だけ(他クレートと比べる) |
| `exit_codes.rs` | 7 | `exit::*` | またがない(`exit` だけ) |
| `graph_dot.rs` | 9 | `report::graph_dot`、`report::graph_mermaid`、`types` | `report` の子 2 つ |
| `graph_report.rs` | 31 | `report::graph_mermaid`、`report::graph_text`、`types` | `report` の子 2 つ |
| `init_template.rs` | 7 | `report::init_template`、`types`(と core・runtime の公開の口) | ほぼ `report::init_template` だけ |
| `plan_report.rs` | 10 | `report::plan_text`、`types` | ほぼ `report::plan_text` だけ |
| `report_messages.rs` | 45 | `report`、`types`、`common` | またぐ |
| `crates/converter/src/tests/mod.rs` | 0 | `types::Value`、crate の根の `read_value`・`convert_text` など | 補助 |
| `converter/src/tests/convert_roundtrip.rs` | 15 | crate の根(`convert`、`convert_text`)、`types` | またぐ |
| `converter/src/tests/nfr_security.rs` | 2 | crate の根(`convert_text`) | 根だけ |
| `converter/src/tests/read_resolve.rs` | 28 | crate の根(`ConversionErrorKind`)、`types` | またぐ |

- `crates/cli/src/tests/mod.rs` の `//!`(15-18): 「クレートの内部(引数の解析、表示、run ID、終了コード)と README を直接確かめる単体テスト。`lib.rs` の最後の宣言から読む」。converter の `src/tests/mod.rs` の `//!`(15-20): 「途中の表現(`Value` の木)を比べる単体テスト。非公開の `read_value` と `crate::types::Value` を直接使う」。
- 今の実態は「cli と converter は `src/tests/` にまとめ、core と runtime はファイルの末尾の `mod tests`」。またがないもの(`exit_codes.rs`)も `src/tests/` にあり、「またぐものだけを `src/tests/` に」という決まりとは合わない。

### 2.3 `nfr_source.rs` の `src/tests/` の扱い

- cli(`crates/cli/tests/nfr_source.rs`): `is_unit_test(path)` = `src/tests/` の下か(30-34)。OS の分岐の検査(127-143)と `panic!(` の検査(145-177)から除く。`lib.rs` の最後が `#[cfg(test)]\nmod tests;` であることを確かめる(155-160)。`#[path`・`include!`・`include_str!`・`include_bytes!` は `src/tests/` の外で禁止(161-177)。`unsafe`・ネットワークの検査は `src/tests/` も対象。ファイルの中の `mod tests`(`panic_hook.rs`)は除かれず、全部の検査の対象。
- runtime(`crates/runtime/tests/nfr_source.rs`): `src/bin/` を除く。`production_part`(58-63)はファイルの最初の `#[cfg(test)]` より前だけを「製品のコード」として `.unwrap()`・`panic!(` などを検査する(164-180)。ファイルの中の `mod tests` がファイルの最後にあることを前提にした形(途中に置くと、その後ろの本番のコードが検査から外れる)。
- core と converter に `nfr_source.rs` は無い(converter は `tests/nfr_security.rs`)。

### 2.4 team.md の今の記述

- `aidlc/spaces/default/memory/team.md:32`(Testing Posture): 「単体テストは各モジュールの `mod tests` と、`crates/cli/src/tests/`(12 ファイル)、`crates/converter/src/tests/`(4 ファイル)(どちらも `mod.rs` と補助を含むすべての `.rs` の数)」。置き場所の決まり(どちらに置くか)は書いていない。
- `:33`: 「文書との一致(`src/tests/docs.rs`、`msrv_consistency.rs`)」。

## 3. A-3: `#[allow` と `#![allow`

`grep -rnE '#!?\[(allow|expect)\(' crates --include='*.rs'` の全 7 か所(`#[expect`、`cfg_attr` の中の `allow`、`Cargo.toml` の `[lints]` は無い)。

| 場所 | 属性 | 本番・テスト |
|------|------|--------------|
| `crates/runtime/src/platform/unix.rs:20` | `#![allow(unsafe_code)]` | 本番(1 つ。`runtime/tests/nfr_source.rs:101-109` が、`allow(unsafe_code)` はこのファイルだけと検査) |
| `crates/core/tests/common/mod.rs:17` | `#![allow(dead_code)]` | テストの補助(統合テストの共通) |
| `crates/core/tests/graph_common/mod.rs:18` | `#![allow(dead_code)]` | テストの補助(図のテストの共通) |
| `crates/runtime/tests/common/mod.rs:16` | `#![allow(dead_code)]` | テストの補助 |
| `crates/cli/tests/common/mod.rs:16` | `#![allow(dead_code)]` | テストの補助(流れのテストの偽の実装) |
| `crates/cli/tests/bin_support/mod.rs:16` | `#![allow(dead_code)]` | テストの補助(実バイナリのテスト) |
| `crates/cli/tests/signal_support/mod.rs:17` | `#![allow(dead_code)]` | テストの補助(実シグナルのテスト) |

- 理由: 統合テストは `tests/*.rs` の 1 ファイルが 1 つのクレートで、各ファイルが `mod common;` などで補助を取り込む(`mod common;` 44 ファイル、`mod bin_support;` 12、`mod graph_common;` 9、`mod signal_support;` 3)。使わない関数が出るファイルがあるので、補助の側で `dead_code` を抑える。
- `src/tests/` と、ファイルの中の `mod tests` には `allow` が無い。
- team.md の今の文(`aidlc/spaces/default/memory/team.md:60`、Code Style): 「設定ファイル(`rustfmt.toml`、`clippy.toml`)は無く、既定を使う。lint の抑止(`#[allow]`)は `platform/unix.rs` の `unsafe_code` の 1 つだけ。必要になったら設定をリポジトリのルートに置く。」本番については正しく、テストの補助の 6 つが抜けている。

## 4. A-4: 試行の理由の数え方

- `crates/cli/tests/spec_numbers.rs:443-474` の `attempt_reasons`: `crates/runtime/src/error.rs` を読み、`mod reason {` の行(`error.rs:98`)から `}` だけの行までで、`pub const ` で始まる行のうち、**直前の行が `///` で始まり「試行」を含むもの**の名前を集める。0 個なら落ちる。今は `NO_ATTEMPT`(`error.rs:124`。直前 123 の `///` に「試行が無い」)、`BAD_TIME`(126。125 に「試行の時刻が」)、`UNFINISHED_ATTEMPT`(128。127 に「最後でない試行に」)の 3 つ。
- 使う側 `試行の誤りの理由の数と名前は_仕様書と実装で一致する`(741-776): (1) R10 の `|` で始まり、名前を `` `…` `` で含む行の数が 3、(2) R10 と R12 に各名前がある、(3) L12 の「試行の N つの理由」の N が 3。
- `crates/runtime/src/error.rs` の `mod reason`(97-133、`pub(crate)`): `pub const` が 27(`UNCLOSED_QUOTE`、`EMPTY_COMMAND` の command の 2 つと、ステートの 25)。`///` を持つのは試行の 3 つだけ。104-105 は `//` の注記とコンパイル時の `const _`(文の「1 MiB」と上限の一致)。試行の 3 つの値: `NO_ATTEMPT` = 「動いたジョブに試行の記録がありません(古い形式の可能性があります)」、`BAD_TIME` = 「時刻の書式が誤っています」、`UNFINISHED_ATTEMPT` = 「終わりの時刻の無い試行が、最後の試行ではありません」。
- 今の弱さ: `///` の文の言い回しに依存する(文を「時刻の形が…」に直すと `BAD_TIME` が抜け、ほかの理由に「試行」を含む `///` を足すと増える)。名前で突き合わせる形にするなら、期待の名前の並び(`NO_ATTEMPT`・`BAD_TIME`・`UNFINISHED_ATTEMPT`)をテストに持ち、`mod reason` に各名前の `pub const` があることと、仕様書に各名前があることを確かめる形になる(この場合、実装から数を取るのでなく、テストの写しと実装の両方を確かめる)。
- 仕様書の行:
  - R10(`docs/spec/rust/10-errors-and-exit-codes.md`): 168 `NO_ATTEMPT`、169 `BAD_TIME`、170 `UNFINISHED_ATTEMPT`。どれも `| `<文>`(v0.10.0 以降。`<名前>`) | `Corrupt` | 読み込み(…) |` の形。この 3 行が表の中で名前を持つ唯一の行(ほかの理由の行は名前を書かない)。
  - R12(`docs/spec/rust/12-rebuild-guide.md`): 200「理由の文 `NO_ATTEMPT`・`BAD_TIME`・`UNFINISHED_ATTEMPT`」(段 16 の「作るもの(runtime)」の行)。
  - L12(`docs/spec/language-agnostic/12-rebuild-guide.md`): 224「試行の 3 つの理由(試行が無い、時刻の書式の誤り、最後でない試行に終わりが無い)」。名前は書かない(言語に依らない版)。
  - 参考: L10:183-185 は文だけで名前を持たない。R06:83-85・303、L06:86-88・396-398 にも文がある。

## 5. B-1: 数の検査を広げる対象

前回の引き渡し(`aidlc/spaces/default/intents/261127-v0103-spec-checks/inception/reverse-engineering/developer-scan.md` の 2 章、`8c5c21e`)を、今の行に直したもの。v0.10.4 で R・L の行は 1 か所も増減していない対象が多い(版の記述の差だけ)。

### 5.1 実装の場所と取り出し方

| 数 | 実装の場所 | 取り出し方(`spec_numbers.rs` の今の補助で) |
|----|------------|----------------------------------------------|
| 使い方の誤り 8 種 | `crates/cli/src/types.rs:267-276` の `UsageErrorKind`(変種 268-275。`///` なし) | `enum_variants("crates/cli/src/types.rs", "pub enum UsageErrorKind {")` |
| ステートの誤り 6 種 | `crates/runtime/src/error.rs:52-59` の `StateErrorKind` | `enum_variants(…, "pub enum StateErrorKind {")` |
| 変換の誤り 6 種 | `crates/converter/src/error.rs:41-48` の `ConversionErrorKind`(変種 42-47) | `enum_variants("crates/converter/src/error.rs", "pub enum ConversionErrorKind {")` |
| `command` の誤り 2 種 | `crates/runtime/src/error.rs:25-30` の `CommandErrorKind`(`///` が間にある。`enum_variants` は `//` の行を飛ばす) | `enum_variants(…, "pub enum CommandErrorKind {")` |
| ファイルの作成の誤り 5 種 | `crates/runtime/src/file_create.rs:39-50` の `CreateError`(変種 41・43・45・47・49。間に `///`) | `enum_variants(…, "pub enum CreateError {")` |
| 食い違い 3 種 | `crates/core/src/consistency.rs:21-28` の `MismatchKind`(変種 23・25・27) | `enum_variants(…, "pub enum MismatchKind {")` |
| コマンド 8 | `crates/cli/src/types.rs:53-64` の `CommandKind`(変種 8。間に `//`)と `:68` の `pub const ALL: [CommandKind; 8]` | 変種の数、または `ALL` の型の `; 8]` |

- テストの側の写し(単体テスト。統合テストの `spec_numbers.rs` からは使えない): `crates/cli/src/tests/common/kinds.rs` の `CONVERSION_ERROR_KINDS: [C; 6]`(166)、`CREATE_ERRORS: [R; 5]`(198)、`USAGE_ERROR_KINDS: [U; 8]`(228)。`StateErrorKind`・`CommandErrorKind`・`MismatchKind` の写しは無い。
- 列挙はどれも公開(`pub enum`)だが、`ALL` を持つのは `CommandKind` だけ。cli の統合テストは cli の crate の中の型(`UsageErrorKind` は `crate::types` で private のモジュール)を使えない。core・runtime・converter の列挙は公開の口から使えるが、変種の数を返す口は無い(数えるには `match` を書くか、ソースを読む)。

### 5.2 仕様書の中の現れ方

| 数 | rust(`R`) | language-agnostic(`L`) |
|----|-----------|-------------------------|
| 使い方の誤り 8 | R10:222 表の行「`UsageErrorKind`(8 種) \| 8 つの名前…」。R08:111 見出し「### 4.2 使い方の誤り(`usage_kind`)」の後の表 115-122(8 行) | L10:232「8 種: `UnknownCommand`, …」(7.4 の本文)。L08:113 見出し「### 4.2 使い方の誤り」の後の表 117-124(8 行)。L11:784(AC-348)「8 種類(…)」(単位が「種類」) |
| ステートの誤り 6 | R10:139「`StateErrorKind`(6 種)」。R08:187「### 4.5 ステートの誤り(`state_kind`)」の後の表 193-198(6 行)。R06:325-330 の表(6 行、識別子は小文字始まり) | L10:156「ステートの誤り(終了コード 65): 6 種。」。L08:193 見出しの後の表 199-204(6 行)。L06:418-423 の表(6 行) |
| 変換の誤り 6 | R10:181「`ConversionErrorKind`(6 種)」。R02:157「`ConversionErrorKind`(6 種)」(同じ行に「v0.9.7 までは `String`」)。R09:303「種類(6 種):」と表 307-312(6 行)。R08:250 見出しの後の表 256-261(6 行) | L10:194「6 種: `fileMissing`, …」。L09:400「種類(6 種):」と表 404-409(6 行)。L08:263 見出しの後の表 269-274(6 行) |
| `command` の誤り 2 | R10:137「`CommandErrorKind`(2 種)」。R08:178 見出しの後の表 184-185(2 行) | L10:154「`command` の誤り(終了コード 64): 2 種。」。L08:182 見出しの後の表 188-189(2 行) |
| ファイルの作成の誤り 5 | R10:142「`CreateError`(5 種。v0.9.0 以降)」。R08:364「### 4.13 `init` のメッセージ」の表 370-378 は 5 つの誤りに `Created`・`Replaced`・標準出力の失敗の行が混ざる(本体 9 行) | L10:150「ファイルの作成の誤り(v0.9.0 以降)**: 5 種。」。L06:616「(下の 5 種)」と表 620-624(5 行)。L08:382 の表は R08 と同じく混ざる |
| 食い違い 3 | R10:141「`MismatchKind`(3 種)」。R08:219「### 4.6 定義との食い違い」の表(`MISMATCH` の行 + 3 行) | L10:158「定義との食い違い(終了コード 65): 3 種。」。L08:229 の表(`MISMATCH` + 3 行、236-238) |
| コマンド 8 | R04:10「サブコマンドは 8 つだけ: …。v0.8.0 以前は 6 つ。」、R04:107「8 コマンド(v0.8.0 以前は 6 コマンド)」、R12:254「(v0.9.0 以降)サブコマンドは 8 つ。」、R02:184 は名前の列挙だけ(数の語なし) | L04:8「サブコマンドは 8 つだけ: …(…v0.8.0 以前は 6 つ)。」、L04:125「8 コマンド(v0.8.0 以前は 6 コマンド)」、L12:280「(v0.9.0 以降)サブコマンドは 8 つ。」、L11:767(AC-331)「4 コマンド」は `--run-id` の使えるコマンドの数(別の数) |

- 識別子の書き方: R は Rust の変種名(`UnknownCommand`)、変換の誤りは R・L とも小文字始まり(`fileMissing`)、ファイルの作成の誤りは R が `AlreadyExists`、L が `alreadyExists`、ステートは R08・L08 が `Unreadable`、R06・L06 が `unreadable`。
- 表の見出しの行の書き方が R と L で違う(R08 は「(`usage_kind`)」などの括弧を持ち、L08 は持たない)。

### 5.3 版の注記つきの履歴の数

| 数 | 履歴の数の箇所 | 今の `has_version_note` での扱い |
|----|----------------|----------------------------------|
| コマンド | R04:10「v0.8.0 以前は 6 つ」、R04:107「6 コマンド」、L04:8、L04:125 | 行に `v0.8.0 以前` があるので **行ごと** 全体の探しから除かれる。同じ行の今の数「8 つ」「8 コマンド」も見られない。決まった場所の検査で見る必要がある |
| 変換の誤り | なし(ただし R02:157 は今の数「6 種」と「v0.9.7 までは `String`」が同じ行) | R02:157 は行ごと除かれ、今の「6 種」を全体の探しでは見られない |
| 使い方・ステート・`command`・作成・食い違い | 版の注記つきの別の数は無い。R10:142・L10:150 の「v0.9.0 以降」は注記に入らない(`以降` は今の数の印) | 除かれない |
| 参考 | R12:60「理由文は日本語の固定文(22 種)」(段 5 の時点の数。行に版の注記が無い)、R12:105・L12:129 の「33 種」(定義の誤り。注記つき) | R12:60 は「理由文」の数で、今回の対象の手がかりの語(「使い方の誤り」など)を含まないので当たらない。手がかりに「種」だけの広い語を使うと当たる |

- 全体の探しの手がかりの語の候補と、誤って当たりうる行: 「`UsageErrorKind`」「使い方の誤り」(R08:111、L08:113 は見出しで数を持たない)、「`StateErrorKind`」「ステートの誤り」(L10:156)、「`ConversionErrorKind`」「変換の誤り」(R・L の 10 章 7.3 の見出し「### 7.3 変換の誤り(終了コード 67)」は「67」の後に「種」が無いので当たらない)、「`CreateError`」「ファイルの作成の誤り」、「`MismatchKind`」「食い違い」、「サブコマンド」「コマンド」(「8 コマンド」「4 コマンド」「6 コマンド」が混ざる。AC-331 の「4 コマンド」は別の数)。
- 「シグナル 4 種」(R01:82、L01:85、L02:16)、「`SignalError`(1 種)」(R10:224、L10:257)、「TOML の値の 7 種」(L03:23)、「日時 4 種」(L03:198)、「`retryNotTable` ほか 9 種」(L11:808)、「新しい 3 種」(R11:215)は別の数。「N 種」だけで探すと当たる。

## 6. B-2: `--help` の全文

### 6.1 仕様書の全文

| 文書 | 節 | 英語のコードブロック | 日本語のコードブロック |
|------|----|----------------------|------------------------|
| `docs/spec/rust/08-output-and-i18n.md` | 519「## 8. 使い方(`--help`)全文」、523「### 8.1 英語」、564「### 8.2 日本語」 | 527 の ` ```text ` 〜 562 の ` ``` `(中身 528-561、34 行) | 566 〜 600(中身 567-599、33 行) |
| `docs/spec/language-agnostic/08-output-and-i18n.md` | 544「## 8. …全文」、548「### 8.1 英語」、589「### 8.2 日本語」 | 552 〜 587(中身 553-586、34 行) | 591 〜 625(中身 592-624、33 行) |

- R08:521 と L08:546 は「標準出力、終了コード 0。使い方の誤りのときは、誤りの行と空行のあとに、同じ全文を標準エラーに出す」。L08:546 はさらに「各全文の末尾は改行で終わる。行の先頭の空白は、半角空白 2 文字(オプションの説明の折り返しの行は 22 文字)」。R08:602 は「(各全文の末尾は改行で終わる。…)」。
- 8.1 の前置き: R08:525「v0.10.0 以降の全文(`crates/cli/src/report/messages.rs` の `USAGE` と同じ。v0.9.x は…)」、L08:550「v0.10.0 以降の全文(参照実装の実際の出力と同じ。…)」。前置きの行に「v0.9.x」「v0.8.0 以前」の履歴が書かれ、ブロックの中には履歴は無い。8.2 には前置きの文が無い。
- 形: どちらも ` ```text ` のフェンス。英語は 34 行(`--remove-on-complete` の説明が 2 行)、日本語は 33 行(同じ説明が 1 行)。1 行目は `Usage:` / `使い方:`。

### 6.2 実装の `USAGE`

- `crates/cli/src/report/messages.rs:73-145` の `pub const USAGE: Text = Text::new("\<改行>…", "\<改行>…")`。`Text { pub en, pub ja }`(33-41、`Text::get(lang)`)。各文字列は `"\` の行継続で始まり(1 行目の前の改行を含まない)、最後の行の後の改行を含んで `",` で閉じる。中にエスケープは無い。
- `--help` の出力は `crates/cli/src/lib.rs:159-161` → `DisplayEvent::Help` → `crates/cli/src/report/render.rs:348-350` の `help()` = `messages::USAGE.get(self.language()).to_string()`。水準は Output(標準出力)。使い方の誤りでは `report/lines.rs:108-117` の `usage_text` が誤りの行と空行の後に同じ `USAGE` を足す(標準エラー)。
- 今ある確かめ: `crates/cli/tests/flow_aux.rs:451-460` は出力が `Usage:\n`・`使い方:\n` で始まることだけ。`crates/cli/src/tests/docs.rs:522-538` の `u7_nfr1_10_使い方の_watch_の行は_args_messages_readme_で揃う` は、`USAGE.en`・`USAGE.ja` が `watch` の行と `--follow`・`--interval` の行を含むことと、README の `## 使い方` のブロックが `watch` の行を含むことを、`contains` で確かめるだけ。全文の一致を確かめるテストは無い。

### 6.3 `src/tests/docs.rs` が README と `USAGE` を比べる方法

- `readme()`(37-43): `CARGO_MANIFEST_DIR/../../README.md` を読み、`\r\n` を `\n` にする。
- `block_after_heading(text, heading, fence)`(59-70): 見出しの文字列を `find` し、その後ろの最初の `` ```<fence>\n `` から `\n``` ` の前までを取り、末尾に改行を 1 つ足す。今は `## 使い方` の `text` ブロック(README の 225-235 の 9 行のコマンドの行)に使う。
- 実際の出力との全文の一致は、図・計画・ひな形の例で行う(`readme_の図の例は_実際の出力と一致する` 278-308、`readme_のひな形の例は_実際の日本語のひな形と一致する` 482-491。どれも `assert_eq!` で全文を比べる)。`USAGE` は crate の中の `crate::report::messages::USAGE` で直接読める(`docs.rs` は単体テストなので)。
- 統合テスト(`tests/`)から全文を比べるなら、`--help` の出力を得る口は、流れのテストの偽の `Sink`(`run_cli_with`)か、実バイナリ(`bin_support`)。`spec_numbers.rs` と同じく仕様書は `CARGO_MANIFEST_DIR` からの相対で読める。

### 6.4 違い

`USAGE.en` と R08・L08 の 8.1 のブロックの中身、`USAGE.ja` と R08・L08 の 8.2 のブロックの中身を、行ごとに `diff` で比べた(読むだけのコマンド)。**4 つとも違いは無い**(1 文字も違わない)。`block_after_heading` の「末尾に改行を 1 つ足す」形は、`USAGE` の末尾の改行と合う。README の `## 使い方` のブロックは `USAGE.ja` の 2〜10 行目の行頭の 2 つの空白を除いた形(コマンドの行だけ)で、全文ではない。

## 7. 今のテストの数

数え方: 統合テストのファイルは `crates/<crate>/tests/` の直下の `.rs`(補助のディレクトリは含めない)。`src/tests/` は `mod.rs` と補助を含むすべての `.rs`。`#[test]` は `grep -rE '^\s*#\[test\]' crates --include='*.rs'` の行の数。

| クレート | `tests/` の直下の `.rs` | `src/tests/` の `.rs` | `#[test]` |
|----------|------------------------|----------------------|-----------|
| core | 36 | — | 472 |
| runtime | 16 | — | 259 |
| cli | 27 | 12 | 625 |
| converter | 2 | 4 | 116 |
| 合計 | 81 | 16 | 1,472 |

`team.md:32` の数(core 36、runtime 16、cli 27、converter 2、`src/tests/` 12・4、`#[test]` 1,472)と一致する。v0.10.4 の分割はテストの数を変えていない(`report_messages.rs` の `with_all_events` に 2 つの変種を足しただけ)。

## Handoff Summary
- **Intent-relevant finding**: A-1 の `br4_1`(`crates/runtime/tests/runner_log.rs:72-95`)は、子の終了を観測してから `wait_copiers(&done_rx, DRAIN_LIMIT)`(`crates/runtime/src/runner.rs:228`、`DRAIN_LIMIT` は 48 の private の 2 秒)が終わるまでに、写すスレッドが残りを読み書きし終えることを前提にしている。上限も時計も差し替えられず、差し替えの口を足すのは `project.md` の NEVER に当たる。本番を曲げずに書ける形は、テスト専用の補助のバイナリ(`conductor-test-helper`)に「写し終わるまで終わらない」モードを足すこと、`output_cut_short` が付いた回を判定できない回として決めた回数やり直すこと、の 2 つ(組み合わせられる)。B-2 は、仕様書 R08・L08 の `--help` の全文(英日 4 つ)と `USAGE`(`messages.rs:73-145`)に今は違いが無く、`src/tests/docs.rs` の `block_after_heading` をそのまま使って全文を比べられる。
- **Risks / follow-up**:
  - B-1 で全体の探しを広げるとき、今の `has_version_note` は行ごと除くので、今の数と古い数が同じ行にある R04:10・R04:107・L04:8・L04:125(コマンド 8 と 6)と R02:157(変換の誤り 6)は全体の探しで見られない。決まった場所の検査で見るか、注記の範囲の外の数だけを見る形が要る。「N 種」の手がかりの語は、シグナル 4 種、`SignalError` 1 種、TOML の値 7 種などの別の数に当たりうる。
  - B-1 の実装の値は、`UsageErrorKind` が cli の private のモジュールにあるため、統合テストからはソースの文字列(`enum_variants`)で数えるのが今の形と揃う。`CreateError` は R08・L08 の 4.13 の表に成功の行が混ざるので、表の行の数では数えられない。
  - A-4 を名前の突き合わせにすると、`spec_numbers.rs` の `attempt_reasons` が `///` の文に依存しなくなる。R10 の行の数の確かめ(名前を含む `|` の行が 3)は、R10:168-170 の形(名前を括弧の中に書く)に依存したまま。
  - A-2 の決まりを「モジュールをまたぐものだけ `src/tests/`」にすると、cli の `src/tests/exit_codes.rs`(`exit` だけ)が合わない。cli の `nfr_source.rs` は `src/tests/` を OS 分岐と `panic!(` の検査から除き、runtime の `nfr_source.rs` は「`mod tests` はファイルの最後」を前提にする。
  - A-3 の team.md:60 は本番の 1 つ(`platform/unix.rs:20`)については正しい。テストの補助の 6 つ(`tests/common` などの `#![allow(dead_code)]`)を足して書き直す。
  - 版を 0.10.5 にするとき、`crates/*/Cargo.toml`(4)、`Cargo.lock`(4)、`crates/cli/tests/binary_basic.rs:267`(`conductor 0.10.4\n`)、仕様書 R・L の版の記述(`R00:3` ほか)を直す(前回の版の更新の範囲と同じ形)。
