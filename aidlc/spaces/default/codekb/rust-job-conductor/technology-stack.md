# 技術スタック

## 言語とツールチェーン

| 項目 | 値 | 根拠 |
|------|----|------|
| 言語 | Rust(edition 2024) | 根の `Cargo.toml` の `[workspace.package]` |
| 最小の Rust(MSRV) | 1.100 | `rust-version = "1.100"`。CI の `build-check`・`msrv-test` が `1.100.0` で確かめる。README と `ci.yml` との一致は `crates/cli/tests/msrv_consistency.rs` |
| ビルド | Cargo ワークスペース(`resolver = "3"`、`members = ["crates/*"]`) | 根の `Cargo.toml` |
| 版 | 4 クレートとも 0.10.5(`publish = false`) | `crates/*/Cargo.toml:3` |
| リリースの最適化 | `opt-level = 3`、`lto = "thin"`、`codegen-units = 1`、`strip = true` | `[profile.release]` |
| 依存の固定 | `Cargo.lock` を追跡。CI は常に `--locked` | `ci.yml` |
| 書式・静的検査 | `rustfmt`、`clippy -D warnings`(設定ファイルなし、既定) | `ci.yml` の `lint` |
| カバレッジ | `cargo-llvm-cov`(行 80% 以上。2 つのテスト専用の補助バイナリを報告から除く) | `ci.yml` の `coverage`(ubuntu-24.04) |
| 脆弱性の検査 | `cargo-audit`(警告のみ) | `audit.yml` |
| C のビルド | 持たない(`-sys` クレートは `linux-raw-sys`・`windows-sys` を除いて拒否) | `ci.yml` の `build-check` |

## 実行時の依存(直接)

| クレート | 版(`Cargo.toml` / ロック) | 使う場所 | 目的 |
|----------|---------------------------|----------|------|
| `toml` | 1.2.1 / 1.2.1+spec-1.1.0 | core、runtime、converter | 定義・ステートの読み書き、変換の書き出し |
| `thiserror` | 2.0.21 | core、runtime、converter | エラー型 |
| `lexopt` | 0.3.2 | cli(`args/` だけ) | 引数の字句 |
| `saphyr-parser` | 0.3.4 | converter | YAML のイベントの読み取り |
| `signal-hook` | 0.4.6(`default-features = false`、`iterator`) | cli(UNIX) | シグナルの監視 |
| `ctrlc` | 3.5.2 | cli(Windows) | Ctrl+C の監視 |
| `libc` | 0.2 / 0.2.191 | runtime(UNIX) | `kill`(1 か所) |

## 開発時の依存

| クレート | 版 | 目的 |
|----------|----|------|
| `tempfile` | 3.27.0 | テストの一時ディレクトリ |

推移的な依存と依存の方針は `dependencies.md` を参照。

## 標準ライブラリで自前に書いているもの

新しい依存を加えない方針(`project.md` の Forbidden、`team.md` の Code Style)に従い、標準ライブラリで書いている主なもの。

- command の分割、プロセスの起動と待ち、出力の写し(`std::thread` の写すスレッド、`std::sync::mpsc` のチャネルの切断を終わりの合図にする、`Mutex`・`AtomicBool`、`Instant` の締め切り)
- 時刻(グレゴリオ暦、RFC 3339、詰めた形)と時計
- `.env` の解析、図の配置と整形(text、Mermaid、DOT)
- YAML の展開(明示のスタック、上限の数え)
- 表示の遅延の判定、escape、英日の文言、ロケールの判定、端末の色、`watch --follow` の描き直し
- 引数の表と検査の順(`const` の表)
- ファイルの原子的な置き換え、上限つきの読み取り、ログのファイルの排他的な作成
- 文書とソースを読むテスト(`std::fs::read_to_string` と `str` の検索)
- テスト専用の補助のログの待ち(`std::fs::metadata` の大きさを 10ms ごとに見る。runtime の補助)

## テストの技術

- Rust 標準の `#[test]` だけ。テストは並んで動く(`cargo test` の既定)。統合テストは `tests/*.rs` の 1 ファイルが 1 つのクレート。
- 実際の子プロセスは、テスト専用の補助バイナリで作る。パスは `env!("CARGO_BIN_EXE_<name>")` で得るので、同じパッケージの bin だけが使える(runtime のテストは `conductor-test-helper`、cli のテストは `conductor` と `conductor-cli-test-helper`)。統合テストの時間の上限は 30 秒(`tests/common/mod.rs`、`bin_support/mod.rs` の `LIMIT`)。

## 文書の技術

- 仕様書(`docs/spec/`)と README は Markdown。図は文字の図。全文の例は ` ```text ` のコードブロック。
- 仕様書を生成する道具は無い。数は `spec_numbers.rs` が、README の例と仕様書の `--help` の全文は `docs.rs` が実装と突き合わせる。

## 対象の OS と配布

| 対象 | ビルド | 動作の確認 |
|------|--------|------------|
| `x86_64-unknown-linux-musl` | ubuntu-24.04(musl-tools) | `--version` と静的リンクの確認 |
| `aarch64-apple-darwin` | macos-latest | `--version` |
| `x86_64-apple-darwin` | macos-latest(クロスビルド) | 確認なし(リリースの注記に明記) |
| `x86_64-pc-windows-msvc` | windows-2022 | `--version` |

配布物は `conductor` と `LICENSE` の tar.gz(Windows は zip)と `SHA256SUMS`。テスト専用の補助バイナリは含めない。リリースは下書きで作られ、人が公開する。

## CI の実行環境

- `test`: ubuntu-24.04、macos-latest、windows-2022(stable)
- `build-check`: ubuntu-24.04、windows-2022(1.100.0)
- `msrv-test`、`coverage`、`lint`、`docs-check`: ubuntu-24.04
- `startup-bench`: 3 つの OS(`continue-on-error`、`STARTUP_BENCH_ENFORCE: "false"`)

## 開発環境

- 主な開発環境の OS は macOS(`team.md`)。デモは UNIX 系の `sh` と Windows の cmd。
- `.idea/` の IntelliJ 系のプロジェクト設定を追跡している(この走査では開いていない)。
