# コードの要約: v0.10.5 のテストと検査の整理

この文書は、承認済みの計画(`code-generation-plan.md`)の Step 1〜12 の記録です。Step 1〜7 は先の依頼で、Step 8〜12(5 回の計測、team.md、版、まとめ)は後の依頼で行いました。

行番号は、Step 7 のコミット(e89ec1c)の時点の値です。仕様書はこの作業で変えていないので、946c009 の時点と同じです。`R` = `docs/spec/rust/`、`L` = `docs/spec/language-agnostic/`。

## コミット

| ステップ | コミット | 件名 |
|---|---|---|
| Step 2 | 36612f5 | `runtime: テスト用の補助に、出力がログに入るまで待つ選択肢を足す` |
| Step 3 | 10810ac | `runtime: ログの写しのテストを、補助が出力を待つ形にする` |
| Step 4 | f0bdc92 | `runtime: reader.rs のテスト専用の関数を mod tests に移す` |
| Step 5 | 65d4b3f | `cli: spec_numbers の試行の理由を名前で突き合わせる` |
| Step 6 | bec4c5f | `cli: spec_numbers に誤りの種類とコマンドの数を足す` |
| Step 7 | e89ec1c | `cli: 仕様書の --help の全文を USAGE と突き合わせるテストを足す` |
| Step 9 | 5ef91f3 | `aidlc: team.md の単体テストの置き場所と #[allow] の記述を書く` |
| Step 10 | 2d0561b | `aidlc: team.md のテストの数を数え直す` |
| Step 11 | f773a91 | `版を 0.10.5 にする` |
| Step 12 | (この記録のコミット) | `aidlc: v0.10.5 のコード生成の記録を書く` |

Step 6 では、注記の無いずれが見つからなかったので、`docs: 仕様書の数を実装に合わせる` のコミットはありません。効くことの確かめの一時的なずらしは、どれもコミットしていません。

## Step 1: 出発点

変更の前(d7849d8 の時点。`crates`・`docs`・`Cargo.lock`・memory に差分なし)に走らせた結果です。

- `cargo test --workspace --locked`: すべて通った。90 のテストの集まりで、1,449 個が通り、1 個が無視(`#[ignore]`)、失敗は 0。
- `grep -rE '^\s*#\[test\]' crates --include='*.rs'` の行の数: 1,472(team.md の記述と同じ)。
- `cargo test -p conductor-cli --test spec_numbers --locked`: 12 個すべて通った。

## Step 2: 補助の `--await-log`(BR1.1〜BR1.3、R-01)

- `crates/runtime/src/bin/conductor-test-helper.rs` に、先頭の選択肢 `--await-log <path>` を足した。`--out <path>` の後に受け取る。
- 数えるのは、`echo`(`--out` が無いときの `println!` の行と改行)と `streams`(`write_all` と flush が成功した行)で、標準出力と標準エラーに書いたバイトだけ。`--out` のファイルへの書き込みは数えない。`--out` と一緒に渡したときは、`--await-log` を捨てて待たない(R-01)。この扱いは、ファイルの `//!` に書いた。
- 待ち方は、10 ms ごとに `std::fs::metadata(path)` の大きさを見る。無いファイルは 0 とみなす。上限は 10 秒で、超えたら標準エラーに `conductor-test-helper: await-log: waited 10s for <N> bytes in the log, found <M>` を書き、終了コード 98 で終わる。ほかのモードでは使わない。
- `cargo build -p conductor-runtime --bins --locked`: 通った。

### 上限の手での確かめ(コミットはしない)

- 無いディレクトリのパス(`target/no-such-dir-v0105/x.log`)を渡して `--await-log … streams 2` を走らせた。
  - 標準出力と標準エラーに `out 0`・`err 0`・`out 1`・`err 1` が出た後、`conductor-test-helper: await-log: waited 10s for 24 bytes in the log, found 0` が出た。
  - 終了コードは 98。経過は、秒の単位の時計で 11 秒(始まりの秒の切り捨てを含む。10 秒の上限に、最後の 1 回の 10 ms の眠りが乗った値)。
  - 24 バイトは、`out 0\n`・`err 0\n`・`out 1\n`・`err 1\n` の合計で、数え方が合っている。
- 追加で、`--out` と `--await-log` を一緒に渡して `echo a` を走らせ、待たずに(0 秒で)終了コード 0 で終わることを見た(R-01)。

## Step 3: `runner_log` のテスト(BR1.4)

- `crates/runtime/tests/runner_log.rs` に、ログのパスを作る `log_path(dir, job_id)`(`<dir>/<job_id>.<TIME>.1.log`。`Path::join`)と、`--await-log <ログのパス>` を前に付けた command を作る `helper_awaiting(dir, job_id, rest)`(パスは `q()` で引用)を足した。
- `br4_1`(`streams 20`)、`br3_1`(`streams 1`)、`br4_2`(`echo 'a b' c`)の command だけを、`helper_awaiting` を使う形にした。確かめの行(`assert`)と、テストの名前は変えていない(`git diff` で、変わったのは command を組み立てる 3 か所と、補助の関数と `use` だけ)。`br4_4` の 2 つは変えていない。
- `cargo test -p conductor-runtime --test runner_log --locked`: 8 個すべて通った。

## Step 4: `parse_state` の移し(BR2.2)

- `crates/runtime/src/state/reader.rs` の `#[cfg(test)] fn parse_state` を、`mod tests` の `use super::*;` の後ろに移した。本体と文書コメントは変えていない(`mod tests` の中なので、`#[cfg(test)]` の属性だけを外した)。
- これで、`reader.rs` の最初の `#[cfg(test)]` は `mod tests` になった。
- `cargo test -p conductor-runtime --lib --locked`: 88 個すべて通った。
- `cargo test -p conductor-runtime --test nfr_source --locked`: 5 個すべて通った。新たに検査されるようになった行(旧 191〜391 行)で落ちるものは無かった。

## Step 5: 試行の理由の名前(BR4.1)

- `spec_numbers.rs` に `ATTEMPT_REASONS: [&str; 3] = ["NO_ATTEMPT", "BAD_TIME", "UNFINISHED_ATTEMPT"]` を置いた。
- `///` の言い回しに頼る `attempt_reasons()` をやめ、`reason_consts()`(`mod reason {` から `}` までの `pub const` の名前をすべて集める)に替えた。テストは、並びの各名前が `pub const` にあるかを確かめ、無ければ名前を書いて落ちる。
- テスト `試行の誤りの理由の数と名前は_仕様書と実装で一致する` は、名前を変えずに、並びを元にした。確かめることは、(1) `mod reason` に各名前の `pub const` がある、(2) R10 の表で名前を `` `…` `` で含む行の数が 3、(3) R10 と R12 に各名前がある、(4) L12 の「試行の N つの理由」の N が 3。
- `cargo test -p conductor-cli --test spec_numbers --locked`: 12 個すべて通った。

### 効くことの確かめ(A-4)

`ATTEMPT_REASONS` の `BAD_TIME` を、ファイルの道具で `BAD_TIMES` にずらして走らせた。落ちた。失敗の文は次の 4 行で、どの名前がどこに無いかが分かる。

```text
試行の誤りの理由: crates/runtime/src/error.rs: 期待する理由の名前 `BAD_TIMES` が `mod reason` の `pub const` に無い
試行の誤りの理由: docs/spec/rust/10-errors-and-exit-codes.md: 状態の文の表で理由の名前を含む行が 2 行、期待は 3 個(NO_ATTEMPT・BAD_TIMES・UNFINISHED_ATTEMPT)
試行の誤りの理由: docs/spec/rust/10-errors-and-exit-codes.md: 期待する理由の名前 `BAD_TIMES` が仕様書に無い
試行の誤りの理由: docs/spec/rust/12-rebuild-guide.md: 期待する理由の名前 `BAD_TIMES` が仕様書に無い
```

同じ道具で `BAD_TIME` に書き戻し、12 個すべてが通ることを確かめた。

## Step 6: 7 つの数(BR5.1〜BR5.3)

- テストを 7 つ足した(合わせて 19 個)。
  13. `使い方の誤りの種類の数は_仕様書と実装で一致する`
  14. `ステートの誤りの種類の数は_仕様書と実装で一致する`
  15. `変換の誤りの種類の数は_仕様書と実装で一致する`
  16. `command_の誤りの種類の数は_仕様書と実装で一致する`
  17. `ファイルの作成の誤りの種類の数は_仕様書と実装で一致する`
  18. `定義との食い違いの種類の数は_仕様書と実装で一致する`
  19. `コマンドの数は_仕様書と実装で一致する`
- 足した補助: 決まった場所の取り方 `Place`(`After`・`Before`・`TableAfter`・`AfterWithTable`)と、それをすべて必ず見る `check_places`、全体の探しの手がかり `ERROR_GROUP_CLUES` と `search_error_group`(今ある `bound_numbers`・`has_version_note` を使う)、`ALL` の N を読む `command_kind_all_len`。実装の値は、どれも今の `enum_variants` で数える。
- `cargo test -p conductor-cli --test spec_numbers --locked`: 19 個すべて通った。
- `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`: 通った。

### 仕様書のずれ

- 注記の無いずれ(実装と違う今の数)は見つからなかった。仕様書の直しのコミットは無い。

### 効くことの確かめ(B-1。6.4 の 3 つ)

1 つずつ、ファイルの道具でずらしてテストを走らせ、同じ道具で書き戻した。

| # | ずらしたこと | 落ちたテスト | 失敗の文 |
|---|---|---|---|
| 1 | R10:222 の「`UsageErrorKind`(8 種)」を 9 種に | `使い方の誤りの種類の数は_仕様書と実装で一致する` | 決まった場所: `` 使い方の誤りの種類: docs/spec/rust/10-errors-and-exit-codes.md:222: 仕様書は 9、実装は 8(「\| `UsageErrorKind`(9 種) \| `UnknownComman…」) ``。全体の探しも同じ行で `仕様書は 9 種、実装は 8 種` |
| 2 | R04:107 の「8 コマンド」を 9 に | `コマンドの数は_仕様書と実装で一致する` | `コマンドの数: docs/spec/rust/04-cli.md:107: 仕様書は 9、実装は 8(「5. 先頭の位置引数が 9 コマンド(v0.8.0 以前は 6 コマンド)のいず…」)` |
| 3 | L06 の作成の誤りの表の `isDirectory` の行を消す | `ファイルの作成の誤りの種類の数は_仕様書と実装で一致する` | `` ファイルの作成の誤りの種類: docs/spec/language-agnostic/06-state-file.md:616: 仕様書は 4、実装は 5(「ファイルの作成の入力: パス、内容(バイト列)、`force`(真偽)。出力: …」) `` |

- どの回も、落ちたのはずらした数のテスト 1 つだけで、残りの 18 個は通った。
- 2 は、同じ行に版の注記(`v0.8.0 以前`)がある今の数を、決まった場所で見られることの確かめでもある(BR5.2)。
- 書き戻した後に `git diff --stat docs/` が空であることを確かめた。書き戻した後の `spec_numbers` は 19 個すべて通った。

## Step 7: `--help` の全文(BR6.1、BR6.2)

- `crates/cli/src/tests/docs.rs` に、仕様書を読む `spec_output_doc(dir)`(`CARGO_MANIFEST_DIR/../../docs/spec/<dir>/08-output-and-i18n.md`。`\r\n` を `\n` に)と、`\n## 8. ` の後ろに限って今ある `block_after_heading` で `### 8.1 `・`### 8.2 ` の最初の `text` のブロックを取る `help_block` を足した。
- テスト `仕様書の_help_の全文は_usage_と一致する` は、R08・L08 の 4 つのブロックを `USAGE.en`・`USAGE.ja` と `assert_eq!` で比べる。落ちたときの文には、文書と見出しと言語を入れる。
- `cargo test -p conductor-cli --lib --locked -- tests::docs`: 23 個すべて通った。

### 効くことの確かめ(B-2)

- R08 の 8.1 の全文の 2 行目の `conductor run` を、ファイルの道具で `conductor rum` にずらして走らせた。落ちた。失敗の文は `assertion `left == right` failed: docs/spec/rust/08-output-and-i18n.md の ### 8.1 (英語)の全文が USAGE と違う` と、全文の左右。
- 同じ道具で書き戻した。その後、失敗の文の見出しの末尾の空白を除き、「`### 8.1`」の形で出すように直した(確かめの行は変えていない)。書き戻した後に `git diff --stat docs/` が空であることと、23 個すべてが通ることを確かめた。

## Step 7 の後の全体

- `cargo test --workspace --locked`: すべて通った。90 のテストの集まりで、1,457 個が通り、1 個が無視、失敗は 0。Step 1 の 1,449 個に、`spec_numbers` の 7 個と `docs.rs` の 1 個が加わった。
- `#[test]` の行の数: 1,480(1,472 + 8)。team.md の数え直しは Step 10 で行う。
- `cargo test -p conductor-cli --test nfr_source --locked`: 6 個すべて通った。
- `git diff --stat -- crates docs`(作業ツリー): 空。d7849d8 からの差分は、`crates/cli/src/tests/docs.rs`、`crates/cli/tests/spec_numbers.rs`、`crates/runtime/src/bin/conductor-test-helper.rs`、`crates/runtime/src/state/reader.rs`(`mod tests` の中と、移した元の 6 行の削除)、`crates/runtime/tests/runner_log.rs` の 5 ファイルだけ。仕様書(`docs/`)、本番のコード、`Cargo.toml`・`Cargo.lock` は変えていない。

## Step 8: 5 回続けての計測(FR1.4、BR1.5、R-01)

e89ec1c の時点(作業ツリーの `crates`・`docs` に差分なし)で、次のコマンドを 5 回続けて、1 回ずつ走らせた。

```bash
cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only
```

| 回 | 結果 | テスト(通った・失敗・無視) | 行カバレッジ | 領域 | 関数 |
|---|---|---|---|---|---|
| 1 | 通った | 1,457・0・1 | 98.25%(11,029 行のうち 193 行が未通過) | 97.95% | 98.33% |
| 2 | 通った | 1,457・0・1 | 98.25% | 97.95% | 98.33% |
| 3 | 通った | 1,457・0・1 | 98.25% | 97.95% | 98.33% |
| 4 | 通った | 1,457・0・1 | 98.25% | 97.95% | 98.33% |
| 5 | 通った | 1,457・0・1 | 98.25% | 97.95% | 98.33% |

- どの回も、86 のテストの集まり(`llvm-cov` は文書のテストを走らせないので、`cargo test` の 90 より 4 少ない)がすべて通った。`runner_log` は毎回 8 個すべて通った。
- 1 度も落ちなかったので、Build and Test の失敗の手順には入っていない。行カバレッジは v0.10.4 の 98.25% と同じで、下限の 80% を大きく上回る。

## Step 9: team.md の決まり(FR2、FR3、BR2.1、BR3.1)

- 付録 B の #1・#2 の「今の文の一部」は、どちらも見つかった(#1 は 33 行目の「- 流れのテストは偽の 」で始まる行、#2 は 60 行目の「- 設定ファイル(`rustfmt.toml`、`clippy.toml`)は無く、既定を使う。lint の抑止(`#[allow]`)は 」で始まる行)。
- #1: Testing Posture の「流れのテストは偽の…」の行の後に、計画の付録 B の文を一字一句そのまま 1 行足した(単体テストの置き場所)。
- #2: Code Style の「設定ファイル…」の行を、付録 B の文に一字一句そのまま置き換えた(本番のコードの `#[allow]` と、統合テストの補助の共通モジュール 6 つの `#![allow(dead_code)]` の書き分け)。
- `git diff aidlc/spaces/default/memory/team.md` で、差分がこの 2 か所(1 行の追加と 1 行の置き換え。2 行足し、1 行消し)だけであることを確かめてからコミットした(5ef91f3)。

## Step 10: team.md のテストの数(FR7.2、BR7.2、付録 B の #3)

版を上げる前(2d0561b の前、5ef91f3 の時点)に、`functional-spec.md` の 8 章の 3 つを数え直した。

| 数 | 数え方 | 前の記述 | 数え直した値 |
|---|---|---|---|
| 統合テストのファイル | 各クレートの `tests/` の直下の `.rs`(`find crates/<crate>/tests -maxdepth 1 -name '*.rs'`) | core 36、runtime 16、cli 27、converter 2 | core 36、runtime 16、cli 27、converter 2(変わらない) |
| `src/tests/` のファイル | `mod.rs` と補助を含むすべての `.rs` | cli 12、converter 4 | cli 12、converter 4(変わらない) |
| `#[test]` | `grep -rE '^\s*#\[test\]' crates --include='*.rs'` の行の数 | 1,472 | 1,480 |

- `#[test]` の 8 の増えは、`spec_numbers.rs` の 7 つ(12 → 19)と `docs.rs` の 1 つ(22 → 23)。設計の 8 章の見込み(統合テストのファイルは増えない)のとおり。
- 「テストの種類:」の行の `1,472` を `1,480` にだけ直した。ほかの語と数え方の書き方は変えていない。

## Step 11: 版を 0.10.5 にする(FR7.1、BR7.1)

- `git show --stat 3852f7a` の 22 ファイル・37 行と同じ範囲の `0.10.4` を `0.10.5` にした(f773a91。22 ファイル、37 行の追加と 37 行の削除で、3852f7a と同じ形)。
  - `Cargo.lock` は、4 つのクレート(`conductor-cli`・`conductor-converter`・`conductor-core`・`conductor-runtime`)の `version` の行だけ。
  - `crates/cli/tests/binary_basic.rs` の `--version` の期待(`conductor 0.10.5\n`)。
  - 4 つのクレートの `Cargo.toml` と、仕様書の 16 ファイル(R 6・L 10)の版の行。
- R12:76 の「v0.10.4 で、`args.rs` は `args/` に…分けた」は、来歴の記述で 3852f7a の範囲の外なので変えていない。
- 4 つの検査:
  - `cargo build --locked`: 通った。
  - `cargo test --workspace --locked`: すべて通った。90 のテストの集まりで、1,457 個が通り、1 個が無視、失敗は 0。
  - `cargo fmt --all -- --check`: 通った(出力なし)。
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`: 通った。

## Step 12: まとめ

### 変えたファイル(d7849d8 からの全体)

| ファイル | 変えたこと | ステップ |
|---|---|---|
| `crates/runtime/src/bin/conductor-test-helper.rs` | `--await-log <path>` を足した(テスト専用の補助。配布しない) | Step 2 |
| `crates/runtime/tests/runner_log.rs` | `br4_1`・`br3_1`・`br4_2` の command を `--await-log` つきに。補助の関数 2 つ | Step 3 |
| `crates/runtime/src/state/reader.rs` | `#[cfg(test)] fn parse_state` を `mod tests` の中に移した | Step 4 |
| `crates/cli/tests/spec_numbers.rs` | 試行の理由を `ATTEMPT_REASONS` で突き合わせる形に。7 つの数のテストを足した | Step 5、6 |
| `crates/cli/src/tests/docs.rs` | `仕様書の_help_の全文は_usage_と一致する` を足した | Step 7 |
| `aidlc/spaces/default/memory/team.md` | 付録 B の #1・#2・#3 | Step 9、10 |
| 版の 22 ファイル(`Cargo.lock`、4 つの `Cargo.toml`、`binary_basic.rs`、仕様書の 16 ファイル) | `0.10.4` → `0.10.5` | Step 11 |

- 本番のコード(`crates/*/src/` のうち、テスト専用の補助のバイナリと `src/tests/` を除く)で変えたのは、`reader.rs` の `mod tests` の中(移した関数)と、版だけ(NFR1、BR8.1)。テストのための口(`pub`・引数・環境変数・`cfg`)は足していない(NFR2)。依存は足していない(`Cargo.lock` の差分は 4 つの版の行だけ。NFR4)。
- 仕様書(`docs/`)の差分は、版の行だけ。

### テストの数

| 時点 | `cargo test --workspace --locked` | `#[test]` の行の数 |
|---|---|---|
| Step 1(変更の前) | 90 の集まり、1,449 個が通り、1 個が無視 | 1,472 |
| Step 11(版の後) | 90 の集まり、1,457 個が通り、1 個が無視、失敗 0 | 1,480 |

- 増えた 8 個は、`spec_numbers` の 7 個と、`docs.rs` の 1 個。`runner_log` の 3 個は直しただけで、数は変わらない。

### 付録 A・効くことの確かめ・5 回の計測・R-02

- 付録 A の表は、下の「付録 A: 7 つの数の表」。
- 効くことの確かめは、Step 5(A-4)、Step 6(B-1 の 3 つ)、Step 7(B-2)の各節。どれも落ち、書き戻した後は通った。
- 5 回の計測は、Step 8 の節(5 回とも通り、行カバレッジ 98.25%)。
- R-02 の注意は、下の「R-02 の注意」の節。

### traceability

- `traceability.json` を書いた。形は v0.10.4 と同じで、`upstream_ids` は FR1.1〜FR7.2(17)、NFR1〜NFR6(6)、BR1.1〜BR8.2(18)の 41。`target` はファイルのパス。
- `aidlc engine sensor-traceability --stage code-generation --output-path <record>/construction/code-generation/traceability.json`: `pass: true`、ずれ 0(`gaps`・`orphans`・`invalid_targets` などすべて空)。

## 付録 A: 7 つの数の表(Step 6 で確かめた結果)

テストの中の決まった場所と手がかりは、この表と同じです。

### A.1 実装の値と決まった場所

| # | 数(実装の値) | 実装の値の取り出し | 決まった場所(取り方) |
|---|---|---|---|
| 13 | 使い方の誤りの種類(8) | `crates/cli/src/types.rs` の `pub enum UsageErrorKind {` の変種 | R10:222「`` `UsageErrorKind`(8 種) ``」(語)。R08:111 の見出し「### 4.2 使い方の誤り」の後の表 115-122(行)。L10:232「8 種: `UnknownCommand`」(語)。L08:113 の同じ見出しの後の表 117-124(行) |
| 14 | ステートの誤りの種類(6) | `crates/runtime/src/error.rs` の `pub enum StateErrorKind {` の変種 | R10:139「`` `StateErrorKind`(6 種) ``」(語)。R08:187「### 4.5 ステートの誤り」の後の表 193-198(行)。L10:156「ステートの誤り(終了コード 65): 6 種。」(語)。L08:193 の同じ見出しの後の表 199-204(行) |
| 15 | 変換の誤りの種類(6) | `crates/converter/src/error.rs` の `pub enum ConversionErrorKind {` の変種 | R10:181「`` `ConversionErrorKind`(6 種) ``」(語)。R02:157「`` `ConversionErrorKind`(6 種) ``」(語。同じ行に版の注記 `v0.9.7 までは`)。R09:303・L09:400「種類(6 種):」(語)と、その後の表 307-312・404-409(行)。L10:194「6 種: `fileMissing`」(語)。R08:250・L08:263「### 4.8 変換の誤り」の後の表 256-261・269-274(行。下の調整) |
| 16 | `command` の誤りの種類(2) | `crates/runtime/src/error.rs` の `pub enum CommandErrorKind {` の変種 | R10:137「`` `CommandErrorKind`(2 種) ``」(語)。L10:154「`command` の誤り(終了コード 64): 2 種。」(語)。R08:178・L08:182「### 4.4 `command` の誤り」の後の表 184-185・188-189(行) |
| 17 | ファイルの作成の誤りの種類(5) | `crates/runtime/src/file_create.rs` の `pub enum CreateError {` の変種 | R10:142「`` `CreateError`(5 種。 ``」(語)。L10:150「ファイルの作成の誤り(v0.9.0 以降)**: 5 種。」(語)。L06:616「(下の 5 種)」(語)と、その後の表 620-624(行)。R08・L08 の 4.13 の表は、成功の行が混ざるので数えない |
| 18 | 定義との食い違いの種類(3) | `crates/core/src/consistency.rs` の `pub enum MismatchKind {` の変種 | R10:141「`` `MismatchKind`(3 種) ``」(語)。L10:158「定義との食い違い(終了コード 65): 3 種。」(語) |
| 19 | コマンド(8) | `crates/cli/src/types.rs` の `pub enum CommandKind {` の変種。`pub const ALL: [CommandKind; N]` の N と同じこと | R04:10・L04:8「サブコマンドは 8 つだけ」(語)。R04:107・L04:125「8 コマンド(」(語。数の前の空白と、後ろの「コマンド(」で取る)。どれも同じ行に版の注記(`v0.8.0 以前`)がある。R12:254・L12:280「サブコマンドは 8 つ。」(語) |

取り方の「語」は、決まった語のすぐ後ろ(`After`)か、決まった単位のすぐ前(`Before`)の数を読む。「行」は、見出しや文の後ろの最初の表の本体の行の数を数える(今ある `table_rows_after`)。決まった場所が 1 つも無いとき、数が取れないとき、数が違うときに落ちる。

設計の 6.2 からの調整:

- #15: 設計の 6.2 に無い R08:250・L08:263 の「### 4.8 変換の誤り」の後の表(6 行)を、決まった場所に足した。#13・#14・#16 と同じく 08 章の表を見るため。今の仕様書で 6 行あり、通る。

### A.2 全体の探し: 手がかりと数の並び

全体の探しは、R と L のすべての `.md` の行が対象です。版の注記(`v0.N.N まで`・`v0.N.N 以前`・`の時点`)のある行は、行ごと除きます。数の取り出しは v0.10.3 の #1・#2 と同じ `bound_numbers`(単位は「種」)です。数が語のすぐ前で「N 種の<語>」なら、その数。そうでなければ、語より後ろで最も近い「N 種」。ただし、間に別の数の手がかりの語があるとき、または語の終わりから 48 文字より遠いときは結び付けない。

| # | 手がかりの語 | 当たる行 |
|---|---|---|
| 13 | `UsageErrorKind`、「使い方の誤り」 | R02:184、R10:222、L11:784(「8 種類」。単位の「種」で取れる) |
| 14 | `StateErrorKind`、「ステートの誤り」 | R10:139、L10:156 |
| 15 | `ConversionErrorKind`、「変換の誤り」 | R10:181 |
| 16 | `CommandErrorKind`、「`` `command` の誤り ``」 | R10:137、L10:154 |
| 17 | `CreateError`、「ファイルの作成の誤り」 | R10:142、L10:150 |
| 18 | `MismatchKind`、「食い違い」 | R10:141、L10:158 |
| 19 | 無し(決まった場所だけ) | — |

- どの数も、全体の探しで 1 件以上当たる(当たらなければ落ちる)。全体の探しを持たないのは #19 だけ。理由は、「N コマンド」の書き方が別の数(L11:767 の AC-331 の「4 コマンド」、版の注記の「6 コマンド」)と混ざるため(設計の 6.3)。
- 設計の 6.3 からの調整: #16 の手がかりに、日本語の名前「`` `command` の誤り ``」を足した(設計の 6.3 の日本語の名前の並びには無いが、L10:154 の今の数を全体の探しでも見るため)。R10:12・L10:12 の「`command` の誤り」は、後ろの最も近い「N 種」(`.env` の誤りの 14 種)が 48 文字より遠いので結び付かない。
- 違う数を逃がす調整はしていない。

### A.3 版の注記で除く行(注記が実際にある行だけ)

| 行 | 中身 | 注記 | 扱い |
|---|---|---|---|
| R02:157 | `` `ConversionErrorKind`(6 種) ``(同じ行に「v0.9.7 までは `String`」) | `v0.9.7 まで` | 全体の探しでは行ごと除く。決まった場所(#15)で今の 6 を見る(BR5.2) |
| R04:10・L04:8 | 「サブコマンドは 8 つだけ … v0.8.0 以前は 6 つ」 | `v0.8.0 以前` | #19 は全体の探しを持たない。決まった場所で今の 8 を見る(BR5.2) |
| R04:107・L04:125 | 「8 コマンド(v0.8.0 以前は 6 コマンド)」 | `v0.8.0 以前` | 同上。「N コマンド(」の形で最初の数(今の 8)だけを読み、注記の中の「6 コマンド)」は読まない |

### A.4 全体の探しの対象外の行(注記も手がかりの語も無いか、結び付かない行)

| 行 | 中身 | 扱い |
|---|---|---|
| L10:194 | 「6 種: `fileMissing`, …」 | 行に手がかりの語が無い(見出し「### 7.3 変換の誤り」は別の行)。決まった場所(#15)で見る |
| L10:232 | 「8 種: `UnknownCommand`, …」 | 同じく、決まった場所(#13)で見る |
| R10:12・L10:12 | 終了コード 64 の行の「`command` の誤り(引用符が閉じていない・空)」 | 後ろの「14 種」(`.env` の誤り)が 48 文字より遠いので、#16 に結び付かない。14 は v0.10.3 の #2 の全体の探しで見る |
| R01:82・L01:85 | 「シグナルは UNIX 系が 4 種」 | 手がかりの語を含まない別の数 |
| L02:16 | 「OS のシグナル(UNIX 系: 4 種、…)」 | 同上 |
| R10:224 | 「`SignalError`(1 種)」 | 同上(L10 には、この行に当たる識別子の行は無い) |
| L11:767 | AC-331 の「4 コマンド」(`--run-id` の使えるコマンドの数) | #19 は全体の探しを持たないので当たらない |
| R08:364・L08:382 の 4.13 の表 | `init` のメッセージ(誤り 5 つと成功の行が混ざる) | 表の行の数では数えない(設計の 6.2) |
| R06:325-330・L06:418-423 | ステートの誤りの表(6 行、識別子は小文字始まり) | 設計の 6.2 の決まった場所に無い。数は今の値と一致することを目で確かめた |
| R08:219・L08:229 の 4.6 の表 | 定義との食い違い(`MISMATCH` の行と 3 行) | 設計の 6.2 の決まった場所に無い(表の行の数が種類の数と一致しない)。3 行の種類は今の値と一致することを目で確かめた |

## R-02 の注意(Windows でのファイルの大きさ)

- `--await-log` は、`std::fs::metadata(path)` でログのファイルの大きさを読む。Windows では、別のプロセスが書いている最中のファイルについて、ディレクトリの項目の大きさの更新が遅れ、`metadata` の大きさが追い付かないことがありうる。そのとき、CI の windows で `--await-log` が 10 秒の上限に当たり、終了コード 98 で `runner_log` の `br4_1`・`br3_1`・`br4_2` が落ちる。
- 落ちたときは、Build and Test の失敗の手順に入る。直し方は、補助の `await_log` で、ファイルを開いて `seek(SeekFrom::End(0))` で大きさを読む形に変えること(開いたハンドルから読むので、ディレクトリの項目の更新を待たない)。本番のコードは変えない。
- `--await-log` が保つのは、子が終わる時点でログの中身がそろっていることだけ。子が終わった後の 2 秒(`DRAIN_LIMIT`)の中で写すスレッドが EOF を読むことまでは保てない。そこは Step 8 の 5 回の計測で見る。

## 残した事項

- R-02: Windows で `metadata` の大きさが追い付かず、`--await-log` が上限に当たるかは、CI の windows で初めて分かる。Build and Test で CI の `test`(windows)と `coverage` を確かめる。当たったら、上の「R-02 の注意」の直し方に従う。
- 5 回の計測は、ローカルの macOS だけで行った。CI(ubuntu、macos、windows、`msrv-test`、`coverage`)は、Build and Test で確かめる(functional-spec の 2.3 の 3)。
- タグ `v0.10.5` とリリースの下書きは、この段階では作っていない。
- コード生成のレビューの R-01(人の承認の上で残す): `spec_numbers.rs` の `ATTEMPT_REASONS` は固定の並び。実装に試行の理由を足しても、並びを直さない限りテストは落ちない。理由を足すときは、この並びと仕様書(R10・R12・L12)を一緒に直す。
- この段階で直すべき問題は残っていない。
