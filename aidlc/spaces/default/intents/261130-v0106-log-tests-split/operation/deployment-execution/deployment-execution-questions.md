# Deployment Execution の質問: v0.10.6

出典:
- `operation/deployment-pipeline/deployment-strategy.md`
- `operation/deployment-pipeline/cd-config.md`
- `operation/deployment-pipeline/rollback-runbook.md`
- team.md の Deployment と Way of Working
- project.md の Mandated
- v0.10.5 の Deployment Execution の記録

いまの `main` には、`origin/main` にまだ無いコミットがある。どれも `aidlc/` の中の記録のコミット。

`verify-tag` が確かめるので、タグは `main` の上の push 済みのコミットに付ける必要がある。

## Q1. `main` の push と、タグ `v0.10.6` を付けて push するのは誰か

A. 人が `main` を push し、CI の成功を待ってから、人がタグを付けて push する
B. 人が `main` を push する。CI の成功を AI が確かめ、人の頼みで AI がタグを付けて push する(v0.10.0〜v0.10.5 と同じ)
X. Other (please specify)

[Answer]: A(人の答え)

## Q2. 下書きの注記に変更点を足すか

A. 足す(中身は `deployment-strategy.md` の手順 4)。公開はしない
B. 足さない(自動の注記のまま)
X. Other (please specify)

[Answer]: A(人の答え)

## Q3. 公開するのは誰か

A. 人が下書きを確かめてから公開する
B. AI が公開する
X. Other (please specify)

[Answer]: A(人の答え)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- 人が `main` を push し、CI の成功を待ってから、人がタグ `v0.10.6` を最新のコミットに付けて push する。AI はタグを付けず、push もしない(Q1 A)。
- タグの push の後、AI は `release.yml` の 4 つのジョブの成功と、成果物(4 つと `SHA256SUMS`)を確かめる。そのうえで、下書きの注記に「動きは v0.10.5 と同じ。ログのテストを安定させ、長い関数を 3 つ分けた」ことを書き足す。公開はしない(Q2 A)。
- 公開は、人が下書きを確かめてから行う(Q3 A)。

- Looks correct
- Request changes

[Answer]: Looks correct
