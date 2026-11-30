# 配る作業の記録: v0.10.5

出典: `deployment-execution-questions.md`(Q1 は B、Q2 は A、Q3 は A。まとめは確かめ済み)、`operation/deployment-pipeline/` の `deployment-strategy.md`・`cd-config.md`・`rollback-runbook.md`。

## 手順と結果(2026-12-01)

| 順 | 行ったこと | 誰が | 結果 |
|---|---|---|---|
| 1 | `main` を ca31b30 まで push した | 人 | `origin/main` と一致した |
| 2 | `main` の CI 46530375589 が通ったことを確かめた | AI | 成功 |
| 3 | ca31b30 に軽量のタグ `v0.10.5` を付けて push した | AI(人の頼み。Q1 B) | 成功 |
| 4 | `release.yml` の run 46530765974 を見届けた | AI | すべてのジョブが成功した |
| 5 | 下書きの成果物を確かめた | AI | 4 つのアーカイブと `SHA256SUMS` がそろっていた。下書きで、prerelease ではない |
| 6 | 下書きの注記に変更点を書き足した(`gh release edit --notes-file … --draft=true`) | AI(Q2 A) | 下書きのまま |
| 7 | 公開する | 人(Q3 A) | 人が下書きを確かめてから行う |

## 戻し方

- `rollback-runbook.md` のとおりに戻す。
- 公開の前なら、下書きとタグを消して付け直す。
- 公開の後なら、v0.10.4 のリリースに戻せる。
