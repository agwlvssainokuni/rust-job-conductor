# 単体テストの手順: v0.10.5 のテストと検査の整理

## テストの仕組み

- テストは Rust の標準の `cargo test` で走らせる。新しい道具や依存は足さない。
- 足すテスト:
  - `crates/cli/tests/spec_numbers.rs` に、7 つの数のテスト(B-1)
  - `crates/cli/src/tests/docs.rs` に、`--help` の全文のテスト 1 つ(B-2)
- 直すテスト:
  - `crates/runtime/tests/runner_log.rs` の 3 つ(A-1)
  - `spec_numbers.rs` の試行の理由(A-4)

  どれも、テストの名前と確かめる性質は変えない。
- テスト用の補助: `crates/runtime/src/bin/conductor-test-helper.rs` に `--await-log` を足す。この補助は配布しない。カバレッジからも除く。

## この作業のテストの走らせ方

コマンドは 1 つずつ走らせる。後ろに別の手順を付けない。

補助と `runner_log`(Step 2、3):

```bash
cargo build -p conductor-runtime --bins --locked
```

```bash
cargo test -p conductor-runtime --test runner_log --locked
```

`parse_state` の移し(Step 4):

```bash
cargo test -p conductor-runtime --lib --locked
```

```bash
cargo test -p conductor-runtime --test nfr_source --locked
```

`spec_numbers`(Step 5、6):

```bash
cargo test -p conductor-cli --test spec_numbers --locked
```

`--help` の全文(Step 7):

```bash
cargo test -p conductor-cli --lib --locked -- tests::docs
```

全体(Step 1、6、11):

```bash
cargo test --workspace --locked
```

```bash
cargo fmt --all -- --check
```

```bash
cargo clippy --workspace --all-targets --locked -- -D warnings
```

直ったことの確かめ(Step 8)。このコマンドを 5 回続けて走らせる:

```bash
cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only
```

## 期待するカバレッジ

- 行カバレッジは 80% を下限とし、プロジェクト全体で測る。
- 本番のコードは変えないので、v0.10.4 の 98.25% から大きくは変わらない見込み。
- 下限は下げない。

## 効くことの確かめ

次のものを一時的にずらし、テストが落ちることを確かめる。ずらした変更は、ファイルの道具で元に書き戻す。`git checkout`、`git restore`、`git stash` は使わない。

| 対象 | 何をずらすか | ずらす数 |
|---|---|---|
| A-4 | 名前の並びの 1 つ | 1 通り |
| B-1 | `functional-spec.md` の 6.4 の 3 つ | 3 通り |
| B-2 | 仕様書の全文の 1 文字 | 1 通り |

書き戻した後、`git diff --stat` に仕様書とテストの差分が残っていないことを確かめる。

## 偽物と差し替え

- 新しいものは無い。

## テストのデータ

- 新しいものは無い。読むのはリポジトリにある本物の仕様書とソース。
