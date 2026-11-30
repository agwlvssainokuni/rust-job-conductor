# Reverse Engineering Timestamp

## Run Record

- Date: 2026-12-01
- Commit: 8098a94e0fd7aec80deac21b3465a412c66b4b08

全体の再スキャン(Full rescan、深さ Minimal)。前回(v0105-test-checks の intent、2026-12-01、`946c009`)の 9 資料をすべて置き換えた。リポジトリの根(`./`)を対象に、`946c009..8098a94` の変更(v0.10.5 の runtime の補助の `--await-log`、`runner_log.rs`、`state/reader.rs` のテスト専用の関数の移動、`spec_numbers.rs` と `docs.rs` のテストの追加、版 0.10.5 と仕様書の版の記述)を確かめ、4 クレートの本体のコードは前回の知識ベースと突き合わせた(本番の動きの変更は無い)。この intent の対象のため、`crates/cli/tests/binary_log.rs`、`crates/cli/tests/bin_support/mod.rs`、`crates/cli/src/bin/conductor-cli-test-helper.rs`、`crates/runtime/src/bin/conductor-test-helper.rs`、`crates/cli/src/step.rs`、`crates/cli/src/pipeline.rs`、`crates/converter/src/resolve.rs` を全行、`crates/runtime/src/runner.rs` の `run_with_log`〜`wait_copiers` と `crates/runtime/src/log.rs` の名前の決め方を行の単位で読み、覆うテストの名前(`flow_retry.rs`、`flow_pipeline.rs`、`flow_run.rs`、`read_resolve.rs`)を一覧にし、版の場所を `git show f773a91` と `git grep` で確かめた。テストの数は `find` と `grep` で、履歴は `git` で数えた。ほかの 5 つの言語版の仕様書はファイルの数だけ、テストの fixtures とデモのジョブのスクリプトは構成だけを見た。ビルド出力(`target/`)、無視される個人の文書(`local-docs/`)、IDE の設定(`.idea/`)、AI-DLC の導入物と作業場所は開いていない(前回の知識ベースとこの intent の記録だけを読んだ)。テスト・ビルド・プログラムは実行していない。走査の結果の引き渡しは、intent の記録 `inception/reverse-engineering/developer-scan.md`。

## Scope of Analysis

```yaml
scope_version: 1
kind: full
intent: v0106-log-tests-split
fingerprint: ef44fd67b180f5b1faa2f187a0ced09da58f90c9
analyzed:
  paths:
    - ./
  components:
    - conductor-core
    - core::types
    - core::time
    - core::error
    - core::run_id
    - core::definition
    - core::envfile
    - core::flow
    - core::consistency
    - core::graph
    - core::plan
    - conductor-runtime
    - runtime::types
    - runtime::error
    - runtime::split
    - runtime::runner
    - runtime::log
    - runtime::clock
    - runtime::wait
    - runtime::envfile
    - runtime::bounded_read
    - runtime::temp_file
    - runtime::file_create
    - runtime::state
    - runtime::platform
    - conductor-converter
    - conductor-cli
    - cli::types
    - cli::args
    - cli::ctx
    - cli::step
    - cli::flows
    - cli::run_id
    - cli::report
    - cli::deps
    - cli::platform
    - cli::exit
    - cli::panic_hook
    - test-helpers
    - repo-file-tests
    - demo
    - spec-docs
    - ci-workflows
shallow:
  paths:
    - docs/spec/csharp/
    - docs/spec/go/
    - docs/spec/powershell/
    - docs/spec/python/
    - docs/spec/typescript/
    - crates/core/tests/fixtures/
    - crates/cli/tests/fixtures/
    - crates/converter/tests/fixtures/
    - demo/scripts/
    - demo/windows/scripts/
```
