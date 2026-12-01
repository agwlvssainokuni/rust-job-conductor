# コード生成の計画: v0.10.6 のログのテストの安定化と長い関数の分割

## Summary

- Builds:
  - cli のテスト用の補助に `--await-log <dir> <stem>` を足し、`binary_log.rs` の 5 つのテストがそれを使う形にする(A)
  - 仕様書の補助の表を直す(A)
  - `run_pipeline` の判定の順のテストを 1 つ足し、3 つの長い関数を分ける(B)
  - team.md のテストの数と、版を 0.10.6 にする(C)
- Touches:
  - `crates/cli/src/bin/conductor-cli-test-helper.rs`
  - `crates/cli/tests/bin_support/mod.rs`、`crates/cli/tests/binary_log.rs`、`crates/cli/tests/flow_pipeline.rs`
  - `docs/spec/rust/11-quality-and-build.md`
  - `crates/cli/src/step.rs`、`crates/cli/src/pipeline.rs`、`crates/converter/src/resolve.rs`
  - `aidlc/spaces/default/memory/team.md`
  - 版の 22 ファイル
- Tests:
  - `binary_log.rs` の 5 つを直す。テストの名前と確かめの行は変えない。
  - `flow_pipeline.rs` にテストを 1 つ足す。分ける前に足し、判定の順を一時的に入れ替えて落ちることも確かめる。
  - 3 つの関数を分けた後、`functional-spec.md` の 4.6 の表のテストを含む全体を、名前と期待の値を変えずに通す。
  - ワークスペース全体のカバレッジの計測を、3 回続けて走らせる。
  - 補助の上限(98)を手で確かめる。

出典:
- 機能の設計: `functional-spec.md` の 1〜7 章、`rules.md` の BR1.1〜BR6.2、`entities.md`
- 要件: `requirements.md` の FR1.1〜FR5.2、NFR1〜NFR6
- 設計の承認で直すと決めたレビューの指摘 R-01〜R-04 は、設計の文書に反映済み(411120e)。

本番のコードで変えるのは、3 つの関数の分け方と版だけ(NFR1)。動きは変えない。テストのための口は足さない(NFR2)。依存も足さない(NFR4)。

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
      "text": "- **Methodology**: test-after\n- **Methodology evidence**: チームは test-after を続けると決めた(インタビュー Q3)。履歴も整合する。v0.9.0 の U4 では、`create_file` の追加(602d15c)の後にそのテスト(90a27fa)、ひな形の生成(0fbd466)の後にひな形のテスト(5b750f8)が続く。U3 も流れ(a9eb237)の後に流れのテスト(365f45c)と実バイナリのテスト(062c627)が続く。`code-quality-assessment.md` も「チームの方針(test-after、行カバレッジ 80%)と一致する」と記す。\n- **Ordering**: 各テスト可能な層を実装してから、その層のテストを書いて実行する。\n- テストの種類: 各クレートの `tests/` に統合テスト(core 36、runtime 16、cli 27、converter 2 のファイル。`tests/` の直下の `.rs` の数)。単体テストは各モジュールの `mod tests` と、`crates/cli/src/tests/`(12 ファイル)、`crates/converter/src/tests/`(4 ファイル)(どちらも `mod.rs` と補助を含むすべての `.rs` の数)。`#[test]` は合計 1,480(`grep -rE '^\\s*#\\[test\\]' crates --include='*.rs'` の行の数)。\n- 流れのテストは偽の `Runtime`/`Sink`/`Env`/`Signals` を注入する。実バイナリのテストは `conductor` とテスト専用の補助バイナリを動かす。非機能のテスト(`nfr_*.rs`、`*_perf.rs`)、網羅のテスト(`ALL` 配列)、参照出力との一致(`graph_layout_oracle.rs`)、文書との一致(`src/tests/docs.rs`、`msrv_consistency.rs`)、デモのテスト(`unix_demo.rs`、`windows_demo.rs`)を含む。テスト名は日本語。\n- 単体テストの置き場所: core と runtime は、ファイルの末尾の `#[cfg(test)] mod tests` に置き、`mod tests` を必ずファイルの最後の項目にする(runtime の `nfr_source.rs` は最初の `#[cfg(test)]` より前を本番のコードとして検査する)。テスト専用の項目は `mod tests` の中か、`test_support`(core)に置く。cli と converter は、公開を絞ったクレートの中の項目を直接確かめるため、`src/tests/` に置く(例外は cli の `panic_hook.rs` の `mod tests`)。\n- テストの都合で本番のコードを曲げない。テスト専用の引数・`pub`・関数を本番に残さず、流れのテストは公開の入口と差し替え口で書く(インタビュー Q6)。\n- 行カバレッジ 80% を下限とする。CI の `coverage` ジョブが `cargo llvm-cov --fail-under-lines 80` で強制する(テスト専用の補助バイナリは除外)。\n- 主な開発環境の OS は macOS で、テストはローカルの macOS で実行する。他の OS のテストは GitHub Actions の CI(`test`: ubuntu、macos、windows)で確認する。マージ前に CI を通す(インタビュー Q3)。\n- 最小の Rust(1.100.0)でもテストを実行する(`msrv-test`)。\n- 起動の性能(`nfr_perf.rs`)は `startup-bench` で測るが、警告のみで失敗にしない(`STARTUP_BENCH_ENFORCE=false`、`continue-on-error`)。\n- 機能を足す intent でも、test-after と 80% の下限、単体テストと実バイナリを動かす統合テストを続ける(インタビュー Q3)。\n- ステートの中身を調べるテスト(`nfr_content.rs`)は、開始と終了の時刻だけを許す(v0.10.0 の B6 で直した)。それ以外(コマンド・環境変数・出力)は検査する(インタビュー Q7)。"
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
  "input_sha256": "sha256:6e7bf6165603127ba014403c8eb42b69ac579b48e395155547ad4882b83b8ef0",
  "contract_sha256": "sha256:e123f41c4ec8219150e80b00fbb14c929f31d1aac9aa8ef4826cb24cd7d97d56"
}
```

テストの進め方は test-after に従う。各ステップで、補助や分けた関数を作ってから、すぐにそのテストを走らせる。関数の分けは動きを変えない整理なので、既存のテストが「後のテスト」にあたる。plan_profile に並ぶ層(データ、API、画面)は、この作業には無いので扱わない。

## データの形の変更

- 無い。本番の型、ステート、定義の書式、表示は変えない。
- 足す型は、`step.rs` の中の private な構造体 `Attempt` だけ(`entities.md`。出す関数の引数を 7 個以下にするため)。

## ステップ

### Step 1: 準備

- [ ] `unit-test-instructions.md` の全体のコマンドを、変更の前に走らせる。テストの数と `#[test]` の数(1,480)を `code-summary.md` に記録する。
- [ ] 3 つの関数の今の本体の行数(114、109、99)を、ファイルの道具の行番号で確かめて記録する。

### Step 2: 補助に `--await-log <dir> <stem>` を足す(FR1、BR1.1〜BR1.5)

- [ ] `crates/cli/src/bin/conductor-cli-test-helper.rs` に、`functional-spec.md` の 2.1・2.2 のとおりに足す。
  - `--out` の後、モードの前で受け取る。`--out` と一緒なら待たない。
  - 待つのは `say`(`process::exit` の前)と `flood`(flush の後)だけ。
  - `CONDUCTOR_ATTEMPT` を読めなければ、すぐに 1 行を出して 98。
  - 名前の形は `<stem>.<16 文字の時刻>.<試行>.log`。ちょうど 1 つ当たり、大きさが書いたバイト数以上で終わる。10 ms ごと、上限 10 秒、超えたら 1 行を出して 98。
  - 大きさは `std::fs::metadata` だけで読む。
  - 文書コメントの書式の行とモードの表に、待ちの口を書き足す。
- [ ] `cargo build -p conductor-cli --bins --locked` を通す。
- [ ] 上限を手で確かめる(`functional-spec.md` の 3.3 の 3。`unit-test-instructions.md` の「手での確かめ」)。結果(command、終了コード、標準エラーの行、かかった秒数)を `code-summary.md` に書く。
- [ ] コミット: `cli: テスト用の補助に、ログを待つ口を足す`

### Step 3: `binary_log.rs` の 5 つを直す(FR2、BR2.1〜BR2.3)

- [ ] `crates/cli/tests/bin_support/mod.rs` に `helper_command_await(dir, stem, rest)` を足す。形は `helper_command_out` に合わせ、`dir` を単一引用符で囲む。
- [ ] `fr5_2`、`fr5_3`、`fr5_5`、`nfr1_3`、`nfr1_9` を、`functional-spec.md` の 3.2 のとおりに直す。`fr5_5` は、一時ディレクトリを先に作ってからログのある定義を書く(`br5_1` と同じ組み方)。
- [ ] 確かめの行(`assert`)とテストの名前は変えない。`br3_4`、`br5_1`、`br5_4`、`br1_1` は変えない。
- [ ] `cargo test -p conductor-cli --test binary_log --locked` を走らせる。
- [ ] コミット: `cli: binary_log の 5 つのテストが、ログを待つ口を使う`

### Step 4: 仕様書の補助の表(FR3、BR3.1)

- [ ] `docs/spec/rust/11-quality-and-build.md` を、`functional-spec.md` の 5 のとおりに直す(runtime の `--await-log <file>`、cli の `--await-log <dir> <stem>`、`say`・`flood` の行、`runner_log.rs`・`binary_log.rs` の説明)。行番号は目安なので、今の文で場所を確かめる。
- [ ] `cargo test -p conductor-cli --lib --locked -- tests::docs` と `cargo test -p conductor-cli --test spec_numbers --locked` を走らせる。
- [ ] コミット: `docs: 仕様書の補助の表に、ログを待つ口を書き足す`

### Step 5: 判定の順のテストを足す(FR4.4、BR4.6)

- [ ] `crates/cli/tests/flow_pipeline.rs` に、`functional-spec.md` の 4.5 のテスト `最後のジョブの後に合図が立っても_完了を先に判定して_0` を足す。`pipeline p -v` で実行する。
- [ ] `cargo test -p conductor-cli --test flow_pipeline --locked` を走らせ、今のコードで通ることを確かめる。
- [ ] 効くことの確かめ: `pipeline.rs` の `Run` の腕で、完了の判定と合図の判定の順を一時的に入れ替え、このテストが落ちる(143 になる)ことを見る。ファイルの道具で書き戻し、`git diff --stat crates/cli/src` が空であることを確かめる。結果を `code-summary.md` に書く。
- [ ] コミット: `cli: 最後のジョブの後の合図でも完了するテストを足す`

### Step 6: `run_job_with_retry` を分ける(FR4.1、BR4.1、BR4.4、BR4.5)

- [ ] `crates/cli/src/step.rs` に、`functional-spec.md` の 4.2 の `Attempt`、`job_log_dir`、`begin_attempt`、`run_attempt`、`wait_before_retry` を、private で置く。引数はどれも 7 個以下。`#[allow]` は足さない。
- [ ] 中身の行は移すだけにして、時計・書き込み・表示の順を変えない。文書コメントは、元の関数の説明を、それぞれの関数に分けて写す(規則の番号を残す)。
- [ ] 次を走らせる。
  - `cargo test -p conductor-cli --test flow_retry --locked`
  - `cargo test -p conductor-cli --test flow_run --locked`
  - `cargo test -p conductor-cli --test flow_pipeline --locked`
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `run_job_with_retry` の本体が 60 行以下であることを、`cargo fmt` の後の行番号で確かめて記録する。超えたら、止めて報告する(上限を黙って緩めない)。
- [ ] コミット: `cli: run_job_with_retry を分ける`

### Step 7: `Walker::deliver` を分ける(FR4.2、BR4.2、BR4.4、BR4.5)

- [ ] `crates/converter/src/resolve.rs` に、`functional-spec.md` の 4.3 の `deliver_key`、`deliver_val`、`deliver_merge` と、`self` を使わない関数 `merge_maps` を、private で置く。
- [ ] `record` と `error_at` を、段階を書き換える前に呼ぶ順を変えない。重複のときは、`next` を進めて段階を `Idle` にした後に返す。`Value` の `.clone()` を増やさない。`phase.clone()` は 1 回のまま。
- [ ] 次を走らせる。
  - `cargo test -p conductor-converter --locked`
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `git diff` で、`resolve.rs` の `.clone()` の数が増えていないことを確かめる(`grep -c 'clone()'` の前後)。`deliver` の本体が 25 行以下であることを確かめる。結果を記録する。超えたら止めて報告する。
- [ ] コミット: `converter: Walker::deliver を分ける`

### Step 8: `run_pipeline` を分ける(FR4.3、BR4.3、BR4.4、BR4.5)

- [ ] `crates/cli/src/pipeline.rs` に、`functional-spec.md` の 4.4 の `enter_pipeline`、`skip_job`、`run_job_arm`、`interrupt_between_jobs` を、private で置く。腕の関数は `std::ops::ControlFlow<i32, PipelineState>` を返す。`Run` の腕の関数の名前は `run_job_arm` にする(`Runtime::run_job` との読み違いを避ける)。
- [ ] 判定の順(エラーか分類なし → 完了 → 合図)、表示と書き込みの順、削除の文脈を変えない。`Reject` の腕と完了を判定できないときの処理は、中身の行を変えずに残す。
- [ ] 次を走らせる。
  - `cargo test -p conductor-cli --test flow_pipeline --locked`
  - `cargo test -p conductor-cli --test flow_retry --locked`
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `run_pipeline` の本体が 45 行以下であることを確かめて記録する。超えたら止めて報告する。
- [ ] コミット: `cli: run_pipeline を分ける`

### Step 9: 全体と、直ったことの確かめ(FR2.5、BR2.4、BR6.2)

- [ ] `cargo test --workspace --locked` を通す。
- [ ] 次のコマンドを **3 回続けて** 走らせ、各回の結果(通ったか、行カバレッジ)を `code-summary.md` に書く。1 回でも落ちたら、止めて報告する(落ちたテストの名前と失敗の文を含める)。

  ```bash
  cargo llvm-cov --workspace --locked --ignore-filename-regex 'bin/conductor-(cli-)?test-helper' --fail-under-lines 80 --summary-only
  ```

### Step 10: team.md のテストの数(FR5.2、BR5.1)

- [ ] team.md の Testing Posture の `- テストの種類: ` で始まる行の数(core 36、runtime 16、cli 27、converter 2、12・4、1,480)を数え直し、変わった数だけを直す。見込みは `#[test]` が 1,481、ほかは変わらない。ほかの語は変えない。
- [ ] `git diff aidlc/spaces/default/memory/team.md` が、その 1 行だけであることを確かめる。
- [ ] コミット: `aidlc: team.md のテストの数を数え直す`

### Step 11: 版を 0.10.6 にする(FR5.1、BR5.2)

- [ ] `git show --stat f773a91` で範囲を確かめる。同じ 22 ファイルの `0.10.5` を `0.10.6` にする。`Cargo.lock` は、4 つのクレートの版の行だけを直す。
- [ ] 次の 4 つを通す。
  - `cargo build --locked`
  - `cargo test --workspace --locked`
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] コミット: `版を 0.10.6 にする`

### Step 12: まとめと記録

- [ ] `code-summary.md` に次のことを書く。
  - 変えたファイルとコミット
  - 手での確かめ(98)の結果
  - 判定の順のテストの効くことの確かめ
  - 3 つの関数の分けた後の本体の行数と、出した関数の引数の数
  - `.clone()` の数の前後
  - 3 回の計測の結果とテストの数
  - 残した事項(`windows_demo.rs` の場面 15、`signals_real.rs:64`、`run_individual`、`report/messages.rs`)
- [ ] `traceability.json` を書く。形は v0.10.5 と同じで、`upstream_ids` には FR・NFR・BR を入れる。`aidlc engine sensor-traceability` で pass になることを確かめる。
