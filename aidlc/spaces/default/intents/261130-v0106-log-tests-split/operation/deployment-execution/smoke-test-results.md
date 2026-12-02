# smoke test の結果: v0.10.6

出典: `deployment-log.md`、`operation/deployment-pipeline/deployment-strategy.md` の smoke test、`release.yml` の run 46924973941。

| 確かめ | どこで | 結果 |
|---|---|---|
| `build` のジョブが、展開したバイナリの `--version` を確かめる(Linux musl、Apple Silicon、Windows の 3 つ) | `release.yml` 46924973941 | 3 つとも成功した。Linux は静的リンクも確かめた |
| Intel macOS | — | 動くかは確かめていない(クロスビルドのため。注記に書いた) |
| 下書きから `conductor-0.10.6-aarch64-apple-darwin.tar.gz` を取ってきて、`SHA256SUMS` と照合する | 手元の macOS(Apple Silicon) | `OK` |
| 展開した `conductor --version` | 手元の macOS | `conductor 0.10.6` |
| アーカイブの中身 | 手元の macOS | `conductor` と `LICENSE` の 2 つだけ。テスト専用の補助バイナリは入っていない(project.md の Forbidden) |

判定: 合格。
