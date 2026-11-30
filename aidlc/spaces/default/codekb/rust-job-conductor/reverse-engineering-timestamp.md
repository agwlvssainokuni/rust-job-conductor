# Reverse Engineering Timestamp

## Run Record

- Date: 2026-12-01
- Commit: 946c009a726e61b673cd2de7436e3369195d7d37

全体の再スキャン(Full rescan、深さ Minimal)。前回(v0104-split-files の intent、2026-11-28、`9376cb7`)の 9 資料をすべて置き換えた。リポジトリの根(`./`)を対象に、`9376cb7..946c009` の変更(v0.10.4 の `crates/cli/src/args/`・`crates/cli/src/report/`・`crates/core/src/definition/walk/` の分割、版 0.10.4、仕様書の版とモジュールの記述)を確かめ、4 クレートの本体のコードは前回の知識ベースと突き合わせた(動きの変更は無い)。この intent の対象のため、`crates/runtime/src/runner.rs`、`crates/runtime/src/bin/conductor-test-helper.rs`、`crates/runtime/tests/runner_log.rs`、`crates/runtime/src/error.rs`、`crates/cli/tests/spec_numbers.rs` を全行、`nfr_source.rs` 2 つ、`crates/cli/src/tests/` と `crates/converter/src/tests/` の各ファイルの `use`、`crates/cli/src/tests/docs.rs` の補助、`crates/cli/src/report/messages.rs` の `USAGE`、数の取り出し口の列挙、仕様書 `docs/spec/rust/`・`language-agnostic/` の 04・06・08・09・10・12 章の該当の行、`#[allow` の全箇所、`mod tests` の全 40 か所を行の単位で読んだ。`USAGE` と仕様書の `--help` の全文は `diff` で比べた(違いなし)。テストの数は `find` と `grep` で、履歴は `git` で数えた。ほかの 5 つの言語版の仕様書はファイルの数だけ、テストの fixtures とデモのジョブのスクリプトは構成だけを見た。ビルド出力(`target/`)、無視される個人の文書(`local-docs/`)、IDE の設定(`.idea/`)、AI-DLC の導入物と作業場所は開いていない(前回の知識ベース、前回の intent の引き渡し、この intent の記録だけを読んだ)。テスト・ビルド・プログラムは実行していない。走査の結果の引き渡しは、intent の記録 `inception/reverse-engineering/developer-scan.md`。

## Scope of Analysis

```yaml
scope_version: 1
kind: full
intent: v0105-test-checks
fingerprint: 3b11612e5bbee7200096acda1742ea82c46a0dbb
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
