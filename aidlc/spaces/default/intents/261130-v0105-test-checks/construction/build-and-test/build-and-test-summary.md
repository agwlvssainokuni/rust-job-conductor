# ビルドとテストのまとめ: v0.10.5

出典:
- `construction/code-generation/code-generation-plan.md`(Testing Contract、R-01・R-02、付録 B)
- `unit-test-instructions.md`、`code-summary.md`
- 要件(`requirements.md` の FR1〜FR7、NFR1〜NFR6)
- project.md の Mandated と Forbidden
- `build-instructions.md`、`test-results.md`

## 全体の状態と前提

- ビルドは成功した。
- テストは、手元で 1,457 passed、0 failed、1 ignored だった。CI 46528613790 では、12 のジョブがすべて成功した。
- この版でしたこと:
  - テスト用の補助に `--await-log` を足した(A-1)
  - `runner_log` の 3 つのテストを直した(A-1)
  - `parse_state` を `mod tests` に移した(A-2)
  - 試行の理由を名前で突き合わせるようにした(A-4)
  - 数の検査を 7 つ足した(B-1)
  - `--help` の全文のテストを足した(B-2)
  - team.md の 3 か所を直した
  - 版を 0.10.5 にした
- 本番の動きは変えていない。
- Test Strategy は Minimal、scope は refactor。

## テストの種類

| 種類 | この作業で足したもの・直したもの |
|---|---|
| 統合テスト(文書とソースの突き合わせ) | `spec_numbers.rs` に 7 つの数を足した(計 19)。試行の理由は名前で突き合わせる形にした |
| 単体テスト(文書) | `docs.rs` に `--help` の全文のテストを 1 つ足した |
| 統合テスト(ログの写し) | `runner_log.rs` の 3 つを、`--await-log` を使う形にした。確かめる性質は変えていない |
| テスト用の補助 | `conductor-test-helper` に `--await-log` を足した(配布しない) |

## カバレッジ

- プロジェクト全体の行カバレッジは 98.25%(下限は 80%)。Units は無い。

## Target Verification Matrix

| Target ID | Source | Expected | Actual | Evidence | Owning Stage | Verdict |
|---|---|---|---|---|---|---|
| T-FLAKE | FR1.4、R-01(要件) | 負荷をかけた計測を 5 回続けて通す。CI の `coverage` も通る | 5 回とも通った。CI の `coverage` も成功 | `test-results.md`、CI 46528613790 | build-and-test | Met |
| T-AWAIT | FR1.1、R-02 | `--await-log` が 3 つの OS で上限に当たらない。上限に当たったら 98 で終わる | CI の 3 つの OS で通った。手で 98 を確かめた | `code-summary.md`、CI | build-and-test | Met |
| T-NOPROD | NFR1、NFR2、FR1.3 | 本番の差分は版だけ。`DRAIN_LIMIT` は変えない | 一致(補助、`reader.rs` の `mod tests`、版だけ) | コード生成のレビュー | build-and-test | Met |
| T-SRC | FR2.1 | `reader.rs` の本番のコードが検査に戻り、通る | runtime の `nfr_source` が 5 passed | `test-results.md` | build-and-test | Met |
| T-REASON | FR4 | 試行の理由を名前で突き合わせ、名前を変えると落ちる | 通り、名前を変えると落ちた | `code-summary.md` | build-and-test | Met |
| T-NUM | FR5 | 7 つの数が仕様書と実装で一致し、数をずらすと落ちる | 19 passed、3 通りのずらしでどれも落ちた | `code-summary.md` | build-and-test | Met |
| T-HELP | FR6 | 4 つの全文が `USAGE` と一致し、1 文字ずらすと落ちる。Windows でも通る | 通り、ずらすと落ちた。CI の windows で通った | `code-summary.md`、CI | build-and-test | Met |
| T-TEAM | FR2.2、FR3.2、FR7.2 | team.md の差分が付録 B の 3 か所だけ。数が実測と合う | 一致(`#[test]` 1,480) | 5ef91f3、2d0561b、コード生成のレビュー | build-and-test | Met |
| T-SUITE | Testing Contract の scope_floor | 既存のテストがすべて通る | 1,457 passed、0 failed | `test-results.md` | build-and-test | Met |
| T-COV | project.md Mandated | 行カバレッジ 80% 以上 | 98.25% | `test-results.md`、CI | build-and-test | Met |
| T-LINT | project.md Mandated | fmt と clippy が通る | どちらも exit 0 | `test-results.md` | build-and-test | Met |
| T-DEP | NFR4 | 依存を足さない | package 46 | `test-results.md` | build-and-test | Met |
| T-MSRV | project.md Mandated | 1.100 でビルドとテストが通る | `msrv-test` が成功 | CI | build-and-test | Met |
| T-VER | FR7.1 | 版が 0.10.5。3852f7a と同じ 22 ファイル | `conductor 0.10.5` | f773a91 | build-and-test | Met |
| T-CI | project.md Mandated | CI のすべてのジョブが通る | 12 のジョブがすべて成功 | CI 46528613790 | build-and-test | Met |

## 準備の度合い

- build-ready: はい
- test-ready: はい(手元と CI の両方)
- deployment-ready: はい(版は 0.10.5)

## 残っていること・限り

- `--await-log` が保証するのは、ログの中身がそろうことだけ。子が終わった後の 2 秒の間に写すスレッドが EOF を読むことまでは保証しない。極端な負荷では、まだ落ちうる。5 回の計測と CI では起きなかった。
- `ATTEMPT_REASONS` は固定の並び。試行の理由を足すときは、並びと仕様書を一緒に直す(コード生成のレビューの R-01)。
- 後の候補として残すもの:
  - cli の `binary_log.rs` の同じ形のテスト
  - 長い関数の分割
