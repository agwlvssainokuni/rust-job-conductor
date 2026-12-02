# テストの結果: v0.10.6

出典: `construction/code-generation/code-summary.md`、`unit-test-instructions.md`、`build-instructions.md`。

## ビルドと品質の検査(手元の macOS、4af88afc の時点)

| 検査 | 結果 |
|---|---|
| `cargo build --locked` | 成功。`conductor --version` は `conductor 0.10.6` |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `Cargo.lock` の package | 46(v0.10.5 と同じ) |

## テスト

| 項目 | 結果 |
|---|---|
| `cargo test --workspace --locked` | 1,458 passed、0 failed、1 ignored(始める前は 1,457) |
| `#[test]` の数 | 1,481(始める前は 1,480。`flow_pipeline` で 1 増えた) |
| `binary_log` | 9 passed |
| `flow_pipeline` | 42 passed |
| `flow_retry` | 33 passed |
| `flow_run` | 68 passed |
| converter | すべて passed |
| `tests::docs` | 23 passed |
| `spec_numbers` | 19 passed |

## 効くことの確かめ(コード生成の記録)

- `run_pipeline` の `Run` の腕で、完了の判定を合図の判定の後ろへ移すと、足したテストが 143 で落ちた(ほかの 41 は通った)。元に戻し、`git diff --stat crates/cli/src` が空であることを確かめた。
- `--await-log` の上限を手で確かめた。
  - 無いディレクトリを渡すと、約 10.3 秒で終了コード 98 になり、何を待っていたかが文に出た。
  - `CONDUCTOR_ATTEMPT` が無いと、待たずに 98 になった。

## 3 つの関数の本体の行数

| 関数 | 前 | 後 | 上限 |
|---|---|---|---|
| `run_job_with_retry` | 114 | 50 | 60 |
| `Walker::deliver` | 109 | 25 | 25 |
| `run_pipeline` | 99 | 37 | 45 |

出した関数の引数はどれも 7 個以下で、`#[allow]` は足していない。

## 直ったことの確かめ(FR2.5)

- ワークスペース全体のカバレッジの計測を、3 回続けて走らせた。
- 3 回とも通った。行カバレッジは毎回 98.26%(11,119 行のうち 193 行が未通過)、領域 97.96%、関数 98.35%。

## CI 46923101522(コミット 4af88afc)

- 12 のジョブがすべて成功した。
  - `lint`、`docs-check`、`coverage`、`msrv-test`
  - `test`(ubuntu-24.04、macos-latest、windows-2022)
  - `build-check`(ubuntu-24.04、windows-2022)
  - `startup-bench`(ubuntu-24.04、macos-latest、windows-2022)
- windows の `test` で、`binary_log` の `--await-log` は上限に当たらなかった(NFR5)。

## Target Verification Matrix の最終の判定

- すべて Met(`build-and-test-summary.md`)。
