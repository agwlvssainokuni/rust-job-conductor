## Review

**Verdict:** READY
**Reviewer:** aidlc-architecture-reviewer-agent
**Iteration:** 1
**Verdict Dictated:** no
**Date:** 2026-11-30T21:52:40Z

### Findings

| ID | Severity | Location | Finding | Required action | Status |
|---|---|---|---|---|---|
| R-01 | Minor | aidlc/spaces/default/intents/261130-v0105-test-checks/construction/functional-design/functional-spec.md > 2.1 補助のバイナリの新しい選択肢 `--await-log <path>` | 「書いた合計のバイト数は、補助のバイナリが書くたびに数える」の対象が曖昧。補助の `echo` は、`--out` があれば `emit` がファイル(`--out` のパス)へ書き、なければ `println!` で標準出力へ書く(`conductor-test-helper.rs` の `emit`)。`--await-log` と `--out` を一緒に使うと、`--out` への書き込みまで数えて、ログのファイルの大きさに永久に届かず、10 秒後に終了コード 98 になる。また `emit` は `Fn` のクロージャで、数えるには `Cell` などが要る。現在のテスト(`helper()` は `--out` なし)では起きない。確かめた結果、runtime の経路では、写すスレッドが端末へ書いた後、バッファの無い `File` へ `write_all` するので、ファイルの大きさは書いたバイト数に追い付く。この点の設計は成り立つ。 | 数えるのは標準出力と標準エラーに書いたバイトだけと明記する。`--out` が付いたら `--await-log` を使わない(または数えない)と決めて書く。 | New |
| R-02 | Minor | aidlc/spaces/default/intents/261130-v0105-test-checks/construction/functional-design/functional-spec.md > 2.1 と 2.3 の 4(Windows、上限の確かめ) | Windows で、runtime が開いたままのファイルに対する `std::fs::metadata` の大きさが最新かどうかは、設計の中では確かめられない(読んだ範囲に根拠が無く、手元は macOS)。2.3 の手での確かめ(上限、終了コード 98)も手元の OS だけ。さらに、`--await-log` が保つのはログの内容の完全さだけで、子の終了後の `DRAIN_LIMIT`(2 秒、`runner.rs` の `wait_copiers`)の間に写すスレッドが EOF を読むことは保てない。負荷が極端だと `output_cut_short` が残りうる。2.3 の 5 回の計測が、その残りを見る唯一の確かめになる。 | Windows で古い大きさが返る場合に備え、落ちたときは CI の Windows の結果を見て、`metadata` ではなくファイルを開いて `seek(End)` で大きさを読む形へ直すと、`code-summary.md` の注意に書く。 | New |

### Validation Tool Results

| Tool | Result | Interpretation |
|---|---|---|
| コードの確認(1: `runner.rs` の `copy_stream`、`Shared::write_file`、`open_log_file`) | 端末へ書いた直後に、同じ塊を `write_all` でファイルへ書く。ファイルは `BufWriter` ではない。ログの先頭のパスは、新しい一時ディレクトリでは `<id>.<TIME>.1.log`(`-2` にならない) | `--await-log` は、子の終了の前に出力がログに入り切る。補助が書いたバイト数と大きさは一致する(改行の変換なし、`\n` をそのまま書く) |
| コードの確認(2: `runner_log.rs` の `br4_4` の 2 つ) | 1 つ目は `exit 7`(出力なし、ファイルは空)。2 つ目は `helper_command(&out, "sleep 25")` で `--out` のファイルへ書き、標準出力には何も書かない | 変えない判断は正しい。写すスレッドの仕事は EOF だけ。`orphan`(`br4_5`)は 2 秒の待ち切りを確かめるテストで、対象外のまま正しい |
| コードの確認(3: `reader.rs` を `rg` と `grep -nE` で確認) | `#[cfg(test)]` は 187 行(`parse_state`)と 393 行(`mod tests`)の 2 つだけ。191〜392 行に `.unwrap()`、`.expect(`、`panic!(`、`unreachable!(`、`todo!(`、`unimplemented!(` は 0 件。`parse_state` を呼ぶのは `reader.rs` の `mod tests` の中だけ(ほかのファイルからの参照は 0 件) | 動かした後の `nfr_source.rs` の `production_part` の検査で落ちる行は無い。移動で、ほかのファイルが壊れることも無い。行番号は、動かすと 4 行ずれる(目安) |
| 6.2 の決まった場所(R10、R08、R09、R02、R04、R12 と L04、L06、L08、L09、L10、L12 を `grep -nE`) | R10 は 137、139、141、181、222 行、L10 は 154、156、158、194、232 行、L06 は 616 行(「下の 5 種」)、R04 は 10、107 行、L04 は 8、125 行、R12 は 254 行、L12 は 280 行に、決まった語がある。R08 は 4.2、4.4、4.5、L08 は 4.2、4.4、4.5 の見出しがある。R02 は 157 行、R09 は 303 行、L09 は 400 行(「種類(6 種):」) | 全件、実在する |
| 7.2 の `## 8.` 以下の見出し(`grep -nE`) | R08 は 519 行に `## 8. 使い方(`--help`)全文`、523 行に `### 8.1 英語`、564 行に `### 8.2 日本語`。L08 は 544、548、589 行。`## 8. ` を含む行はほかに無い。最初のブロックは `` ```text `` | 全件、実在する |
| 6.2 のうち「`サブコマンドは N つ。`」 | R12 254 行は `(v0.9.0 以降)サブコマンドは 8 つ。`、L12 280 行も同じ形 | 決まった語に当たる |
| R-05 の前提(`mod tests` の位置) | core と runtime に `^mod tests` を持つファイルは 28(`rg -l`)。`#[cfg(test)]` を含むファイルは 29(`test_support` を含む `lib.rs` を加えた数) | 設計の 28 と 2 つの例外(`lib.rs` の `test_support`、`reader.rs` の `parse_state`)に合う |

### Summary

5 点とも、コードと仕様書で確かめた。設計は成り立つ。残るのは、`--await-log` が数えるバイトの範囲の書き方と、Windows と極端な負荷での残りの見方の 2 つで、どちらも Minor。実装を止めるものではない。
