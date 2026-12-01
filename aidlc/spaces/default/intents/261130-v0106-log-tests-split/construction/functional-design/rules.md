# 規則: v0.10.6 のログのテストの安定化と長い関数の分割

出典: 要件(`requirements.md`、承認済み。R-01〜R-05)、設計の質問(`functional-design-questions.md` の Q1・Q2)、引き渡し(`developer-scan.md`)、project.md の Forbidden。

```yaml
rules:
  - id: BR1.1
    statement: cli のテスト用の補助に、先頭の選択肢 --await-log <dir> <stem> を足す(--out の後、モードの前)。待つのは say と flood だけ。--out と一緒なら待たない(functional-spec の 2.1)
    category: constraint
    applies_to: crates/cli/src/bin/conductor-cli-test-helper.rs
    trigger: 作業のとき
    logic: ほかのモードの動きと、--out の読み方は変わらない
    violation: レビューで差し戻す
    source: FR1.1, FR1.3
  - id: BR1.2
    statement: 試行の番号は CONDUCTOR_ATTEMPT から読む。無い、または 1 以上の整数でなければ、すぐに 1 行を標準エラーに書き、終了コード 98 で終わる
    category: validation
    applies_to: crates/cli/src/bin/conductor-cli-test-helper.rs
    trigger: 待ちの口を使うとき
    logic: IF 番号を読めない THEN 待たずに 98
    violation: テストが 10 秒待ってから落ちる、または誤ったファイルを待つ
    source: FR1.1
  - id: BR1.3
    statement: 探すのは <stem>.<時刻>.<試行>.log の形の名前だけ。時刻は 16 文字で、9 文字目が T、16 文字目が Z、ほかは数字。ちょうど 1 つ当たり、その大きさが書いた合計のバイト数以上になるまで、10 ms ごとに見る。0 個か 2 個以上なら待ち続ける
    category: constraint
    applies_to: crates/cli/src/bin/conductor-cli-test-helper.rs
    trigger: say と flood が書き終えて flush した後、終わる前
    logic: ドットを含む別のジョブ ID のファイルに当たらない(R-03)
    violation: レビューで差し戻す
    source: FR1.1, FR1.2, R-03
  - id: BR1.4
    statement: 待つ上限は 10 秒。超えたら、期待のバイト数、見つけた大きさ、当たった数を 1 行で標準エラーに書き、終了コード 98 で終わる
    category: validation
    applies_to: crates/cli/src/bin/conductor-cli-test-helper.rs
    trigger: 待ちが尽きたとき
    logic: テストは 98 以外を期待するので落ち、理由が出る。上限はテストの 30 秒の LIMIT より短い
    violation: テストが 30 秒の LIMIT まで止まる
    source: FR1.2
  - id: BR1.5
    statement: 大きさは std::fs::metadata の長さだけで読み、ファイルを開かない。補助は本番のクレートに頼らず、stem を作らない。配布せず、カバレッジから除く(今のまま)
    category: constraint
    applies_to: crates/cli/src/bin/conductor-cli-test-helper.rs
    trigger: 作業のとき
    logic: Windows でも書いている途中のファイルを読める。Cargo.toml の依存と release.yml は変わらない
    violation: CI の windows で落ちる、またはレビューで差し戻す
    source: FR1.4, FR1.5, NFR5
  - id: BR2.1
    statement: bin_support に helper_command_await(dir, stem, rest) を足す。dir は絶対パスで、helper_command_out と同じく単一引用符で囲む
    category: constraint
    applies_to: crates/cli/tests/bin_support/mod.rs
    trigger: 作業のとき
    logic: Windows のバックスラッシュと空白がそのまま渡る(R-04)
    violation: CI の windows で落ちる
    source: FR1.1, NFR5, R-04
  - id: BR2.2
    statement: binary_log.rs の fr5_2、fr5_3、fr5_5、nfr1_3、nfr1_9 を、待ちの口を使う形にする。確かめの行とテストの名前は変えない。br3_4、br5_1、br5_4、br1_1 は変えない
    category: constraint
    applies_to: crates/cli/tests/binary_log.rs
    trigger: 作業のとき
    logic: 差分は command の組み立てと、fr5_5 の定義の分けだけ
    violation: レビューで差し戻す
    source: FR2.1, FR2.3
  - id: BR2.3
    statement: fr5_5 は、ログのある定義(待ちの口つき)とない定義(今の jobs)に分ける。「端末の出力が同じ」の確かめは変えない
    category: constraint
    applies_to: crates/cli/tests/binary_log.rs
    trigger: 作業のとき
    logic: 2 つの終了コード、標準出力、標準エラーを比べる行が残る
    violation: レビューで差し戻す
    source: FR2.2
  - id: BR2.4
    statement: 合否は、直したテストが手元と CI の 3 つの OS で通ること、手元のワークスペース全体のカバレッジの計測が 3 回続けて通ること、上限(98)を functional-spec の 3.3 の手順で手で確かめ、結果を code-summary.md に書くこと。本番のコードと DRAIN_LIMIT は変えない
    category: validation
    applies_to: crates/cli/tests/binary_log.rs, code-summary.md
    trigger: コード生成とビルドとテストのとき
    logic: 3 つがすべてそろう
    violation: 差し戻す
    source: FR2.4, FR2.5, R-05
  - id: BR3.1
    statement: 仕様書の 11 章の補助の表に、cli の --await-log <dir> <stem> と、runtime の --await-log <file> を書き足す。runner_log.rs と binary_log.rs の説明に、待ちの口を使うことを書き足す。language-agnostic 版は変えない
    category: constraint
    applies_to: docs/spec/rust/11-quality-and-build.md
    trigger: 作業のとき
    logic: 書式の行と説明が、補助の実装と一致する
    violation: レビューで差し戻す
    source: FR3.1, FR3.2
  - id: BR4.1
    statement: run_job_with_retry から job_log_dir、begin_attempt、run_attempt、wait_before_retry を出す。ループ、3 つの可変の値、retry_decision、リトライしないときの閉じ、待ちの結果の分かれは残す
    category: constraint
    applies_to: crates/cli/src/step.rs
    trigger: 作業のとき
    logic: functional-spec の 4.2 の一覧の関数がすべてある。試行ごとの値は private の構造体 Attempt にまとめる。出す関数はどれも引数が 7 個以下で、#[allow] を足さない(clippy の too_many_arguments)
    violation: CI の lint で落ちる、またはレビューで差し戻す
    source: FR4.1
  - id: BR4.2
    statement: deliver から deliver_key、deliver_val、deliver_merge のメソッドと、self を使わない関数 merge_maps を出す
    category: constraint
    applies_to: crates/converter/src/resolve.rs
    trigger: 作業のとき
    logic: functional-spec の 4.3 の一覧の関数がすべてある
    violation: レビューで差し戻す
    source: FR4.2
  - id: BR4.3
    statement: run_pipeline から enter_pipeline、skip_job、run_job(または run_job_arm)、interrupt_between_jobs を出す。腕の関数は std::ops::ControlFlow<i32, PipelineState> を返す。Reject の腕と、完了を判定できないときの処理は残す
    category: constraint
    applies_to: crates/cli/src/pipeline.rs
    trigger: 作業のとき
    logic: functional-spec の 4.4 の一覧の関数がすべてある。新しい型を足さない
    violation: レビューで差し戻す
    source: FR4.3
  - id: BR4.4
    statement: 分け終わりは、一覧の関数がすべてあり、元の関数の本体(cargo fmt の後の、シグネチャの最初の行から閉じ括弧の行まで。本体の中のコメントと空行を含み、文書コメントを除く)が run_job_with_retry 60 行、deliver 25 行、run_pipeline 45 行以下であること
    category: validation
    applies_to: step.rs, resolve.rs, pipeline.rs
    trigger: コード生成の終わり
    logic: IF 一覧の関数が欠ける OR 行数が上限を超える THEN 分け直す。届かない見込みが計画で分かれば、上限を黙って緩めず、計画に書いて人の承認を経る
    violation: レビューで差し戻す
    source: FR4, Q1
  - id: BR4.5
    statement: functional-spec の 4.2〜4.4 の「変えないもの」を守る。時計は started_at が試行ごとに 1 回、ended_at が NotStarted 以外で 1 回。NotStarted では cancel_attempt を呼び end_attempt は呼ばない。record と error_at は段階の書き換えより前。Value の .clone() を増やさない。判定の順はエラーか分類なし、完了、合図。出す関数は private で同じファイルに置き、公開の範囲と呼ぶ側を変えない
    category: constraint
    applies_to: step.rs, resolve.rs, pipeline.rs
    trigger: 作業のとき
    logic: functional-spec の 4.6 の表のテストが、名前と期待の値を変えずに通る。テストで確かめられない項目(値の写し、pipeline の Reject の腕)は差分のレビューで見る
    violation: レビューで差し戻す
    source: FR4.4, FR4.5, R-01, R-02
  - id: BR4.6
    statement: flow_pipeline.rs に、最後のジョブの後に合図が立っても完了を先に判定して 0 で終わり、再開位置を書かないテストを 1 つ足す。-v つきで実行し、中断の行が出ないことも確かめる。関数を分ける前に足し、今のコードで通ることを確かめる
    category: validation
    applies_to: crates/cli/tests/flow_pipeline.rs
    trigger: run_pipeline を分ける前
    logic: 判定の順が崩れれば 143 になって落ちる
    violation: 差し戻す
    source: FR4.4, Q2, R-02
  - id: BR5.1
    statement: team.md の「テストの種類:」の行の数を、版を上げる前に数え直す(見込みは #[test] 1,481)。計画の承認を経て行う
    category: constraint
    applies_to: aidlc/spaces/default/memory/team.md
    trigger: 版を上げる前
    logic: 数が実測と一致する
    violation: レビューで差し戻す
    source: FR5.2
  - id: BR5.2
    statement: すべてを片づけてから版を 0.10.6 にする(f773a91 と同じ 22 ファイル)。件名は「版を 0.10.6 にする」
    category: policy
    applies_to: 版
    trigger: 最後
    logic: IF 他の変更が残る THEN 版を上げない
    violation: 差し戻す
    source: FR5.1
  - id: BR6.1
    statement: 本番のコードの出力、終了コード、ステート、誤り・表示・書き込みの順を変えない。テストのための pub・引数・環境変数・cfg を足さない。依存を足さない。コミットは functional-spec の 7 の単位
    category: constraint
    applies_to: crates/
    trigger: 作業のとき
    logic: crates/*/src の本番の差分は、3 つの関数の分けと版だけ
    violation: レビューで差し戻す
    source: NFR1, NFR2, NFR4, NFR6
  - id: BR6.2
    statement: fmt、clippy -D warnings、テスト、行カバレッジ 80% 以上、CI(3 つの OS、MSRV、coverage、docs-check)が通る
    category: validation
    applies_to: 全体
    trigger: ビルドとテストのとき
    logic: Build and Test の確かめ
    violation: 差し戻す
    source: NFR3
```

## まとめ

| 規則 | 中身 | 要件 |
|---|---|---|
| BR1.1 | 補助の書式と、待つモード | FR1.1、FR1.3 |
| BR1.2 | 試行の番号を読めなければすぐ 98 | FR1.1 |
| BR1.3 | 探す名前の形(R-03) | FR1.1、FR1.2 |
| BR1.4 | 上限 10 秒と 98 | FR1.2 |
| BR1.5 | 大きさの読み方、本番に頼らない | FR1.4、FR1.5、NFR5 |
| BR2.1 | テストの側の補助、絶対パスと引用(R-04) | FR1.1、NFR5 |
| BR2.2 | 直す 5 つと変えない 4 つ | FR2.1、FR2.3 |
| BR2.3 | `fr5_5` の定義を分ける | FR2.2 |
| BR2.4 | 合否と手での確かめ(R-05) | FR2.4、FR2.5 |
| BR3.1 | 仕様書の補助の表 | FR3.1、FR3.2 |
| BR4.1〜BR4.3 | 3 つの関数から出す関数 | FR4.1〜FR4.3 |
| BR4.4 | 分け終わりの基準(Q1 A) | FR4 |
| BR4.5 | 変えないもの(R-01、R-02) | FR4.4、FR4.5 |
| BR4.6 | 足すテスト(Q2 A) | FR4.4 |
| BR5.1、BR5.2 | team.md と版 | FR5.1、FR5.2 |
| BR6.1、BR6.2 | 動きを変えない、品質の関門 | NFR1〜NFR6 |
