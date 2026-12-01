# 単体テストの手順: v0.10.6 のログのテストの安定化と長い関数の分割

## テストの仕組み

- テストは Rust の標準の `cargo test` で走らせる。新しい道具や依存は足さない。
- 足すテスト: `crates/cli/tests/flow_pipeline.rs` に 1 つ(`最後のジョブの後に合図が立っても_完了を先に判定して_0`)。
- 直すテスト: `crates/cli/tests/binary_log.rs` の `fr5_2`、`fr5_3`、`fr5_5`、`nfr1_3`、`nfr1_9`。テストの名前と確かめの行は変えない。
- テスト用の補助: `crates/cli/src/bin/conductor-cli-test-helper.rs` に `--await-log <dir> <stem>` を足す。`crates/cli/tests/bin_support/mod.rs` に `helper_command_await` を足す。補助は配布しない。カバレッジからも除く。
- 3 つの関数の分けは動きを変えないので、既存のテスト(`functional-spec.md` の 4.6 の表)がそのまま確かめになる。

## この作業のテストの走らせ方

コマンドは 1 つずつ走らせる。後ろに別の手順を付けない。

補助と `binary_log`(Step 2、3):

```bash
cargo build -p conductor-cli --bins --locked
```

```bash
cargo test -p conductor-cli --test binary_log --locked
```

仕様書(Step 4):

```bash
cargo test -p conductor-cli --lib --locked -- tests::docs
```

```bash
cargo test -p conductor-cli --test spec_numbers --locked
```

判定の順のテストと `run_pipeline`(Step 5、8):

```bash
cargo test -p conductor-cli --test flow_pipeline --locked
```

`run_job_with_retry`(Step 6):

```bash
cargo test -p conductor-cli --test flow_retry --locked
```

```bash
cargo test -p conductor-cli --test flow_run --locked
```

`deliver`(Step 7):

```bash
cargo test -p conductor-converter --locked
```

全体(Step 1、6〜9、11):

```bash
cargo test --workspace --locked
```

```bash
cargo fmt --all -- --check
```

```bash
cargo clippy --workspace --all-targets --locked -- -D warnings
```

直ったことの確かめ(Step 9)。このコマンドを 3 回続けて走らせる:

```bash
cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only
```

## 手での確かめ(Step 2。R-05)

1. `cargo build -p conductor-cli --bins --locked` で補助を作る。
2. 次を実行する。プロジェクトの中の、無いディレクトリの名前を渡す。

   ```bash
   CONDUCTOR_ATTEMPT=1 target/debug/conductor-cli-test-helper --await-log no-such-dir x say hi ''
   ```

   約 10 秒後に、終了コード 98 で終わり、標準エラーに `conductor-cli-test-helper: await-log:` で始まる 1 行が出れば合格。
3. 同じ command を `CONDUCTOR_ATTEMPT` なしで実行する。待たずに、98 と 1 行が出れば合格。
4. 結果(command、終了コード、標準エラーの行、かかった秒数)を `code-summary.md` に書く。

## 期待するカバレッジ

- 行カバレッジは 80% を下限とし、プロジェクト全体で測る。
- 本番の動きは変えず、補助はカバレッジから除くので、v0.10.5 の 98.25% から大きくは変わらない見込み。
- 下限は下げない。

## 効くことの確かめ

| 対象 | 何をずらすか | 期待 |
|---|---|---|
| 足すテスト(Step 5) | `pipeline.rs` の `Run` の腕で、完了の判定と合図の判定の順を入れ替える | 足したテストが 143 で落ちる |

ずらした変更は、ファイルの道具で元に書き戻す。`git checkout`、`git restore`、`git stash` は使わない。書き戻した後、`git diff --stat crates/cli/src` が空であることを確かめる。

## 偽物と差し替え

- 新しいものは無い。足すテストは、既存の `Harness` と `after_job` を使う。

## テストのデータ

- 新しいものは無い。
