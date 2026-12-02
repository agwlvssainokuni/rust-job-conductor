# ビルドの手順: v0.10.6

出典: `construction/code-generation/unit-test-instructions.md`、`code-summary.md`、team.md、project.md。

## 前提

- Rust は stable を使う。最小の版(MSRV)は 1.100 で、CI の `msrv-test` で確かめる。
- `cargo-llvm-cov` は、カバレッジを測るときだけ要る。
- 新しい依存は無い。`Cargo.lock` の package は 46 で、v0.10.5 と同じ。

## ビルドと確かめ

コマンドは 1 つずつ走らせる。

```bash
cargo build --locked
```

```bash
cargo test --workspace --locked
```

```bash
cargo fmt --all -- --check
```

```bash
cargo clippy --workspace --all-targets --locked -- -D warnings
```

```bash
cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only
```

## この版で足したテストの仕組み

- cli のテスト用の補助 `conductor-cli-test-helper` に、`--await-log <dir> <stem>` を足した。
  - モード `say` と `flood` で使う。`--out` と一緒に渡したときは待たない。
  - 試行の番号は、環境変数 `CONDUCTOR_ATTEMPT` から読む。1 以上の整数でなければ、すぐ終了コード 98 で終わる。
  - `<dir>` の中で `<stem>.<16 文字の時刻>.<試行の番号>.log` に当たる名前がちょうど 1 つあり、その大きさが書いたバイト数以上になるまで待つ。10 ミリ秒ごとに見る。
  - 待つのは最大 10 秒。超えたら、何を待っていたかを標準エラーに書き、終了コード 98 で終わる。
  - この補助は配布しない。カバレッジの対象からも除く。
- `crates/cli/tests/bin_support/mod.rs` に `helper_command_await(dir, stem, rest)` を足した。`binary_log.rs` の 5 つ(`fr5_2`、`fr5_3`、`fr5_5`、`nfr1_3`、`nfr1_9`)がこれを使う。
- `crates/cli/tests/flow_pipeline.rs` に、判定の順(完了を合図より先に判定する)を守るテストを 1 つ足した。

## よくある失敗

- `binary_log` のテストが終了コード 98 で落ちたら、補助の待ちが上限に当たっている。標準エラーの文に、待っていたバイト数、見つけたバイト数、当たったファイルの数が出る。
  - 当たったファイルが 0 なら、テストが渡した `<dir>` か `<stem>` が、cli が作るログの名前と合っていない。
  - 当たったファイルが 2 以上なら、同じ stem のジョブが同じ試行の番号で 2 回走っている。テストの定義を分ける(`fr5_5` と同じやり方)。
- 3 つの関数(`run_job_with_retry`、`Walker::deliver`、`run_pipeline`)を直すときは、`functional-spec.md` の 4.2〜4.4 の「変えない順」を守る。`run_pipeline` の判定の順を入れ替えると、`flow_pipeline.rs` の `最後のジョブの後に合図が立っても_完了を先に判定して_0` が 143 で落ちる。
