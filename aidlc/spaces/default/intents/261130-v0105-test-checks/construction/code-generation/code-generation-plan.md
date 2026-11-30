# コード生成の計画: v0.10.5 のテストと検査の整理

## Summary

- Builds:
  - テスト用の補助に `--await-log` を足し、`runner_log` のテスト 3 つをそれを使う形にする(A-1)
  - `reader.rs` のテスト専用の関数を `mod tests` に移す(A-2)
  - `spec_numbers` の試行の理由を名前で突き合わせる(A-4)
  - `spec_numbers` に 7 つの数を足す(B-1)
  - `--help` の全文のテストを足す(B-2)
  - team.md の 3 か所を直す(A-2、A-3、テストの数)
  - 版を 0.10.5 にする
- Touches:
  - `crates/runtime/src/bin/conductor-test-helper.rs`
  - `crates/runtime/tests/runner_log.rs`
  - `crates/runtime/src/state/reader.rs`(テストのときだけ組み立てる部分)
  - `crates/cli/tests/spec_numbers.rs`
  - `crates/cli/src/tests/docs.rs`
  - `aidlc/spaces/default/memory/team.md`
  - 版の 22 ファイル
- Tests:
  - `spec_numbers` に、7 つの数のテストを足す。
  - `docs.rs` に、`--help` の全文のテストを 1 つ足す。
  - `runner_log` の 3 つのテストを直す。テストの名前と、確かめる性質は変えない。
  - 効くことを確かめる。一時的にずらして、落ちることを見る。
  - ワークスペース全体のカバレッジの計測を、5 回続けて走らせる。

出典:
- 機能の設計: `functional-spec.md` の 1〜10 章、`rules.md` の BR1.1〜BR8.2、`entities.md`
- 要件: `requirements.md` の FR1.1〜FR7.2、NFR1〜NFR6
- 設計の承認で直すと決めたレビューの指摘: R-01、R-02。下の「設計のレビューからの持ち越し」に入れた。

本番のコードで変えるのは、版だけ(NFR1)。テストのための口は足さない(NFR2)。依存も足さない(NFR4)。

## Testing Contract

```json
{
  "version": 1,
  "methodology": "test-after",
  "source": "team",
  "ordering": "各テスト可能な層を実装してから、その層のテストを書いて実行する。",
  "scope": "refactor",
  "test_strategy": "minimal",
  "project_type": "brownfield",
  "applicable_notes": [
    {
      "layer": "org",
      "text": "We treat tests as a first-class deliverable in every Bolt. The specific\nmethodology (TDD, BDD, ATDD, or classic test-after) is affirmed at\npractices-discovery and recorded in `team.md` under this heading with explicit\n`Methodology` and `Ordering` fields; Code Generation resolves those fields\nindependently from coverage, tooling, and scope notes.\n\nWhen no posture has been affirmed, our default per scope is:\n- **Methodology**: test-after\n- **Ordering**: implement each applicable testable layer, then write and run\n  that layer's tests.\n- `mvp`, `enterprise`, `feature`, `infra` add an 80% line-coverage\n  floor and CI execution before merge.\n- `bugfix`, `security-patch` add a targeted regression for the specific\n  bug/vulnerability and require the existing suite to remain green.\n- `express` uses the Minimal strategy: requirement-driven unit tests (one per\n  requirement, with a happy-path floor per component); existing tests remain\n  green.\n- `poc`, `refactor`, `workshop`, `classic` add no extra new-test floor and require the\n  existing suite to remain green.\n\nThe active `Test Strategy` still applies in every scope and determines test\nvolume/types. Scope floors are additive; they never reduce or replace the\nselected strategy.\n\nBuild and Test verifies defined coverage floors and affirmed quality targets;\nthey may not be weakened to make a step pass.\n\nAffirm a stricter posture in `team.md` if the team commits to one."
    },
    {
      "layer": "team",
      "text": "- **Methodology**: test-after\n- **Methodology evidence**: チームは test-after を続けると決めた(インタビュー Q3)。履歴も整合する。v0.9.0 の U4 では、`create_file` の追加(602d15c)の後にそのテスト(90a27fa)、ひな形の生成(0fbd466)の後にひな形のテスト(5b750f8)が続く。U3 も流れ(a9eb237)の後に流れのテスト(365f45c)と実バイナリのテスト(062c627)が続く。`code-quality-assessment.md` も「チームの方針(test-after、行カバレッジ 80%)と一致する」と記す。\n- **Ordering**: 各テスト可能な層を実装してから、その層のテストを書いて実行する。\n- テストの種類: 各クレートの `tests/` に統合テスト(core 36、runtime 16、cli 27、converter 2 のファイル。`tests/` の直下の `.rs` の数)。単体テストは各モジュールの `mod tests` と、`crates/cli/src/tests/`(12 ファイル)、`crates/converter/src/tests/`(4 ファイル)(どちらも `mod.rs` と補助を含むすべての `.rs` の数)。`#[test]` は合計 1,472(`grep -rE '^\\s*#\\[test\\]' crates --include='*.rs'` の行の数)。\n- 流れのテストは偽の `Runtime`/`Sink`/`Env`/`Signals` を注入する。実バイナリのテストは `conductor` とテスト専用の補助バイナリを動かす。非機能のテスト(`nfr_*.rs`、`*_perf.rs`)、網羅のテスト(`ALL` 配列)、参照出力との一致(`graph_layout_oracle.rs`)、文書との一致(`src/tests/docs.rs`、`msrv_consistency.rs`)、デモのテスト(`unix_demo.rs`、`windows_demo.rs`)を含む。テスト名は日本語。\n- テストの都合で本番のコードを曲げない。テスト専用の引数・`pub`・関数を本番に残さず、流れのテストは公開の入口と差し替え口で書く(インタビュー Q6)。\n- 行カバレッジ 80% を下限とする。CI の `coverage` ジョブが `cargo llvm-cov --fail-under-lines 80` で強制する(テスト専用の補助バイナリは除外)。\n- 主な開発環境の OS は macOS で、テストはローカルの macOS で実行する。他の OS のテストは GitHub Actions の CI(`test`: ubuntu、macos、windows)で確認する。マージ前に CI を通す(インタビュー Q3)。\n- 最小の Rust(1.100.0)でもテストを実行する(`msrv-test`)。\n- 起動の性能(`nfr_perf.rs`)は `startup-bench` で測るが、警告のみで失敗にしない(`STARTUP_BENCH_ENFORCE=false`、`continue-on-error`)。\n- 機能を足す intent でも、test-after と 80% の下限、単体テストと実バイナリを動かす統合テストを続ける(インタビュー Q3)。\n- ステートの中身を調べるテスト(`nfr_content.rs`)は、開始と終了の時刻だけを許す(v0.10.0 の B6 で直した)。それ以外(コマンド・環境変数・出力)は検査する(インタビュー Q7)。"
    }
  ],
  "obligations": {
    "strategy": "minimal",
    "strategy_volume": [
      "One verifiable test per requirement at the narrowest effective level.",
      "At least one happy-path unit test per component.",
      "Unit tests are the default; a bugfix/security scope floor may require an integration or E2E regression when that is the narrowest level that reproduces the defect."
    ],
    "scope_floor": [
      "Keep the existing test suite green.",
      "This scope adds no extra new-test floor beyond the selected test strategy."
    ],
    "combination_rule": "Apply every selected-strategy obligation and every scope-floor obligation; neither replaces the other, and a targeted scope regression may add the narrowest necessary test type beyond the strategy default."
  },
  "plan_profile": {
    "methodology": "test-after",
    "runner_step": "Verify the existing test runner/configuration and record the exact unit-scoped command.",
    "runner_ready_before_first_test": true,
    "testable_layers": [
      "Data model / database behavior",
      "Repository / data access",
      "Business logic",
      "API / endpoint",
      "Frontend behavior"
    ],
    "steps": [
      "Project structure and production configuration skeleton.",
      "Verify the existing test runner/configuration and record the exact unit-scoped command.",
      "Data model / database behavior - implement.",
      "Data model / database behavior - write and run its tests after implementation.",
      "Repository / data access - implement.",
      "Repository / data access - write and run its tests after implementation.",
      "Business logic - implement.",
      "Business logic - write and run its tests after implementation.",
      "API / endpoint - implement.",
      "API / endpoint - write and run its tests after implementation.",
      "Frontend behavior - implement.",
      "Frontend behavior - write and run its tests after implementation.",
      "Environment/build configuration.",
      "Documentation and traceability."
    ]
  },
  "input_sha256": "sha256:d28611bc7a5f3416fbc03d01b1298f942236f60c13fbcd671665b6275794d0bd",
  "contract_sha256": "sha256:d28502b2df6d6e7b8b8ae12f074f4ad0a3f4f8201683ae679a813eff8c72f2ca"
}
```

テストの進め方は test-after に従う。この作業で手を入れるのは、テストとテスト用の補助だけ。各ステップで、先に補助や検査の形を作り、すぐにそのテストを走らせる。plan_profile に並ぶ層(データ、API、画面)は、この作業には無いので扱わない。

## データの形の変更

- 無い。本番の型、ステート、定義の書式、表示は変えない。

## 設計のレビューからの持ち越し(この段階で扱う)

- **R-01**: `--await-log` が数えるのは、補助のバイナリが **標準出力と標準エラーに書いたバイトだけ** にする(`print!`、`write_all` の数)。`--out` のファイルへの書き込みは数えない。`--out` と `--await-log` を一緒に渡したときは、`--await-log` を使わない(待たずに終わる)。この扱いを補助の文書コメントに書く。
- **R-02**: Windows で `std::fs::metadata` の大きさが追い付かず、CI の windows で `--await-log` が上限に当たって落ちることがありうる。そのときは、Build and Test の失敗の手順に入る。直し方は、ファイルを開いて `seek(SeekFrom::End(0))` で大きさを読む形に変えること。この注意を `code-summary.md` に書く。

`--await-log` が保つのは、ログの中身がそろっていることだけ。子が終わった後の 2 秒の間に、写すスレッドが EOF を読むことまでは保てない。そこは Step 8 の 5 回の計測で見る。

## ステップ

### Step 1: 準備

- [x] `unit-test-instructions.md` のコマンドを、変更の前に走らせる。結果を `code-summary.md` に記録する。記録するのは、テストの数、`#[test]` の数(1,472)、`spec_numbers` の 12 個が通ったこと。

### Step 2: 補助に `--await-log` を足す(FR1.1、BR1.1〜BR1.3、R-01)

- [x] `crates/runtime/src/bin/conductor-test-helper.rs` に、先頭の選択肢 `--await-log <path>` を足す。中身は `functional-spec.md` の 2.1 と R-01 のとおり。
  - `--out` の後に受け取る。
  - `streams` と `echo` で、標準出力と標準エラーに書いたバイトを数える。
  - 10 ms ごとに大きさを見る。
  - 10 秒を超えたら、文を出して終了コード 98 で終わる。
- [x] `cargo build -p conductor-runtime --bins --locked` が通ることを確かめる。
- [x] 上限の確かめを、手で 1 度行う。無いディレクトリのパスを渡し、10 秒後に終了コード 98 と文が出ることを見る。結果は `code-summary.md` に書く。
- [x] コミット: `runtime: テスト用の補助に、出力がログに入るまで待つ選択肢を足す`

### Step 3: `runner_log` のテストを直す(FR1.2、BR1.4)

- [x] `br4_1`、`br3_1`、`br4_2` のコマンドを、`--await-log <ログのパス>` を前に付けた形にする。ログのパスを作る小さな補助の関数を、テストのファイルに置く。
- [x] 確かめの行(`assert`)は変えない。`br4_4` の 2 つは変えない。
- [x] `cargo test -p conductor-runtime --test runner_log --locked` を走らせる。
- [x] コミット: `runtime: ログの写しのテストを、補助が出力を待つ形にする`

### Step 4: `parse_state` を `mod tests` に移す(FR2.1、BR2.2)

- [x] `crates/runtime/src/state/reader.rs` の `#[cfg(test)] fn parse_state` を、`mod tests` の中に移す。中身は変えない。
- [x] 次の 2 つを走らせる。`nfr_source` が新たに見る行で落ちたら、止めて報告する。
  - `cargo test -p conductor-runtime --lib --locked`
  - `cargo test -p conductor-runtime --test nfr_source --locked`
- [x] コミット: `runtime: reader.rs のテスト専用の関数を mod tests に移す`

### Step 5: 試行の理由を名前で突き合わせる(FR4、BR4.1)

- [x] `functional-spec.md` の 5 章のとおりに、`spec_numbers.rs` を直す。期待する名前の並び `ATTEMPT_REASONS` を持ち、`///` に頼らない形にする。
- [x] `cargo test -p conductor-cli --test spec_numbers --locked` を走らせる。
- [x] 一時的に `ATTEMPT_REASONS` の名前を 1 つ変え、落ちることを確かめる。落ちたときの文に、どの名前がどこに無いかが出ることも見る。確かめたら元に戻し、結果を `code-summary.md` に書く。
- [x] コミット: `cli: spec_numbers の試行の理由を名前で突き合わせる`

### Step 6: 7 つの数を足す(FR5、BR5.1〜BR5.3)

- [x] `functional-spec.md` の 6.1〜6.3 のとおりに、`spec_numbers.rs` にテストを 7 つ足す。名前は今のテストに合わせ、日本語で書く。
- [x] 決まった場所と、全体の探しの手がかりは、今の仕様書に当てて確かめる。結果は、v0.10.3 と同じ形の表(付録 A)にして `code-summary.md` に書く。
- [x] 実装と違う数(版の注記の無いずれ)が見つかったら、仕様書を実装に合わせて直す。直したものは、別のコミット `docs: 仕様書の数を実装に合わせる` にする。
- [x] `cargo test -p conductor-cli --test spec_numbers --locked` を走らせる。
- [x] 6.4 の 3 つのずらしで、それぞれ落ちることを確かめる。ずらしたものは、ファイルの道具で書き戻す。結果を `code-summary.md` に書く。最後に `git diff --stat docs/` が空であることを確かめる。
- [x] `cargo fmt --all -- --check` と `cargo clippy --workspace --all-targets --locked -- -D warnings` を走らせる。
- [x] コミット: `cli: spec_numbers に誤りの種類とコマンドの数を足す`

### Step 7: `--help` の全文のテスト(FR6、BR6.1、BR6.2)

- [x] `functional-spec.md` の 7.2 のとおりに、`crates/cli/src/tests/docs.rs` にテスト `仕様書の_help_の全文は_usage_と一致する` を足す。
- [x] `cargo test -p conductor-cli --lib --locked -- tests::docs` を走らせる。
- [x] 一時的に仕様書の全文を 1 文字変え、落ちることを確かめる。確かめたら書き戻し、結果を `code-summary.md` に書く。
- [x] コミット: `cli: 仕様書の --help の全文を USAGE と突き合わせるテストを足す`

### Step 8: 直ったことの確かめ(FR1.4、BR1.5、R-01 の要件)

- [x] 次のコマンドを **5 回続けて** 走らせ、各回の結果(通ったか、行カバレッジ)を `code-summary.md` に書く。

  ```bash
  cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only
  ```

- [x] 1 回でも落ちたら、止めて報告する。報告には、落ちたテストの名前と失敗の文を含める。

### Step 9: team.md の決まり(FR2、FR3、BR2.1、BR3.1)

付録 B の #1 と #2 を書き換える。どちらも、今の文の一部で場所を確かめる。見つからなければ、止めて報告する。

- [x] `git diff aidlc/spaces/default/memory/team.md` を見て、変わったのが #1(1 行を足す)と #2(1 行を置き換える)だけであることを確かめる。
- [x] コミット: `aidlc: team.md の単体テストの置き場所と #[allow] の記述を書く`

### Step 10: team.md のテストの数(FR7.2、BR7.2、付録 B の #3)

- [x] `functional-spec.md` の 8 章の 3 つの数を数え直し、「テストの種類:」の行の数を直す。
- [x] コミット: `aidlc: team.md のテストの数を数え直す`

### Step 11: 版を 0.10.5 にする(FR7.1、BR7.1)

- [x] `git show --stat 3852f7a` で範囲を確かめる。同じ 22 ファイルの `0.10.4` を `0.10.5` にする。`Cargo.lock` は、4 つのクレートの版の行だけを直す。
- [x] 次の 4 つを通す。
  - `cargo build --locked`
  - `cargo test --workspace --locked`
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [x] コミット: `版を 0.10.5 にする`

### Step 12: まとめと記録

- [x] `code-summary.md` に次のことを書く。
  - 変えたファイル
  - 付録 A の表
  - 効くことの確かめの結果
  - 5 回の計測の結果
  - テストの数
  - R-02 の注意
  - 残した事項
- [x] `traceability.json` を書く。形は v0.10.4 と同じで、`upstream_ids` には FR・NFR・BR を入れる。`aidlc engine sensor-traceability` で pass になることを確かめる。

## 付録 A: 7 つの数の表

`functional-spec.md` の 6.1〜6.3 を出発点にする。Step 6 で仕様書に当てて確かめた結果を、`code-summary.md` に写す。

## 付録 B: team.md の書き換え(行は 60e7f44 の時点の目安)

| # | 節 | 行 | 今の文の一部(場所を確かめるのに使う) | 書き換えた後 |
|---|---|---|---|---|
| 1 | Testing Posture | 33 の後ろ | `- 流れのテストは偽の ` で始まる行 | その行の後に、次の 1 行を足す: `- 単体テストの置き場所: core と runtime は、ファイルの末尾の `#[cfg(test)] mod tests` に置き、`mod tests` を必ずファイルの最後の項目にする(runtime の `nfr_source.rs` は最初の `#[cfg(test)]` より前を本番のコードとして検査する)。テスト専用の項目は `mod tests` の中か、`test_support`(core)に置く。cli と converter は、公開を絞ったクレートの中の項目を直接確かめるため、`src/tests/` に置く(例外は cli の `panic_hook.rs` の `mod tests`)。` |
| 2 | Code Style | 60 | `- 設定ファイル(`rustfmt.toml`、`clippy.toml`)は無く、既定を使う。lint の抑止(`#[allow]`)は ` | `- 設定ファイル(`rustfmt.toml`、`clippy.toml`)は無く、既定を使う。本番のコードの lint の抑止(`#[allow]`)は `platform/unix.rs` の `unsafe_code` の 1 つだけ。統合テストの補助の共通モジュール 6 つ(`tests/common/` など)は、各テストのファイルが一部の補助を使わないため、`#![allow(dead_code)]` を持つ。必要になったら設定をリポジトリのルートに置く。` |
| 3 | Testing Posture | 32 | `- テストの種類: ` で始まる行 | 数(core 36、runtime 16、cli 27、converter 2、12・4、1,472)を、Step 10 で数え直した値に変える。ほかの語は変えない |

- 決まりの中身は、#1 で足す置き場所の決まりの外は変えない。#2 は書き分けるだけ。
