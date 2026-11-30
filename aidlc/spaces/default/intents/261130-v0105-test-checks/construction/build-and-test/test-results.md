# テストの結果: v0.10.5

出典: `construction/code-generation/code-summary.md`、`unit-test-instructions.md`、`build-instructions.md`。

## ビルドと品質の検査(手元の macOS、58b0f7e の時点)

| 検査 | 結果 |
|---|---|
| `cargo build --locked` | 成功。`conductor --version` は `conductor 0.10.5` |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `Cargo.lock` の package | 46(v0.10.4 と同じ) |

## テスト

| 項目 | 結果 |
|---|---|
| `cargo test --workspace --locked` | 1,457 passed、0 failed、1 ignored(始める前は 1,449) |
| `#[test]` の数 | 1,480(始める前は 1,472。`spec_numbers` で 7、`docs.rs` で 1 増えた) |
| `spec_numbers` | 19 passed |
| `tests::docs` | 23 passed |
| `runner_log` | 8 passed(コード生成の後に、手元でもう一度走らせて確かめた) |
| runtime の `nfr_source` | 5 passed(`reader.rs` の 191〜391 行も、検査の対象に戻った) |

## 効くことの確かめ(コード生成の記録)

5 通りずらし、どれもテストが落ちることを確かめた。ずらした箇所は元に戻した。

- A-4: 名前を 1 つ変えた
- B-1: R10 を 9 種にした。R04 を 9 コマンドにした。L06 の表の行を 1 つ消した
- B-2: 仕様書の全文を 1 文字変えた

`--await-log` の上限も、手で確かめた。約 10 秒で終了コード 98 になり、何を待っていたかが文に出た。

## 直ったことの確かめ(A-1、Q2 A)

- ワークスペース全体のカバレッジの計測を、5 回続けて走らせた(e89ec1c の時点)。
- 5 回とも通った。行カバレッジは毎回 98.25%(11,029 行のうち 193 行が未通過)。
- `runner_log` は、毎回 8 個すべてが通った。

## CI

- まだ走っていない(push の前)。結果は、走った後にここに書き足す。
