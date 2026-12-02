# 配る作業の記録: v0.10.6

出典: `deployment-execution-questions.md`(Q1 は A、Q2 は A、Q3 は A。まとめは確かめ済み)、`operation/deployment-pipeline/` の `deployment-strategy.md`・`cd-config.md`・`rollback-runbook.md`。

## 手順と結果(2026-12-03)

| 順 | 行ったこと | 誰が | 結果 |
|---|---|---|---|
| 1 | `main` を bac156ab まで push した | 人 | `origin/main` と一致した |
| 2 | `main` の CI 46924511746 が通ったことを確かめた | AI | 12 のジョブがすべて成功 |
| 3 | bac156ab に軽量のタグ `v0.10.6` を付けて push した | AI(人の頼み) | 成功 |
| 4 | `release.yml` の run 46924973941 を見届けた | AI | すべてのジョブが成功した(`verify-tag`、`checks` の 12、`build` の 4、`draft-release`) |
| 5 | 下書きの成果物を確かめた | AI | 4 つのアーカイブと `SHA256SUMS` がそろっていた。下書きで、prerelease ではない |
| 6 | 下書きの注記に変更点を書き足した(`gh release edit --notes-file`) | AI(Q2 A) | 下書きのまま |
| 7 | 公開する | 人(Q3 A) | 人が下書きを確かめてから行う |

## Q1 の答えとの違い

- Q1 の答えは A(人がタグを付けて push する)だった。
- 順 3 は、`main` の CI の成功を知らせた後に、人から「タグをつけてpushしてください」と頼まれ、AI が行った。付けたコミットは、CI が通った `origin/main` の先頭(bac156ab)と同じ。

## 戻し方

- `rollback-runbook.md` のとおりに戻す。
- 公開の前なら、下書きとタグを消して付け直す。
- 公開の後なら、v0.10.5 のリリースに戻せる。
