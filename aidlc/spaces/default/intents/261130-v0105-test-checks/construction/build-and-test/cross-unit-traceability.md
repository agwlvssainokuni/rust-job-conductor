# 要件の追跡: v0.10.5

出典: `requirements.md`、`construction/code-generation/traceability.json`、`code-summary.md`、`test-results.md`。Units は無いので、要件と作業・テストを直接つなぐ。

## 判定: 合格

| 要件 | 満たしたもの | 確かめ |
|---|---|---|
| FR1.1 | 36612f5(`--await-log`) | 手での上限の確かめ、CI の 3 つの OS |
| FR1.2 | 10810ac(`runner_log` の 3 つ) | `runner_log` 8 passed |
| FR1.3 | 本番の差分なし(`DRAIN_LIMIT` はそのまま) | コード生成のレビュー |
| FR1.4 | 5 回の計測、CI の `coverage` | `test-results.md` |
| FR2.1・FR2.2 | f0bdc92(`parse_state`)、5ef91f3(team.md) | runtime の `nfr_source`、`git diff` |
| FR3.1・FR3.2 | 5ef91f3(team.md の `#[allow]`) | `git diff` |
| FR4.1・FR4.2 | 65d4b3f(試行の理由の名前) | `spec_numbers`、名前のずらし |
| FR5.1〜FR5.3 | bec4c5f(7 つの数) | `spec_numbers` 19 passed、3 通りのずらし |
| FR6.1・FR6.2 | e89ec1c(`--help` の全文) | `tests::docs`、ずらし、CI の windows |
| FR7.1 | f773a91(版を 0.10.5 にする) | `conductor --version` |
| FR7.2 | 2d0561b(テストの数) | 実測の 1,480 |
| NFR1〜NFR6 | 上のすべて | `build-and-test-summary.md` の Target Verification Matrix |

## 覆われていない要素

- 無い。
