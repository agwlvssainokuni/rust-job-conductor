# 機能の設計: 質問

要件(`requirements.md`)は承認済みです。承認のときに、レビューの指摘 R-01〜R-05 を直すと決めました。この文書には、そのうち人の判断が要るものだけを質問として載せます。ほかは設計の文書に直接書きます。

## 設計の中で確かめた事実(R-05)

core と runtime のうち、`mod tests` を持つ 28 ファイル(core 16、runtime 12)を機械で調べました。結果は次のとおりです。
- どのファイルでも、`mod tests` はファイルの最後の項目でした。
- 例外が 2 つありました。
  - `crates/core/src/lib.rs:97-98` の `#[cfg(test)] mod test_support;`。単体テストの補助で、`mod tests` ではありません。
  - `crates/runtime/src/state/reader.rs:187-190` の `#[cfg(test)] fn parse_state`。テストのときだけ組み立てる関数で、本番の関数の並びの途中にあります。

runtime の `nfr_source.rs` は、ファイルの最初の `#[cfg(test)]` より前だけを「本番のコード」として検査します(`production_part`)。そのため、`reader.rs` の 191〜391 行は、本番のコードなのに、`.unwrap()`・`panic!(` などの検査から外れています。

## Q1. [設計] `reader.rs` のテスト専用の関数 `parse_state`

A. `parse_state` を `reader.rs` の `mod tests` の中に移す。あわせて、決まりに「テスト専用の項目は `mod tests` の中か、`test_support` に置く」と書く。191〜391 行が検査に戻る。変えるのはテストのときだけ組み立てるコードで、本番の動きは変わらない
B. 動かさない。決まりに例外として書くだけにする
X. Other (please specify)

[Answer]: A

## Q2. [設計] A-1 の直りを確かめる回数(R-01)

`br4_1` が落ちたのは、ワークスペース全体のカバレッジの計測を走らせたときだけです。1 回の計測には、手元で約 3〜4 分かかります。

A. 直した後に、手元でワークスペース全体の計測を 5 回続けて走らせ、1 度も落ちなければ合格とする(約 20 分)。CI の `coverage` も通す
B. 3 回続けて(約 12 分)
C. 10 回続けて(約 40 分)
X. Other (please specify)

[Answer]: A

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- `reader.rs` のテスト専用の関数 `parse_state` を、`mod tests` の中に移す。あわせて、team.md の置き場所の決まりに「テスト専用の項目は `mod tests` の中か、`test_support` に置く」を足す(Q1 A)。
- A-1 の直りは、手元でワークスペース全体のカバレッジの計測を 5 回続けて通し、CI の `coverage` も通ったことで確かめる(Q2 A、R-01)。
- 設計の文書に直接書くことは、次のとおり。
  - 補助のバイナリの新しいモード: 待つ上限、待ちが尽きたときに失敗として終わり、何を待っていたかを出すこと、Windows でのファイルの読み直し(R-02)
  - `--help` の全文の合否を 3 つにし、4 つの全文が今 `USAGE` と一致していることを前提として書くこと(R-03)
  - team.md のテストの数を、行番号でなく文の見出しで指し、数え直す数と数え方を書くこと(R-04)
  - 置き場所の決まりの前提として、R-05 で確かめた結果を書くこと

- Looks correct
- Request changes

[Answer]: Looks correct
