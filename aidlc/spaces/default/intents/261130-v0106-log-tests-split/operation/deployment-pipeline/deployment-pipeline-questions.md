# Deployment Pipeline の質問: v0.10.6

出典:
- team.md の Deployment と Way of Working
- project.md の Mandated と Forbidden
- `.github/workflows/release.yml`(v0.10.5 から変わっていない。最後に変えたのは 8cd1ba0)
- 要件(`requirements.md` の FR5.1 と NFR1)
- v0.10.5 の Deployment Pipeline の記録

どの問いも、次の 3 つで答えが決まる。答えと出典を残し、まとめを人に確かめてもらう。
- チームが確かめた慣行
- 今の `release.yml`
- 承認済みの要件

## Q1. 配る先(環境)はどこか

A. 1 つ(利用者の手元)。GitHub の Releases にバイナリを置く。ステージングは無い
B. ステージングと本番の 2 つ以上
X. Other (please specify)

[Answer]: A(team.md の Deployment)

## Q2. 配る手順の起動は何か

A. `main` の上にタグ `v0.10.6` を付けて push すると、`release.yml` が動く(v0.10.1〜v0.10.5 では、人の頼みで AI がタグを付けた)
B. `main` への push のたびに、自動で配る
X. Other (please specify)

[Answer]: A(team.md の Way of Working と Deployment、project.md の Mandated)

## Q3. 公開の関門は何か

A. 次の 4 つを順に通る。公開は人が確かめてから行う
   1. `verify-tag`: main の上にあり、版 0.10.6 と一致する
   2. `checks`: `ci.yml` を再利用する
   3. `build`: 4 つの対象をビルドし、smoke test を行う
   4. 下書きのリリースを作る
B. 自動で公開する
X. Other (please specify)

[Answer]: A(team.md の Deployment、project.md の Mandated)

## Q4. 戻し方は何か

A. 公開の前なら、下書きとタグを消して付け直す。公開の後なら、v0.10.5 のリリースが残っているので、それに戻せる。v0.10.6 は、本番のコードの動きを変えていない(3 つの関数の分け、テスト、テスト用の補助、仕様書、team.md、版だけ)。そのため、v0.10.5 との間でステートと定義はそのまま使える
B. 自動で戻す
X. Other (please specify)

[Answer]: A(team.md の Deployment、要件の NFR1)

## Q5. リリースの注記に何を書くか

A. 自動の注記に加えて、次の 2 つを短く書く
   - 動きは v0.10.5 と同じであること
   - ログのテストを安定させ、長い関数を分けたこと
B. 自動の注記だけにする
X. Other (please specify)

[Answer]: A(v0.10.0〜v0.10.5 の慣行)

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- 配る先は、利用者の手元の 1 つ。GitHub の Releases にバイナリを置く(Q1)。
- `main` の上にタグ `v0.10.6` を付けて push すると、`release.yml` が動く。`release.yml` は変えない(Q2)。
- 版の検査、CI の再実行、4 つの対象のビルドと smoke test、下書きのリリース、の順に進む。公開は人が確かめてから行う(Q3)。
- 戻すときは、公開の前なら下書きとタグを付け直す。公開の後なら v0.10.5 に戻す。動きは同じなので、行き来できる(Q4)。
- リリースの注記には、動きは v0.10.5 と同じであることと、ログのテストを安定させ、長い関数を分けたことを短く書く(Q5)。

- Looks correct
- Request changes

[Answer]: Looks correct
