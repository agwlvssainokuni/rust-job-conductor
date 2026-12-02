# 健全性の確かめ: v0.10.6

出典: `deployment-log.md`、`smoke-test-results.md`、`construction/build-and-test/build-and-test-summary.md`。

## 対象

この製品は単一バイナリの CLI で、常に動いているサービスはありません。そのため、リリースの成果物と CI の結果で確かめます。

## 結果

| 項目 | 状態 | 根拠 |
|---|---|---|
| `main` の CI | 成功 | 46924511746(bac156ab) |
| リリースの流れ | 成功 | 46924973941(すべてのジョブ) |
| 成果物 | そろっている(4 つと `SHA256SUMS`) | `gh release view v0.10.6` |
| 版 | 0.10.6 | 取ってきた `conductor --version` |
| 動きの互換 | v0.10.5 と同じ | 要件の NFR1。本番のコードで変えたのは、3 つの関数の分けと版だけ |
| リリースの状態 | 下書き | 公開は人が行う |

## 見張り

- 利用者からの連絡は、GitHub の Issues で受けます。
- 不具合が見つかったら、`rollback-runbook.md` の「公開の後」の手順に従います。
