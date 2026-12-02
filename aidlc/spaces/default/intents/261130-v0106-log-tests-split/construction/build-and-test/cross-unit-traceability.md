# 要件の追跡: v0.10.6

出典: `requirements.md`、`construction/code-generation/traceability.json`、`code-summary.md`、`test-results.md`。Units は無いので、要件と作業・テストを直接つなぐ。

## 判定: 合格

| 要件 | 満たしたもの | 確かめ |
|---|---|---|
| FR1.1〜FR1.5 | a7e7ae66(`--await-log <dir> <stem>`) | 手での上限の確かめ(98 の 2 通り)、CI の 3 つの OS |
| FR2.1・FR2.2 | 04dadea2(`binary_log` の 5 つ、`fr5_5` の定義を 2 つに分けた) | `binary_log` 9 passed、3 回の計測、CI |
| FR2.3・FR2.4 | 4 つのテストと本番は差分なし(`DRAIN_LIMIT` はそのまま) | `git diff`、コード生成のレビュー |
| FR2.5 | 3 回の計測、CI の `coverage` | `test-results.md` |
| FR3.1・FR3.2 | c8f3a150(rust 版の補助の表。language-agnostic 版は補助の名前を書いていない) | `tests::docs` 23 passed、`spec_numbers` 19 passed |
| FR4.1 | c952117a(`run_job_with_retry` 114 → 50 行) | `flow_retry` 33、`flow_run` 68 passed |
| FR4.2 | c253ea28(`Walker::deliver` 109 → 25 行) | converter のテストすべて passed |
| FR4.3 | 438e66fb(`run_pipeline` 99 → 37 行) | `flow_pipeline` 42 passed |
| FR4.4 | ec03bd2a(判定の順のテスト)と、上の 3 つ | 順を入れ替えると 143 で落ちることを確かめた |
| FR4.5 | 出した関数はすべて private、同じモジュール | コード生成のレビュー |
| FR5.1 | 41be5e89(版を 0.10.6 にする。f773a91 と同じ 22 ファイル) | `conductor --version` |
| FR5.2 | c68865f3(`#[test]` 1,480 → 1,481) | 実測の 1,481 |
| NFR1〜NFR6 | 上のすべて | `build-and-test-summary.md` の Target Verification Matrix |

## 覆われていない要素

- 無い。
