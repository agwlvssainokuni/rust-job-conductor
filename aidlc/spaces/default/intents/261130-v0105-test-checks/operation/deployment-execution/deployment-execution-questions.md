# Deployment Execution の質問: v0.10.5

出典:
- `operation/deployment-pipeline/deployment-strategy.md`
- `operation/deployment-pipeline/cd-config.md`
- `operation/deployment-pipeline/rollback-runbook.md`
- team.md の Deployment と Way of Working
- project.md の Mandated
- v0.10.4 の Deployment Execution の記録

いまの `main` には、`origin/main` にまだ無いコミットがある。どれも `aidlc/` の中の記録のコミット。

`verify-tag` が確かめるので、タグは `main` の上の push 済みのコミットに付ける必要がある。

## Q1. `main` の push と、タグ `v0.10.5` を付けて push するのは誰か

A. 人が `main` を push し、CI の成功を待ってから、人がタグを付けて push する
B. 人が `main` を push する。CI の成功を AI が確かめ、人の頼みで AI がタグを付けて push する(v0.10.0〜v0.10.4 と同じ)
X. Other (please specify)

[Answer]: B(v0.10.4 と同じ。人の答え 2026-11-28 の慣行)

## Q2. 下書きの注記に変更点を足すか

A. 足す(中身は `deployment-strategy.md` の手順 4)。公開はしない
B. 足さない(自動の注記のまま)
X. Other (please specify)

[Answer]: A(v0.10.0〜v0.10.4 の慣行)

## Q3. 公開するのは誰か

A. 人が下書きを確かめてから公開する
B. AI が公開する
X. Other (please specify)

[Answer]: A(project.md の Mandated、team.md の Deployment)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- 人が `main` を push する。AI は `main` の CI が成功したことを確かめてから、人の頼みでタグ `v0.10.5` を最新のコミットに付けて push する(Q1 B)。
- AI は `release.yml` の 4 つのジョブの成功と、成果物(4 つと `SHA256SUMS`)を確かめる。そのうえで、下書きの注記に「動きは v0.10.4 と同じ。テストと検査を整えた」ことを書き足す。公開はしない(Q2 A)。
- 公開は、人が下書きを確かめてから行う(Q3 A)。

- Looks correct
- Request changes

[Answer]: Looks correct
