# ビルドとテストのまとめ: v0.10.6

出典:
- `construction/code-generation/code-generation-plan.md`(Testing Contract)
- `unit-test-instructions.md`、`code-summary.md`
- 要件(`requirements.md` の FR1〜FR5、NFR1〜NFR6)
- 機能の設計(`functional-spec.md`、`rules.md`)
- project.md の Mandated と Forbidden
- `build-instructions.md`、`test-results.md`

## 全体の状態と前提

- ビルドは成功した。
- テストは、手元で 1,458 passed、0 failed、1 ignored だった。CI 46923101522 では、12 のジョブがすべて成功した。
- この版でしたこと:
  - cli のテスト用の補助に `--await-log <dir> <stem>` を足した(FR1)
  - `binary_log.rs` の 5 つのテストを直した(FR2)
  - 仕様書の補助の表を書き足した(FR3)
  - `run_job_with_retry`、`Walker::deliver`、`run_pipeline` を分け、判定の順を守るテストを 1 つ足した(FR4)
  - team.md のテストの数を直し、版を 0.10.6 にした(FR5)
- 本番の動きは変えていない。
- scope は refactor。

## テストの種類

| 種類 | この作業で足したもの・直したもの |
|---|---|
| 統合テスト(実バイナリ、ログ) | `binary_log.rs` の 5 つを、`--await-log` を使う形にした。テストの名前と確かめの行は変えていない |
| 統合テスト(流れ) | `flow_pipeline.rs` に、判定の順のテストを 1 つ足した |
| テスト用の補助 | `conductor-cli-test-helper` に `--await-log` を足した(配布しない) |
| 既存のテスト | 3 つの関数の分けを、`flow_retry`、`flow_run`、`flow_pipeline`、converter のテストで確かめた |

## カバレッジ

- プロジェクト全体の行カバレッジは 98.26%(下限は 80%)。Units は無い。

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| T-AWAIT | FR1.1〜FR1.5 | `--await-log` が 3 つの OS で上限に当たらない。上限や試行の番号の誤りでは 98 で終わる | CI の 3 つの OS で通った。手で 98 を 2 通り確かめた | `code-summary.md`、CI 46923101522 | build-and-test | Met |
| T-FLAKE | FR2.5 | 計測を 3 回続けて通す。CI の `coverage` も通る | 3 回とも通った。CI の `coverage` も成功 | `test-results.md`、CI | build-and-test | Met |
| T-LOGTEST | FR2.1〜FR2.3 | 5 つが待ちの口を使い、名前と確かめの行は変えない。ほかの 4 つは変えない | `binary_log` 9 passed、`assert` の行に差分なし | 04dadea2、コード生成のレビュー | build-and-test | Met |
| T-DOC | FR3 | 仕様書の補助の表が実装と合い、文書のテストが通る | `tests::docs` 23、`spec_numbers` 19 passed | c8f3a150 | build-and-test | Met |
| T-SPLIT | FR4.1〜FR4.3、BR(行数) | 本体の行数が 60・25・45 以下。出した関数の引数は 7 個以下、`#[allow]` なし | 50・25・37。引数は最大 7 | `code-summary.md` | build-and-test | Met |
| T-ORDER | FR4.4 | 判定の順を入れ替えると、足したテストが落ちる | 143 で落ちた。戻して通った | `code-summary.md` の Step 5 | build-and-test | Met |
| T-NOPROD | NFR1、NFR2、FR2.4、FR4.5 | 本番の差分は 3 つの関数の分けと版だけ。公開の範囲を変えない。`DRAIN_LIMIT` は変えない | 一致(出した関数はすべて private) | コード生成のレビュー | build-and-test | Met |
| T-TEAM | FR5.2 | team.md の差分は 1 行。数が実測と合う | 一致(`#[test]` 1,481) | c68865f3 | build-and-test | Met |
| T-SUITE | NFR1 | 既存のテストがすべて、名前と期待を変えずに通る | 1,458 passed、0 failed | `test-results.md` | build-and-test | Met |
| T-COV | project.md Mandated | 行カバレッジ 80% 以上 | 98.26% | `test-results.md`、CI | build-and-test | Met |
| T-LINT | project.md Mandated | fmt と clippy が通る | どちらも exit 0 | `test-results.md`、CI の `lint` | build-and-test | Met |
| T-DEP | NFR4 | 依存を足さない | package 46 | `test-results.md` | build-and-test | Met |
| T-MSRV | project.md Mandated | 1.100 でビルドとテストが通る | `msrv-test` が成功 | CI | build-and-test | Met |
| T-VER | FR5.1 | 版が 0.10.6。f773a91 と同じ 22 ファイル | `conductor 0.10.6` | 41be5e89 | build-and-test | Met |
| T-CI | project.md Mandated、NFR5 | CI のすべてのジョブが通る(windows を含む) | 12 のジョブがすべて成功 | CI 46923101522 | build-and-test | Met |

## 準備の度合い

- build-ready: はい
- test-ready: はい(手元と CI の両方)
- deployment-ready: はい(版は 0.10.6)

## 残っていること・限り

- `--await-log` が保証するのは、ログの中身がそろうことだけ。子が終わった後の 2 秒の間に写すスレッドが EOF を読むことまでは保証しない。極端な負荷では、まだ落ちうる。3 回の計測と CI では起きなかった。
- 後の候補として残すもの:
  - `windows_demo.rs` の場面 15 と `signals_real.rs:64` にある、同じ 2 秒の前提
  - `run.rs` の `run_individual` の分割
  - `report/messages.rs` の分割
