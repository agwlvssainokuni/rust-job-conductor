# ビジネス概要

## 目的

`conductor` は、既存のジョブスケジューラ(cron など)から呼び出される、ジョブの流れの制御ツールである。定義ファイル(既定は `conductor.toml`)に、ジョブと、結果(成功・警告・エラー)ごとの次の動きを書いておくと、ジョブを記述順に実行し、遷移の規則に従ってスキップや終了を行い、実行の状態(ステート)をファイルに覚える。エラーで止まったあとは、エラーのジョブから再開できる。

- 単一の実行ファイル(`conductor`)。外部のランタイムは要らない。Linux・macOS・Windows で、同じ定義に同じ結果を返す。
- ネットワークに接続せず、利用状況の収集もしない(`crates/cli/tests/nfr_source.rs`、`crates/runtime/tests/nfr_source.rs` が検査)。
- 表示は、ロケール(`LC_ALL`、`LC_MESSAGES`、`LANG`)に従って、英語と日本語を切り替える。
- 現在の版は 0.10.4(4 クレートとも同じ版。`crates/*/Cargo.toml`)。ライセンスは Apache-2.0。

## 利用者とユースケース

| 利用者 | ユースケース |
|--------|--------------|
| スケジューラの運用者 | cron 等から `conductor pipeline <名前>` または `conductor run <ジョブID>` を呼び、夜間バッチなどのジョブ列を制御する。`--run-id` で実行の単位ごとにステートを分ける |
| ジョブの作者 | 定義ファイルに、ジョブ、警告・成功の終了コード、遷移(`@end` を含む)、リトライ(`[job.retry]`、全ジョブの既定 `[pipeline.retry]`、打ち消し `retry = false`)、環境変数(`env`、`env_file`、無くてもよい `.env`、`unset_env`)、ログの置き場所(`log_dir`)を書く。`init` でひな形を作る |
| 障害対応の担当者 | エラーで止まったジョブから再実行する。`watch`(`--follow`)で状態と所要時間の表を見る。`graph --state` で止まった位置を図で見る。`log_dir` のファイルで試行ごとの出力を読む。`reset`(`--all`)でステートを消す |
| 定義の整備者 | `validate` で定義と `.env` を実行せずに検査する。`--dry-run` で実行の計画を確かめる。`graph` で流れを図にする(text、Mermaid、DOT)。`convert` で YAML と TOML を相互に変換する |
| 再実装する人(仕様書の読み手) | `docs/spec/` の仕様書だけを読んで、同じ挙動のツールを作る。`language-agnostic/` は受け入れ基準(AC 番号)を持つ |
| 開発者(このリポジトリの保守者) | Rust に不慣れな 1 人の開発者が、小さな単位で変更とレビューをする(`team.md`)。この intent の主な読み手 |

## 主要な機能(0.10.4 時点)

1. 定義の読み込みと検証。誤りは 34 種(`DefinitionErrorKind`)、行番号つきで、まとめて報告する。
2. ジョブの直接起動(シェルを介さない)。`command` は文字列(空白と引用符の規則で分割)または文字列の配列。
3. 結果の分類(success / warning / error。起動失敗は 127、シグナルは 128 + 番号)と、遷移・`@end`・スキップ。
4. ステートファイル(TOML)による再開。run ID でステートを分ける。完了時の削除。試行ごとの開始・終了の時刻(`[[job.attempt]]`)を記録する。
5. リトライ: `[job.retry]`、`[pipeline.retry]`、`retry = false`。
6. 環境変数の注入と除去(`[pipeline.env]`、`env_file`、`[job.env]`、自動の変数 `CONDUCTOR_*`、無くてもよい `.env`、`unset_env`)。`.env` の誤りは 14 種。
7. ジョブの出力のファイル化(`[pipeline] log_dir`)。端末に出しつつ、試行ごとに `<安全な ID>.<開始の時刻>.<試行の番号>.log` に残す。子の終了の後、出力の写しを最大 2 秒待つ(この intent の A-1 の対象)。
8. `graph`(`--format text|mermaid|dot`、`--state`、`-v`)、`--dry-run`(`--assume`)、`init`。
9. シグナルの転送と中断の記録(UNIX は SIGHUP・SIGINT・SIGQUIT・SIGTERM、Windows は Ctrl+C)。
10. 補助のコマンド: `watch`(`--follow [--interval <秒>]`)、`reset`、`validate`、`convert`。
11. 終了コードの規約は `api-documentation.md` の 6 を参照。

版の歩み: v0.10.0 が機能の版、v0.10.1 が修正、v0.10.2 が仕様書の書き足し、v0.10.3 が仕様書の数を実装と突き合わせるテスト(`crates/cli/tests/spec_numbers.rs`)、v0.10.4 が大きなファイル(`report`、`args`、`definition/walk`)の分割。v0.10.1〜v0.10.4 は利用者から見える動きを変えていない。

## 保証と非目標

- at-least-once: ジョブの終了とステートの書き込みのあいだに落ちると、そのジョブは再実行されうる。排他制御はしない。時間の上限(タイムアウト)は無い。
- 入力に対してパニックしない。エラー表示に入力の値を含めない。ステートには開始と終了の時刻だけを足し、command・環境変数・出力は書かない。
- ジョブの標準出力・標準エラーは加工しない。`log_dir` があるときだけ、パイプで受けて端末とファイルへ同じバイト列を書く。古いログは消さない。

## 業務上の主な取引(トランザクション)

| 取引 | 入口 | 結果 |
|------|------|------|
| ジョブ列の一括実行 | `conductor pipeline <名前>` | 全ジョブを記述順に処理し、完了のステートを残す(または削除する) |
| 1 ジョブの個別実行 | `conductor run <ジョブID>` | 起動前の判断に従い、実行・スキップ・拒否 |
| 再開 | 同じコマンドの再実行 | エラーのジョブ(`resume_job_id`)から再開 |
| 状態の確認・見守り | `conductor watch [--follow]` | ステートの表(1 回、または終わるまで描き直す) |
| 流れの確認 | `conductor graph [--state]` | 図を標準出力へ |
| 計画の確認 | `conductor pipeline <名前> --dry-run` | 実行の計画を標準出力へ(ジョブは起動しない) |
| 定義の検査 | `conductor validate` | 誤りの一覧(64)または成功 |
| ひな形の作成 | `conductor init [<名前>]` | 定義ファイル(または標準出力) |
| 形式の変換 | `conductor convert <file> --to <yaml\|toml>` | 変換した文字列を標準出力へ |
| 使い方の表示 | `conductor --help` | 使い方の全文(英日)を標準出力へ(この intent の B-2 の対象) |

## この intent(v0105-test-checks、v0.10.5)との関係

整理(refactor)の intent で、`conductor` の動きは変えない。テストと、チームの決まり(`team.md`)を直し、最後に版を 0.10.5 にする。

| 依頼 | 対象 | 詳細の持ち主 |
|------|------|--------------|
| A-1 | `crates/runtime/tests/runner_log.rs` の `br4_1` が、カバレッジの計測の負荷で `DRAIN_LIMIT`(2 秒)を超えてまれに落ちる。上限は緩めない | `architecture.md` の取引 6a、`code-quality-assessment.md` の「時間に頼るテスト」、intent の記録の `developer-scan.md` の 1 |
| A-2 | 単体テストの置き場所(ファイルの末尾の `mod tests` か `src/tests/` か)の決まりを `team.md` に書くか | `code-structure.md` の「テストの配置」 |
| A-3 | `team.md` の「`#[allow]` は 1 つだけ」を、テストの補助の `allow(dead_code)` と合わせる | `code-quality-assessment.md` の「静的検査と書式」 |
| A-4 | `spec_numbers.rs` の試行の理由を、`///` の「試行」でなく名前で突き合わせる | `component-inventory.md` の `repo-file-tests`、`runtime::error` |
| B-1 | `spec_numbers.rs` の数の検査を、使い方の誤り 8・ステートの誤り 6・変換の誤り 6・コマンド 8 などに広げる | `api-documentation.md` の 10、`code-quality-assessment.md` |
| B-2 | 仕様書の `--help` の全文と実際の出力の一致を確かめるテストを足す | `api-documentation.md` の 1 と 10 |

利用者から見える面(コマンドライン、表示の文、終了コード、ステート)は変わらない。

## 文書

利用者向けは `README.md`(日本語、955 行。必須の語句は CI の `docs-check` が検査)と `demo/README.md`(69 行)。仕様書は `docs/spec/`(7 版 × 13 文書。`rust/` と `language-agnostic/` は v0.10.4 を名乗る。ほかの 5 版は v0.8.0・v0.9.0 の記述)。
