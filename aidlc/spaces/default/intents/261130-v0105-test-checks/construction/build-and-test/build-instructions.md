# ビルドの手順: v0.10.5

出典: `construction/code-generation/unit-test-instructions.md`、`code-summary.md`、team.md、project.md。

## 前提

- Rust は stable を使う。最小の版(MSRV)は 1.100 で、CI の `msrv-test` で確かめる。
- `cargo-llvm-cov` は、カバレッジを測るときだけ要る。
- 新しい依存は無い。`Cargo.lock` の package は 46 で、v0.10.4 と同じ。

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

- テスト用の補助 `conductor-test-helper` に、`--await-log <path>` を足した。
  - モード `streams` と `echo` で使う。
  - 標準出力と標準エラーに書いたバイト数を数え、そのバイト数がログのファイルに入るまで待ってから終わる。
  - 待つのは最大 10 秒。超えたら終了コード 98 で終わる。
  - `--out` と一緒に渡したときは待たない。
  - この補助は配布しない。カバレッジの対象からも除く。
- `crates/cli/tests/spec_numbers.rs` は、数を 19 個確かめる。v0.10.3 の 12 個に、7 つの数を足した。試行の理由は、名前で突き合わせる。
- `crates/cli/src/tests/docs.rs` の `仕様書の_help_の全文は_usage_と一致する` は、仕様書にある `--help` の全文 4 つを、`USAGE` と比べる。

## よくある失敗

- `spec_numbers` が落ちたら、まず失敗の文を見る。文には、どの数がどのファイルの何行目でずれたかが出る。
  - 実装を変えたときは、仕様書を直す。
  - 古い数を履歴として書いたときは、同じ行に版の注記(`v0.N.N まで`、`以前`、`の時点`)を付ける。
- 試行の理由を足したときは、`spec_numbers.rs` の `ATTEMPT_REASONS` と仕様書(R10、R12、L12)を一緒に直す。
- `--help` の文を変えたときは、次の 4 か所をそろえる。
  - `report/messages.rs` の `USAGE`
  - 仕様書 R08 の 8.1 と 8.2
  - 仕様書 L08 の 8.1 と 8.2
  - README の使い方の表
- Windows で `runner_log` の `br4_1`・`br3_1`・`br4_2` が、終了コード 98 で落ちることがある。原因は、`--await-log` の上限に当たったこと。直し方は、補助がファイルの大きさを読むやり方を `metadata` から `seek(SeekFrom::End(0))` に替えること(`code-summary.md` の R-02 の注意)。
