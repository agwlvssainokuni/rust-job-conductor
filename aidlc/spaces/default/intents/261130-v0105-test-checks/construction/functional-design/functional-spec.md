# 機能の仕様: v0.10.5 のテストと検査の整理

出典:
- 要件: `requirements.md`(承認済み)。直すと決めたレビューの指摘 R-01〜R-05 を含む。
- 設計の質問: `functional-design-questions.md` の Q1・Q2(まとめは確かめ済み)
- 規則と実体: `rules.md`、`entities.md`
- 引き渡し: `inception/reverse-engineering/developer-scan.md` の 1〜7
- ソース: 946c009 の時点(`dbf52f6` の後)

行の番号は目安です。作業では、名前と見出しで場所を確かめます。`R` は `docs/spec/rust/`、`L` は `docs/spec/language-agnostic/` を指します。

## 1. 全体

| 順 | 部分 | 変えるファイル | 規則 |
|---|---|---|---|
| 1 | A-1 補助のモード | `crates/runtime/src/bin/conductor-test-helper.rs` | BR1.1〜BR1.3 |
| 2 | A-1 テストの直し | `crates/runtime/tests/runner_log.rs` | BR1.4、BR1.5 |
| 3 | A-2 `parse_state` を動かす | `crates/runtime/src/state/reader.rs`(テストのときだけ組み立てる部分) | BR2.2 |
| 4 | A-4 試行の理由の名前 | `crates/cli/tests/spec_numbers.rs` | BR4.1 |
| 5 | B-1 7 つの数 | `crates/cli/tests/spec_numbers.rs` | BR5.1〜BR5.3 |
| 6 | B-2 `--help` の全文 | `crates/cli/src/tests/docs.rs` | BR6.1、BR6.2 |
| 7 | A-2・A-3・テストの数 | `aidlc/spaces/default/memory/team.md` | BR2.1、BR3.1、BR7.2 |
| 8 | 版 | 3852f7a と同じ 22 ファイル | BR7.1 |

本番のコードで変えるのは版だけです(NFR1)。`reader.rs` の直しは、テストのときだけ組み立てる関数を動かすもので、本番の組み立てには入りません。

## 2. A-1: 補助のモードとテスト(FR1、R-01、R-02)

### 2.1 補助のバイナリの新しい選択肢 `--await-log <path>`

- 置き場所は、今ある `--out <path>` と同じ。先頭の選択肢として受け取る。`--out` と一緒に使うときの順は、`--out` を先に、`--await-log` を後に置く。
- 意味: そのモードが標準出力と標準エラーに書き終えた後、終わる前に `<path>` のファイルを読み直す。ファイルの大きさが、自分が書いた合計のバイト数以上になるまで待つ。
  - 書いた合計のバイト数は、補助のバイナリが書くたびに数える。
- 当てるモードは `streams` と `echo` の 2 つ。ほかのモードでは、`--await-log` を受け取っても使わない。
- 待ち方: 10 ms ごとに `std::fs::metadata(path)` の大きさを見る。ファイルがまだ無いときは、0 とみなして待ち続ける。
- 待つ上限は 10 秒(R-02)。テストの 30 秒の `LIMIT` より短くし、落ちたときの理由を分かりやすくするため。
- 上限を超えたときは、次のようにする(R-02)。
  - 標準エラーに `conductor-test-helper: await-log: waited 10s for <N> bytes in the log, found <M>` と書く。
  - 終了コード 98 で終わる。
  - テストは終了コード 0 を期待しているので、落ちる。落ちたときの文に、何を待っていたかが出る。
- Windows でも動く。`std::fs::OpenOptions` は既定で、読み・書き・消しの共有を許すので、runtime が書いている最中のファイルの大きさを読める。大きさだけを見るので、改行の違いにも頼らない(NFR5)。
- これで、子(補助のバイナリ)が終わった時点で、出力はすべてログのファイルに入っている。`DRAIN_LIMIT` の 2 秒の中で写すスレッドがすることは、EOF を読んで終わることだけになる。
- 補助のバイナリは、テスト専用で配布しない。カバレッジからも除く(NFR2)。

### 2.2 テストの直し

| テスト | 直し |
|---|---|
| `br4_1_標準出力と標準エラーの両方がファイルに残り_各流れの中の順を保つ` | コマンドを `--await-log <ログのパス> streams 20` にする。確かめることは変えない(`LogOutcome::default()`、40 行、流れごとの順) |
| `br3_1_ディレクトリが無ければ作ってから起動する` | `--await-log <ログのパス> streams 1` にする。確かめることは変えない |
| `br4_2_ファイルにはジョブの出力だけを書く` | `--await-log <ログのパス> echo 'a b' c` にする。確かめることは変えない(ファイルの中身) |
| `br4_4_終了コードはログの有無で変わらない` | 変えない。`exit 7` は出力が無く、写すスレッドの仕事は EOF だけなので、待ちに頼る箇所が無い。これは確かめた結果 |
| `br4_4_ログありでもシグナルは今と同じく転送され_出力を待って戻る` | 変えない。`--out` で出力をファイルに書き、標準出力には何も書かないため、写すスレッドの仕事は EOF だけ。これは確かめた結果 |

- ログのパスは、`target(dir, id)` と `TIME` から作る(`<dir>/<id>.<TIME>.1.log`)。テストの中に、パスを作る小さな補助の関数を置く。パスの区切りは `Path::join` で作り、`q()` で引用する。
- テストの名前は変えない。

### 2.3 直ったことの確かめ(R-01)

1. 手元で `cargo test -p conductor-runtime --test runner_log --locked` を走らせる。
2. 手元でワークスペース全体のカバレッジの計測(`cargo llvm-cov --workspace …`)を **5 回続けて**走らせ、1 度も落ちないことを確かめる(Q2 A)。結果は `code-summary.md` に書く。1 度でも落ちたら、Build and Test の失敗の手順に入る。
3. Build and Test で、CI の `coverage` が通ることを確かめる。
4. 補助の上限の確かめ: `--await-log` に存在しないディレクトリのパスを渡し、10 秒後に終了コード 98 と文が出ることを、手で 1 度確かめる。結果は `code-summary.md` に書く(コミットはしない)。

## 3. A-2: `parse_state` と置き場所の決まり(FR2、Q1、R-05)

### 3.1 確かめた前提(R-05)

- core 16・runtime 12 の計 28 ファイルで、`mod tests` はファイルの最後の項目だった。機械で確かめた。
- `mod tests` の外にあるテスト専用の項目は、次の 2 つ。
  - `crates/core/src/lib.rs` の `#[cfg(test)] mod test_support;`。単体テストの補助。
  - `crates/runtime/src/state/reader.rs:187-190` の `#[cfg(test)] fn parse_state`。

### 3.2 `parse_state` を動かす

- `parse_state` を、`reader.rs` の `mod tests` の中に移す。中身は変えない。
- これで、`reader.rs` の最初の `#[cfg(test)]` が `mod tests` になる。runtime の `nfr_source.rs` の `production_part` が、191〜391 行も本番のコードとして検査するようになる。
- 確かめ方:
  - `cargo test -p conductor-runtime --lib --locked` を走らせる。
  - `cargo test -p conductor-runtime --test nfr_source --locked` を走らせる。後者が新たに 191〜391 行を検査して落ちたら、止めて報告する。今の本番のコードに `.unwrap()` などは無い見込み。

### 3.3 team.md の書き換え(FR2.1、FR2.2)

Testing Posture の節の、「流れのテストは偽の…」で始まる行の後に、1 行を足す。

> - 単体テストの置き場所: core と runtime は、ファイルの末尾の `#[cfg(test)] mod tests` に置き、`mod tests` を必ずファイルの最後の項目にする(runtime の `nfr_source.rs` は最初の `#[cfg(test)]` より前を本番のコードとして検査する)。テスト専用の項目は `mod tests` の中か、`test_support`(core)に置く。cli と converter は、公開を絞ったクレートの中の項目を直接確かめるため、`src/tests/` に置く(例外は cli の `panic_hook.rs` の `mod tests`)。

## 4. A-3: `#[allow]` の記述(FR3)

Code Style の節の、「設定ファイル(`rustfmt.toml`、`clippy.toml`)は無く」で始まる行を、次の文に置き換える。

> - 設定ファイル(`rustfmt.toml`、`clippy.toml`)は無く、既定を使う。本番のコードの lint の抑止(`#[allow]`)は `platform/unix.rs` の `unsafe_code` の 1 つだけ。統合テストの補助の共通モジュール 6 つ(`tests/common/` など)は、各テストのファイルが一部の補助を使わないため、`#![allow(dead_code)]` を持つ。必要になったら設定をリポジトリのルートに置く。

## 5. A-4: 試行の理由の名前(FR4)

- `spec_numbers.rs` に、期待する名前の並び `ATTEMPT_REASONS: [&str; 3] = ["NO_ATTEMPT", "BAD_TIME", "UNFINISHED_ATTEMPT"]` を置く。
- `attempt_reasons()` は、`///` に頼る取り出しをやめる。代わりに、`crates/runtime/src/error.rs` の `mod reason {` から `}` までの中に、各名前の `pub const <名前>:` の行があるかを確かめる。無い名前があれば、名前を書いて落とす。
- テスト `試行の誤りの理由の数と名前は_仕様書と実装で一致する` は、名前を変えずに、並びを元にする。確かめることは次の 3 つ。
  1. R10 の表の、名前を `` `…` `` で持つ行の数が、並びの数と同じ。
  2. R10 と R12 に、各名前がある。
  3. L12 の「試行の N つの理由」の N が、並びの数と同じ。

## 6. B-1: 7 つの数(FR5)

### 6.1 実装の値

どの数も、`spec_numbers.rs` の今の `enum_variants(<file>, <見出しの行>)` で数える。

| # | 数 | ファイル | 見出しの行 |
|---|---|---|---|
| 13 | 使い方の誤り 8 | `crates/cli/src/types.rs` | `pub enum UsageErrorKind {` |
| 14 | ステートの誤り 6 | `crates/runtime/src/error.rs` | `pub enum StateErrorKind {` |
| 15 | 変換の誤り 6 | `crates/converter/src/error.rs` | `pub enum ConversionErrorKind {` |
| 16 | `command` の誤り 2 | `crates/runtime/src/error.rs` | `pub enum CommandErrorKind {` |
| 17 | ファイルの作成の誤り 5 | `crates/runtime/src/file_create.rs` | `pub enum CreateError {` |
| 18 | 食い違い 3 | `crates/core/src/consistency.rs` | `pub enum MismatchKind {` |
| 19 | コマンド 8 | `crates/cli/src/types.rs` | `pub enum CommandKind {` |

- 19 は、`pub const ALL: [CommandKind; N]` の N と同じであることも確かめる。

### 6.2 決まった場所(必ず見る。無ければ失敗)

| # | 決まった場所 |
|---|---|
| 13 | R10 の「`UsageErrorKind`(N 種)」(語)。R08 の「### 4.2 使い方の誤り」の後の表(行)。L10 の「8 種: `UnknownCommand`」の行(語)。L08 の「### 4.2 使い方の誤り」の後の表(行) |
| 14 | R10 の「`StateErrorKind`(N 種)」(語)。R08 の「### 4.5 ステートの誤り」の後の表(行)。L10 の「ステートの誤り(終了コード 65): N 種。」(語)。L08 の同じ見出しの後の表(行) |
| 15 | R10 の「`ConversionErrorKind`(N 種)」(語)。R02 の「`ConversionErrorKind`(N 種)」(語。同じ行に版の注記がある)。R09・L09 の「種類(N 種):」(語)と、その後の表(行)。L10 の「N 種: `fileMissing`」(語) |
| 16 | R10 の「`CommandErrorKind`(N 種)」(語)。L10 の「`command` の誤り(終了コード 64): N 種。」(語)。R08・L08 の `command` の誤りの見出しの後の表(行) |
| 17 | R10 の「`CreateError`(N 種」(語)。L10 の「ファイルの作成の誤り(v0.9.0 以降)**: N 種。」(語)。L06 の「(下の N 種)」(語)と、その後の表(行)。R08・L08 の 4.13 の表は、成功の行が混ざるので数えない |
| 18 | R10 の「`MismatchKind`(N 種)」(語)。L10 の「定義との食い違い(終了コード 65): N 種。」(語) |
| 19 | R04・L04 の「サブコマンドは N つだけ」(語)と「N コマンド(」(語)。どちらも同じ行に版の注記があり、決まった場所で見る。R12・L12 の「サブコマンドは N つ。」(語) |

- 取り方の「語」は、見出しや文の決まった語の後ろ(または前)の数を読むこと。「行」は、見出しの下の最初の表の本体の行の数を数えること。どちらも今ある補助(`table_rows_after` など)を使う。

### 6.3 全体の探し

- 手がかりの語は、識別子(`UsageErrorKind` など)と、日本語の名前(「使い方の誤り」「ステートの誤り」「変換の誤り」「ファイルの作成の誤り」「食い違い」)にする。手がかりの近くの「N 種」を、今ある `bound_numbers` で結び付ける。
- 「シグナル 4 種」「`SignalError`(1 種)」「4 コマンド」(AC-331)のような別の数は、手がかりの語を含まないので当たらない。全体の探しで 1 件も当たらない数は、全体の探しを持たない(決まった場所だけ)と、`code-summary.md` の表に書く。
- コマンドの数の全体の探しは持たない。理由は、「N コマンド」の書き方が別の数(AC-331 の 4 コマンド)と混ざるため。
- 手がかりと取り出しの形は、コード生成で今の仕様書に当てて調整してよい。調整した結果は、v0.10.3 と同じく `code-summary.md` に表で書く。違う数を逃がす調整はしない。

### 6.4 効くことの確かめ(FR5.3)

コード生成の中で、次の 3 つを一時的に行い、テストが落ちることを確かめてから元に戻す。

1. R10 の「`UsageErrorKind`(8 種)」を 9 種にする。
2. R04 の「8 コマンド」を 9 にする。
3. L06 の作成の誤りの表の行を 1 つ消す。

元に戻すときは、ファイルの道具で書き戻す。結果は `code-summary.md` に書く。

## 7. B-2: `--help` の全文(FR6、R-03)

### 7.1 前提(R-03)

- 仕様書の `--help` の全文は 4 つある(R08・L08 の 8.1 英語、8.2 日本語)。
- 今の `USAGE.en`・`USAGE.ja` と、1 文字も違わないことを確かめた(読み直しのときの `diff`。引き渡しの 6.4)。

### 7.2 テスト

- 置き場所: `crates/cli/src/tests/docs.rs`(単体テスト)。`crate::report::messages::USAGE` を直接読める。
- テストの名前: `仕様書の_help_の全文は_usage_と一致する`。
- 読み方:
  - 仕様書は、`CARGO_MANIFEST_DIR/../../docs/spec/<rust|language-agnostic>/08-output-and-i18n.md` を読む。`\r\n` を `\n` にする。
  - まず `## 8. ` で始まる見出しを探し、その後ろの `### 8.1 ` と `### 8.2 ` の見出しの下の、最初の `` ```text `` のブロックを取る。今ある `block_after_heading` を使う(見出しを `find` する位置を `## 8.` の後ろに限る、小さな補助を足す)。
- 比べ方: 4 つのブロックを、それぞれ `USAGE.en`・`USAGE.ja` と `assert_eq!` で比べる。落ちたときの文には、どの文書のどの言語かを入れる。
- 合否(3 つ。R-03):
  1. 今の仕様書で通る。
  2. 仕様書か `USAGE` を 1 文字ずらすと落ちる(コード生成の中で一時的にずらして確かめる)。
  3. Windows でも通る(CI)。

## 8. team.md のテストの数(FR7.2、R-04)

- 場所: Testing Posture の節の、「テストの種類:」で始まる行。
- 数え直す数は 3 つ。版を上げる前に数える。
  1. 各クレートの `tests/` の直下の `.rs` の数(`find crates/<crate>/tests -maxdepth 1 -name '*.rs' | wc -l`)
  2. `crates/cli/src/tests/` と `crates/converter/src/tests/` の、`mod.rs` と補助を含むすべての `.rs` の数
  3. `grep -rE '^\s*#\[test\]' crates --include='*.rs'` の行の数
- この intent では、統合テストのファイルは増えない見込み。`#[test]` は B-2 の 1 つが増える見込み。
- 書き換えは、その行の数だけ。数え方の書き方は今のまま。

## 9. 版(FR7.1)

- 3852f7a と同じ 22 ファイルの `0.10.4` を `0.10.5` にする。
- `Cargo.lock` は、4 つのクレートの版の行だけを直す。

## 10. コミットの単位(NFR6)

1. `runtime: テスト用の補助に、出力がログに入るまで待つ選択肢を足す`
2. `runtime: ログの写しのテストを、補助が出力を待つ形にする`
3. `runtime: reader.rs のテスト専用の関数を mod tests に移す`
4. `cli: spec_numbers の試行の理由を名前で突き合わせる`
5. `cli: spec_numbers に誤りの種類とコマンドの数を足す`。見つかった仕様書のずれを直すときは、別のコミット `docs:` にする。
6. `cli: 仕様書の --help の全文を USAGE と突き合わせるテストを足す`
7. `aidlc: team.md の単体テストの置き場所と #[allow] の記述を書く`
8. `aidlc: team.md のテストの数を数え直す`
9. `版を 0.10.5 にする`
