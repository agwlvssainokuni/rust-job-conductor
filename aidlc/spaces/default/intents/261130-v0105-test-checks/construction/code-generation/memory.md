<!-- INVARIANT: examples are single-line HTML comments so a fresh template parses to total=0 (MEMORY_EMPTY). Do NOT un-comment or split across lines. t100 guards this. -->
> This file is kept up to date automatically while the stage runs.

## Interpretations
<!-- example: 2026-05-29T10:14:32Z — chose REST over GraphQL; the consuming team only needs CRUD, revisit if subscriptions land -->
- 2026-11-30T22:11:22Z — `--await-log` で数えるバイトは、`echo` の `println!` の行と改行、`streams` の `write_all` と flush が成功した行とした。`--out` と一緒のときは選択肢を捨てて待たない(R-01)。
- 2026-11-30T22:11:22Z — `parse_state` を `mod tests` に移すとき、中の項目なので `#[cfg(test)]` の属性だけを外した。本体と文書コメントは変えていない。

## Deviations
<!-- example: 2026-05-29T10:14:32Z — skipped the optional caching layer the stage prose suggested; the dataset is small enough that it adds risk -->
- 2026-11-30T22:11:22Z — B-1 の #15 で、設計の 6.2 に無い R08・L08 の「### 4.8 変換の誤り」の表を決まった場所に足した。#16 の全体の探しの手がかりに「`command` の誤り」を足した。どちらも違う数を逃がさない向きの調整で、code-summary.md の付録 A に書いた。
- 2026-11-30T22:11:22Z — B-2 の効くことの確かめの後、失敗の文の見出しの末尾の空白を除いた(確かめの行は変えていない)。

## Tradeoffs
<!-- example: 2026-05-29T10:14:32Z — picked TDD over BDD this run; the team is unit-first and the domain is well-understood -->

## Open questions
<!-- example: 2026-05-29T10:14:32Z — confirm the retention window with compliance before the next stage hardens the schema -->
- 2026-11-30T22:11:22Z — R-02: Windows で `metadata` の大きさが追い付かず `--await-log` が上限に当たるかは、CI の windows で初めて分かる。当たったら Build and Test の失敗の手順で、`seek(SeekFrom::End(0))` に替える。
