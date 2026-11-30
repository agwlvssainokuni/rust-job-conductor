# コードの品質の評価

## テスト

| 項目 | 状態 |
|------|------|
| 枠組み | Rust 標準の `#[test]` だけ。テスト名は日本語 |
| 流れのテスト | `cli/tests/flow_*.rs` が偽の `Runtime`/`Sink`/`Env`/`Signals` を注入する |
| 実バイナリのテスト | `cli/tests/binary_*.rs`・`signals_real.rs` と runtime の `runner_*.rs` が、実際の子プロセス(補助バイナリ)を動かす |
| 非機能のテスト | 性能(`*_perf.rs`、`nfr_performance.rs`、`nfr_perf.rs`)、安全性、頑健さ、ソースの検査(`nfr_source.rs`)、内容(`nfr_content.rs`) |
| 網羅のテスト | `CommandKind::ALL`、テスト側の写し(core の `tests/common/kinds.rs`、cli の `src/tests/common/kinds.rs`) |
| 文書との一致 | README と仕様書の `--help` の全文(`src/tests/docs.rs`)、MSRV(`msrv_consistency.rs`)、仕様書の数(`tests/spec_numbers.rs`) |
| カバレッジ | CI の `coverage` で行 80% 以上を強制。チームの方針(test-after、行カバレッジ 80%)と一致する |
| OS | CI の `test` で ubuntu・macos・windows。`msrv-test` で 1.100.0 |

評価: 良い。純粋な中核と差し替え口の分離で、流れの失敗の経路まで偽の実装で試せる。弱いのは、cli の実バイナリのログのテストの、2 秒の待ちへの依存(下の「時間に頼るテスト」)。

### テストの数

数え方(2026-12-01、`8098a94`。読むだけのコマンドで数えた。テストは走らせていない):

- 統合テストのファイル: `crates/<crate>/tests/` の直下の `.rs`。補助のディレクトリは含めない。
- `src/tests/` のファイル: `common/` と `mod.rs` を含む全部の `.rs`。
- `#[test]`: `grep -rE '^\s*#\[test\]' crates --include='*.rs'` の行の数。

| クレート | `tests/` のファイル | `src/tests/` のファイル | `#[test]` |
|----------|--------------------|--------------------------|-----------|
| core | 36 | 0 | 472 |
| runtime | 16 | 0 | 259 |
| cli | 27 | 12 | 633 |
| converter | 2 | 4 | 116 |
| 合計 | 81 | 16 | 1,480 |

前回の知識ベース(`946c009`)の 1,472 から、v0.10.5 で cli が 8 増えた(`spec_numbers.rs` 12 → 19、`src/tests/docs.rs` 22 → 23)。`team.md` の Testing Posture の数と一致する。ファイルの末尾の `mod tests` を持つファイルは 38(core 16、runtime 12、converter 9、cli 1)。

## 時間に頼るテスト(この intent の依頼 1)

仕組み: `crates/runtime/src/runner.rs` の `run_with_log`(200-241)は、子の終了を観測した後で `wait_copiers(&done_rx, DRAIN_LIMIT)`(228)を呼ぶ。`DRAIN_LIMIT` は private の `const`(48、2 秒)、締め切りは `Instant::now()`。待ち切れると `output_cut_short` が付き、cli は Notice の警告の 1 行を標準エラーに足し、写すスレッドは残りを端末にもファイルにも書かない。終了コードは変わらない。上限は本番の定数で、テストの都合で変えない(`project.md` の NEVER)。

| テスト | 行 | 補助のモード | 落ちうる確かめ |
|--------|----|--------------|----------------|
| `crates/cli/tests/binary_log.rs` の `fr5_2` | 69-97 | `say hello oops` | 標準出力、標準エラーの全文、ファイルの中身 |
| 同 `fr5_3` | 114-137 | `say try- '' 75`(リトライ 2 回) | 標準出力の全文、3 つのファイルの中身 |
| 同 `fr5_5` | 167-184 | `say out-1 err-1`、`say out-2 err-2 3` | ログのあり・なしの標準出力・標準エラーの全文の一致 |
| 同 `nfr1_3` | 186-206 | `flood 16777216` | 標準出力とファイルの長さと中身 |
| 同 `nfr1_9` | 208-225 | `say A-out A-err`、`say B-out B-err`(`-v`) | 標準エラーの全文(警告の行と出力の欠け)、標準出力 |
| `crates/cli/tests/windows_demo.rs` の場面 15 | 405-427 | デモのスクリプト | ファイルの中身の `contains`(依頼の外) |
| `crates/cli/tests/signals_real.rs` | 64- | 中断と `log_dir` | 依頼の外 |

`binary_log.rs` のほかの 4 つ(`br3_4`、`br5_1`、`br5_4`、`br1_1`)は出力が無いか起動しないので、頼らない。

直し方の前提(詳細は intent の記録 `inception/reverse-engineering/developer-scan.md` の 1):

- runtime の補助の `--await-log`(v0.10.5)は、cli のテストからは使えない。`CARGO_BIN_EXE_*` は同じパッケージの bin だけで、モード `say`・`flood` も無く、完全なファイルのパスしか受けない。
- cli のログの名前は `conductor` が取る時刻を含み、テストからは前もって分からない。分かるのはディレクトリ(`<定義のディレクトリ>/logs`)、stem(ジョブ ID から)、試行の番号(ジョブには `CONDUCTOR_ATTEMPT`)。
- 前の試行(`fr5_3`)と前のジョブ(`fr5_5`、`nfr1_9`)のファイルが同じ大きさで同じディレクトリにあるので、「ディレクトリの中のどれか」を待つ形では足りない。stem と試行の番号で 1 つを選ぶ必要がある。
- 写すスレッドは端末へ書いてからファイルへ書くので、ファイルの大きさが届けば端末にも書かれている。
- 待ちを足しても、子の終了の後に写すスレッドが EOF を読むまでの時間は残る(小さな残りの危険。v0.10.5 の runtime と同じ)。

## 長い関数(この intent の依頼 2)

| 関数 | 行 | 長さ | 可変の状態 | 早い戻り | 主な覆うテスト |
|------|----|------|------------|----------|----------------|
| `run_job_with_retry` | `crates/cli/src/step.rs:189-302` | 114 行 | `retries_done`、`last_wait_secs`、`pending_end`、`&mut PipelineState` | `return` 2(273、298)、`?` 1(238) | `flow_retry.rs`(33)、`flow_run.rs` の試行とログ、`flow_pipeline.rs` のログ |
| `Walker::deliver` | `crates/converter/src/resolve.rs:315-423` | 109 行 | `self.stack` のいちばん内側のフレーム(`next`、`phase`、`entries`、`seen`、`merges`)、`first_unrep` | `return` 4(318、323、369、402) | `src/tests/read_resolve.rs`(28)、`convert_roundtrip.rs`、`convert_ac.rs`、`nfr_security.rs` |
| `run_pipeline` | `crates/cli/src/pipeline.rs:41-139` | 99 行 | `current: Option<PipelineState>` | `return` 10(44、51、67、73、82、95、106、109、123、126) | `flow_pipeline.rs`(41)、`flow_retry.rs` の `pipeline_*` |

分けるときに保つこと:

- `run_job_with_retry`: 偽の時計は呼ばれた回数で時刻を決める(`crates/cli/tests/common/mod.rs:324-328`)ので、`now()` の回数と順(試行の始まり、終わり)を変えない。試行の始まりの `Fast` の書き込みは起動の前に 1 回、リトライの待ちの間は書かない。次の試行は「前の試行を閉じる → 足す → 書く」の順。ログの警告はリトライの知らせより前。
- `Walker::deliver`: `record(NON_STRING_KEY)` と `error_at(MERGE_NOT_MAP)` は、段階(`phase`)を書き換える前に呼ぶ(経路に `(非文字列キー)`・`<<` が付く)。誤りの優先(上限の超過・文法の誤り → 表せない値)を変えない。
- `run_pipeline`: Run の後の判定は「エラーか分類なし → 停止」「完了 → `finish`」「合図 → 中断の記録」の順。Skip は「記録 → 表示 → 完了なら削除」。中断は「`Durable` の書き込み → 表示 → 128 + 番号」。
- 分けた関数は private に置き、公開の範囲を変えない。仕様書が名前を書く関数(`run_job_with_retry`、`run_pipeline`、`finish`、`resolve_log_dir`、`report_log_warnings`)は名前を保つ。

## リポジトリのファイルを読むテスト

| テスト | 読むもの |
|--------|----------|
| `crates/cli/tests/spec_numbers.rs`(1,280 行、19 テスト) | core・runtime・cli のソース、デモ、仕様書 2 版の全 `.md` |
| `crates/cli/src/tests/docs.rs`(581 行、23 テスト) | README、仕様書の 08 章の `--help` の全文 |
| `crates/cli/tests/nfr_source.rs` | cli の `src/` の全 `.rs`。`bin/` と `src/tests/` を `panic!(` の検査から除く。`lib.rs` の最後が `#[cfg(test)]\nmod tests;` |
| `crates/runtime/tests/nfr_source.rs` | runtime の `src/`(`bin/` を除く)。最初の `#[cfg(test)]` より前を製品のコードとして検査 |
| `crates/cli/tests/msrv_consistency.rs` | `Cargo.toml`、`README.md`、`ci.yml` |
| `crates/cli/tests/binary_basic.rs:267` | `--version` の出力 `conductor 0.10.5\n` |

`line!()`・`file!()` を使うコードは無く、ソースの行番号に依存するテストは無い。`step.rs`・`pipeline.rs`・`resolve.rs` をソースの文字列として読むテストも無い。

## 静的検査と書式

- `cargo fmt --all -- --check` と `cargo clippy --workspace --all-targets --locked -- -D warnings` が CI の `lint` で関門になる。設定ファイルは無く既定。
- lint の抑止は 7 か所: 本番は `crates/runtime/src/platform/unix.rs:20` の `#![allow(unsafe_code)]` だけ。ほかの 6 つはテストの補助のモジュールの `#![allow(dead_code)]`(`core/tests/common`、`core/tests/graph_common`、`runtime/tests/common`、`cli/tests/common`、`cli/tests/bin_support`、`cli/tests/signal_support`)。`team.md` の記述と一致する。

## CI/CD

- マージの関門(`ci.yml`): `lint`、`build-check`、`test`(3 OS)、`msrv-test`、`coverage`、`docs-check`。`startup-bench` は警告のみ。`coverage` は ubuntu-24.04 で全テストを計装して動かす(負荷で 2 秒の待ちに間に合わない回が出やすい場所)。
- リリース(`release.yml`): タグが `main` の上にあり `crates/cli/Cargo.toml` の版と一致すること → `ci.yml` の再利用 → 4 対象のビルドと smoke test → 下書きのリリース。
- 履歴: 1,161 コミット、マージ 0。タグは `v0.1.0`〜`v0.10.5` の 24 個。

## 版を 0.10.6 にする

前の版のコミット `f773a91`(「版を 0.10.5 にする」)は 22 ファイル、37 行。今の版の記述(`0.10.5`)は次の 37 行で、`f773a91` の hunk と一致する。

- `Cargo.lock`(40、53、63、72)、`crates/{cli,core,runtime,converter}/Cargo.toml`(各 3)
- `crates/cli/tests/binary_basic.rs:267`
- `docs/spec/language-agnostic/`: `00-README.md`(3、10)、`01-overview.md`・`02-architecture.md`・`05-execution-flow.md`・`06-state-file.md`・`07-process-and-signals.md`・`12-rebuild-guide.md`(各 3)、`04-cli.md`(306、310)、`08-output-and-i18n.md`(111)、`11-quality-and-build.md`(3、781)
- `docs/spec/rust/`: `00-README.md`(3、10)、`03-definition-format.md`・`09-converter.md`(各 1)、`04-cli.md`(1、268、274)、`11-quality-and-build.md`(23-26、28、562)、`12-rebuild-guide.md`(13、362)

ほかに「v0.10.5 の BR…」という履歴の注記が 6 行ある(`crates/cli/src/tests/docs.rs:540`、`crates/cli/tests/spec_numbers.rs:16`・`446`・`592`、`crates/runtime/tests/runner_log.rs:79`、`crates/runtime/src/bin/conductor-test-helper.rs:22`)。版の記述ではないので変えない。`README.md` に版は無い。

## 文書

- `README.md`(955 行)。必須の語句は `docs-check` と `docs.rs` が検査。
- 各モジュールの冒頭の `//!` が、責務、契約、規則の番号を日本語で書く。
- `docs/spec/` に 7 版の仕様。`rust/` と `language-agnostic/` は v0.10.5。`rust/11-quality-and-build.md` の runtime の補助の表(319-333)は `--await-log` を欠く。

## 簡易評価(良い / 普通 / 弱い)

| 観点 | 評価 | 根拠 |
|------|------|------|
| 命名の明瞭さ | 良い | Rust 標準の命名。文書が規則の番号と結ぶ |
| 関数の大きさ | 普通 | 100 行前後の関数が 3 つ(上の表)。ほかに `follow_watch`、`run_with_log` も長め |
| ファイルの大きさ | 普通 | 500 行を超える本体は `messages.rs`(780。文言の表)、`runner.rs`(709。半分は `mod tests`)、`state/reader.rs`(636)、core の `types.rs`(630)、`resolve.rs`(630)、`flow/record.rs` |
| エラーの扱い | 良い | 失敗はすべて戻り値。固定の文 |
| テストの存在 | 良い | 主要な経路にすべてテストがある |
| テストの安定さ | 普通 | cli の実バイナリのログのテストが、負荷のもとで 2 秒の待ちに間に合う前提を持つ |
| 重複 | 普通 | `run_individual` と `run_pipeline` は同じ形の流れを別々に持つ(共通の手順は `step` に出してある) |
| 不要なコード | 良い | `TODO`/`FIXME`/`HACK` は 0 |

## 守る性質(コードで確認したもの)

- `unsafe` は runtime の `platform/unix.rs` の `libc::kill` 1 か所。core・converter・cli は `#![forbid(unsafe_code)]`(cli の補助バイナリも `#![forbid(unsafe_code)]`)。
- 本体の `cfg(unix)`/`cfg(windows)` は `platform` の中だけ。
- ネットワークのコードとライブラリは無い。
- エラーの表示に入力の値を含めない。ステートに書くのは開始と終了の時刻だけ。
- テストの都合で本番のコードを曲げない(`project.md`)。出力の写しの上限は本番の定数のまま、待ちはテスト専用の補助に置く。

## 技術的負債と、この intent への影響

| 項目 | 場所 | 影響 |
|------|------|------|
| 負荷に弱いログのテスト | `crates/cli/tests/binary_log.rs` の 5 つ | 依頼 1 |
| cli の補助に待ちの口が無い | `crates/cli/src/bin/conductor-cli-test-helper.rs` | 依頼 1 で足す |
| 長い関数 | `step.rs:189-302`、`resolve.rs:315-423`、`pipeline.rs:41-139` | 依頼 2 |
| 仕様書の補助の表の欠け | `docs/spec/rust/11-quality-and-build.md:319-350` | 依頼 1 で補助を変えるなら合わせる |
| 同じ前提の他のテスト | `windows_demo.rs` の場面 15、`signals_real.rs:64` | 依頼の外 |
| 版を 0.10.6 にする | 上の 22 ファイル・37 行 | 整理の intent なので 3 桁目を上げる(`team.md`) |
