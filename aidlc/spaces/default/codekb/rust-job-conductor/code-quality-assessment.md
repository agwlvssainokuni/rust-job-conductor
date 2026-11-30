# コードの品質の評価

## テスト

| 項目 | 状態 |
|------|------|
| 枠組み | Rust 標準の `#[test]` だけ。テスト名は日本語 |
| `#[test]` の数 | core 472、runtime 259、cli 625、converter 116(合計 1,472) |
| 統合テスト | core 36、runtime 16、cli 27、converter 2 のファイル |
| 単体テスト | ファイルの末尾の `mod tests`(38 か所)と、`crates/cli/src/tests/`(12 ファイル)、`crates/converter/src/tests/`(4 ファイル)。置き場所は `code-structure.md` の「テストの配置」 |
| 流れのテスト | `cli/tests/flow_*.rs` が偽の `Runtime`/`Sink`/`Env`/`Signals` を注入する |
| 実バイナリのテスト | `cli/tests/binary_*.rs` と runtime の `runner_*.rs` が、実際の子プロセス(補助バイナリ)を動かす |
| 非機能のテスト | 性能(`*_perf.rs`、`nfr_performance.rs`、`nfr_perf.rs`)、安全性、頑健さ、ソースの検査(`nfr_source.rs`)、内容(`nfr_content.rs`) |
| 網羅のテスト | `CommandKind::ALL`、テスト側の写し(core の `tests/common/kinds.rs`、cli の `src/tests/common/kinds.rs`。定義の誤り 34、`.env` の誤り 14、変換の誤り 6、作成の誤り 5、使い方の誤り 8) |
| 文書との一致 | README(`src/tests/docs.rs`、`msrv_consistency.rs`)、仕様書の数(`tests/spec_numbers.rs`) |
| カバレッジ | CI の `coverage` で行 80% 以上を強制。チームの方針(test-after、行カバレッジ 80%)と一致する |
| OS | CI の `test` で ubuntu・macos・windows。`msrv-test` で 1.100.0 |

評価: 良い。純粋な中核と差し替え口の分離で、流れの失敗の経路まで偽の実装で試せる。弱いのは、実際の子プロセスとスレッドを使うテストの、時間の上限への依存(下の「時間に頼るテスト」)。

### テストの数

数え方(2026-12-01、`946c009`。読むだけのコマンドで数えた。テストは走らせていない):

- 統合テストのファイル: `crates/<crate>/tests/` の直下の `.rs`。補助のディレクトリは含めない。
- `src/tests/` のファイル: `common/` と `mod.rs` を含む全部の `.rs`。
- `#[test]`: `grep -rE '^\s*#\[test\]' crates --include='*.rs'` の行の数。

| クレート | `tests/` のファイル | `src/tests/` のファイル | `#[test]` |
|----------|--------------------|--------------------------|-----------|
| core | 36 | — | 472 |
| runtime | 16 | — | 259 |
| cli | 27 | 12 | 625 |
| converter | 2 | 4 | 116 |
| 合計 | 81 | 16 | 1,472 |

前回の知識ベース(v0.10.4 の intent、`9376cb7`)から数の差は無い(v0.10.4 の分割はテストを足していない)。`team.md` の Testing Posture の数と一致する。

## 時間に頼るテスト(この intent の A-1)

| テスト | 時間の前提 | 負荷で落ちる向き |
|--------|------------|------------------|
| `crates/runtime/tests/runner_log.rs:72-95` の `br4_1`(`streams 20`、ログあり) | 子の終了の後 2 秒(`DRAIN_LIMIT`)のうちに、写すスレッド 2 つが残りを読み書きして終わる。待ち切れれば `output_cut_short` が付き、`log == default` と 40 行の確かめで落ちる | 落ちる(報告された不安定さ) |
| 同 `br3_1`(`streams 1`)、`br4_2`(`echo`)、`br4_4`(`exit 7`) | 同じ前提(出力は少ない) | 落ちうる |
| 同 `br4_4`(シグナル、`cfg(unix)`) | 合図から 10 秒未満で戻る、`log == default` | 落ちうる |
| 同 `br4_5`(`orphan 30`、`cfg(unix)`) | 経過が 2 秒以上 10 秒未満で、`output_cut_short` が付く | 上限 10 秒の側だけ |
| `crates/cli/tests/binary_log.rs` | 実バイナリで、ログありの標準エラーの全文を比べる(待ち切れれば警告の 1 行が足される) | 落ちうる |
| `crates/runtime/tests/wait_interruptible.rs:36`・`45`・`68` | 500ms・1200ms 未満 | 落ちうる |
| `runner.rs` の `mod tests` の `スレッドの終わりを待ち_待ち切れなければ_false`、`wait_interruptible.rs:28`、`br4_5` の 2 秒以上 | 下限だけ | 落ちない |

- 仕組み: `crates/runtime/src/runner.rs` の `run_with_log`(200-241)は、子の終了を観測した後で `wait_copiers(&done_rx, DRAIN_LIMIT)`(228)を呼ぶ。`DRAIN_LIMIT` は private の `const`(48)、締め切りは `Instant::now()`(340)。テストから上限も時計も差し替えられない。統合テストは `cfg(test)` なしでライブラリをコンパイルする。
- 本番を曲げない直し方の候補(詳細は intent の記録 `inception/reverse-engineering/developer-scan.md` の 1.4): (1) テスト専用の補助バイナリに、書いた出力がログのファイルに入る(または印のファイルが置かれる)まで終わらないモードを足し、2 秒の中ですることを EOF の読み取りだけにする。(2) `output_cut_short` の付いた回を「判定できない回」として決めた回数やり直し、付かなかった回の中身を厳しく確かめる。(3) 流れの中の順と同じバイト列は、`runner.rs` の `mod tests` の `copy_stream` のテスト(偽の読み手・書き手。時間に頼らない)が既に確かめている。上限を引数・環境変数・`cfg(coverage)` で変える形は、`project.md` の NEVER「テストの都合で本番のコードを曲げない」に当たる。

## リポジトリのファイルを読むテスト(この intent の A-4・B-1・B-2)

| テスト | 読むもの | この intent との関わり |
|--------|----------|------------------------|
| `crates/cli/tests/spec_numbers.rs`(930 行、12 テスト) | `walk/mod.rs`(`PIPELINE_KEYS`・`JOB_KEYS`)、`state/reader.rs`、`runtime/src/error.rs`(`mod reason`)、`report/messages.rs`(`HEADER_`)、`cli/src/types.rs`(`--interval` の定数、`GraphFormat`)、core の `error.rs`・`envfile/mod.rs`、デモ、仕様書 2 版の全 `.md` | A-4: `attempt_reasons`(443-474)は `///` の行に「試行」を含む `pub const` を選ぶ。B-1: 対象の数の取り出しは `enum_variants`(113-143)で書ける(`UsageErrorKind`、`StateErrorKind`、`ConversionErrorKind`、`CommandErrorKind`、`CreateError`、`MismatchKind`、`CommandKind`)。全体の探しの `has_version_note`(295-312)は行ごとに除くので、今の数と古い数が同じ行にある R04:10・R04:107・L04:8・L04:125・R02:157 の今の数は、全体の探しで見られない |
| `crates/cli/src/tests/docs.rs`(22 テスト) | README だけ。`block_after_heading`(59-70)で見出しの後のコードブロックを取り、実際の出力と `assert_eq!` で全文を比べる例がある(図、計画、ひな形)。`USAGE` は `watch` の行を `contains` で見るだけ(522-538) | B-2: 同じ補助で仕様書の 08 章 8.1・8.2 の ` ```text ` を取り、`USAGE.en`・`USAGE.ja` と比べられる(今は 4 つとも 1 文字も違わない) |
| `crates/cli/tests/flow_aux.rs:451-460` | `--help` の出力の先頭(`Usage:\n`・`使い方:\n`)だけ | B-2: 全文は見ていない |
| `crates/cli/tests/nfr_source.rs` | cli の `src/` の全 `.rs`。`src/tests/` を OS の分岐と `panic!(` の検査から除く。`#[path]`・`include!` 系は `src/tests/` の外で禁止。`lib.rs` の最後が `#[cfg(test)]\nmod tests;` | A-2 の決まりに関わる |
| `crates/runtime/tests/nfr_source.rs` | runtime の `src/`(`bin/` を除く)。最初の `#[cfg(test)]` より前を製品のコードとして検査。`allow(unsafe_code)` は `platform/unix.rs` だけ | A-2(`mod tests` はファイルの最後)、A-3 |
| `crates/cli/tests/msrv_consistency.rs` | `Cargo.toml`、`README.md`、`ci.yml` | 関わらない |
| `crates/cli/tests/binary_basic.rs:267` | `--version` の出力 `conductor 0.10.4\n` | 版を 0.10.5 にするとき直す |

`line!()`・`file!()` を使うコードは無く、ソースの行番号に依存するテストは無い。

## 静的検査と書式

- `cargo fmt --all -- --check` と `cargo clippy --workspace --all-targets --locked -- -D warnings` が CI の `lint` で関門になる。設定ファイルは無く既定。`Cargo.toml` に `[lints]` は無い。
- lint の抑止は 7 か所(`#[expect`、`cfg_attr` の中の `allow` は無い):

| 場所 | 属性 | 種類 |
|------|------|------|
| `crates/runtime/src/platform/unix.rs:20` | `#![allow(unsafe_code)]` | 本番(唯一) |
| `crates/core/tests/common/mod.rs:17` | `#![allow(dead_code)]` | テストの補助 |
| `crates/core/tests/graph_common/mod.rs:18` | `#![allow(dead_code)]` | テストの補助 |
| `crates/runtime/tests/common/mod.rs:16` | `#![allow(dead_code)]` | テストの補助 |
| `crates/cli/tests/common/mod.rs:16` | `#![allow(dead_code)]` | テストの補助 |
| `crates/cli/tests/bin_support/mod.rs:16` | `#![allow(dead_code)]` | テストの補助 |
| `crates/cli/tests/signal_support/mod.rs:17` | `#![allow(dead_code)]` | テストの補助 |

- テストの補助の `dead_code` の抑止は、統合テストの各ファイル(1 ファイル 1 クレート)が補助の一部しか使わないため。`src/tests/` と、ファイルの中の `mod tests` には抑止が無い。
- `aidlc/spaces/default/memory/team.md:60` の「lint の抑止(`#[allow]`)は `platform/unix.rs` の `unsafe_code` の 1 つだけ」は本番について正しく、テストの補助の 6 つと合わない(この intent の A-3)。

## CI/CD

- マージの関門(`ci.yml`): `lint`、`build-check`、`test`(3 OS)、`msrv-test`、`coverage`、`docs-check`。`startup-bench` は警告のみ。`coverage` は ubuntu-24.04 で全テストを計装して動かす(A-1 の不安定さが出る場所)。
- リリース(`release.yml`): タグが `main` の上にあり `crates/cli/Cargo.toml` の版と一致すること → `ci.yml` の再利用 → 4 対象のビルドと smoke test → 下書きのリリース。
- 履歴: 1,139 コミット、マージ 0。タグは `v0.1.0`〜`v0.10.4` の 23 個。

## 文書

- `README.md`(955 行)。必須の語句は `docs-check` と `docs.rs` が検査。`## 使い方` のブロックはコマンドの 9 行だけ(全文ではない)。
- 各モジュールの冒頭の `//!` が、責務、契約、規則の番号を日本語で書く。
- `docs/spec/` に 7 版の仕様。`rust/` と `language-agnostic/` は v0.10.4。08 章 8 節に `--help` の全文(英日)がある。

## 簡易評価(良い / 普通 / 弱い)

| 観点 | 評価 | 根拠 |
|------|------|------|
| 命名の明瞭さ | 良い | Rust 標準の命名。文書が規則の番号と結ぶ |
| 関数の大きさ | 普通 | v0.10.4 で `render` と `build_command` を分けた。`follow_watch`、`run_job_with_retry`、`run_with_log` は長め |
| ファイルの大きさ | 普通 | 500 行を超える本体は `messages.rs`(780。文言の表)、`runner.rs`(709。うち 351 行目からの `mod tests` が約 360 行)、`state/reader.rs`(637)、core の `types.rs`(630)、`resolve.rs`(630)、`flow/record.rs`(590) |
| エラーの扱い | 良い | 失敗はすべて戻り値。固定の文 |
| テストの存在 | 良い | 主要な経路にすべてテストがある |
| テストの安定さ | 普通 | ログつきの起動のテストが、負荷のもとで 2 秒の待ちに間に合う前提を持つ |
| 重複 | 普通 | 使い方の全文が `messages.rs` と仕様書 2 版(英日で 4 つ)にあり、一致の検査が無い |
| 不要なコード | 良い | `TODO`/`FIXME`/`HACK` は 0 |

## 守る性質(コードで確認したもの)

- `unsafe` は runtime の `platform/unix.rs` の `libc::kill` 1 か所。core・converter・cli は `#![forbid(unsafe_code)]`。
- 本体の `cfg(unix)`/`cfg(windows)` は `platform` の中だけ(cli の `src/tests/` は検査の外)。
- ネットワークのコードとライブラリは無い。
- エラーの表示に入力の値を含めない。ステートに書くのは開始と終了の時刻だけ。
- テストの都合で本番のコードを曲げない(`project.md`)。数の取り出しはソースの文字列を読み、出力の写しの上限は本番の定数のまま。

## 技術的負債と、この intent への影響

| 項目 | 場所 | 影響 |
|------|------|------|
| 負荷に弱いログのテスト | `crates/runtime/tests/runner_log.rs`、`crates/cli/tests/binary_log.rs` | A-1 |
| 単体テストの置き場所の決まりが無い | core・runtime は末尾の `mod tests`、cli は `src/tests/`(`exit_codes.rs` は `exit` だけを使う)、converter は両方 | A-2 |
| `team.md` の `#[allow]` の記述 | `aidlc/spaces/default/memory/team.md:60` | A-3 |
| `///` の文に依存する理由の選び方 | `spec_numbers.rs:443-474` | A-4 |
| 数の検査の範囲と、行ごとの履歴の除外 | `spec_numbers.rs:295-312` | B-1 |
| `--help` の全文の一致の検査が無い | `messages.rs:73-145`、R08:519-602、L08:544-626 | B-2 |
| 版を 0.10.5 にする | 4 つの `Cargo.toml`、`Cargo.lock`(4 か所)、`binary_basic.rs:267`、仕様書の 2 版の版の記述 | 整理の intent なので 3 桁目を上げる(`team.md`) |
| `watch --follow` の「止まった」の判定 | `crates/core/src/flow/activity.rs` | 変えない |
