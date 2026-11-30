# 規則: v0.10.5 のテストと検査の整理

出典: 要件(`requirements.md`、承認済み。R-01〜R-05)、設計の質問(`functional-design-questions.md` の Q1・Q2)、引き渡し(`developer-scan.md`)、project.md の Forbidden。

```yaml
rules:
  - id: BR1.1
    statement: テスト用の補助のバイナリに、先頭の選択肢 --await-log <path> を足す。streams と echo のモードで、書いた合計のバイト数以上にファイルが大きくなるまで、10 ms ごとに大きさを見て待つ
    category: constraint
    applies_to: crates/runtime/src/bin/conductor-test-helper.rs
    trigger: 作業のとき
    logic: 子の終了の時点で、出力がすべてログのファイルに入っている
    violation: レビューで差し戻す
    source: FR1.1
  - id: BR1.2
    statement: 待つ上限は 10 秒。超えたら、何を待っていたか(期待と実際のバイト数)を標準エラーに書き、終了コード 98 で終わる
    category: validation
    applies_to: crates/runtime/src/bin/conductor-test-helper.rs
    trigger: 待ちが尽きたとき
    logic: テストは終了コード 0 を期待するので落ち、理由が出る
    violation: テストが 30 秒の LIMIT まで止まる
    source: FR1.1, R-02
  - id: BR1.3
    statement: ファイルの大きさだけを見る(std::fs::metadata)。Windows でも、書いている最中のファイルを読める形にする
    category: constraint
    applies_to: crates/runtime/src/bin/conductor-test-helper.rs
    trigger: CI の windows のとき
    logic: 改行の違いと共有の扱いに頼らない
    violation: CI の windows で落ちる
    source: NFR5, R-02
  - id: BR1.4
    statement: runner_log.rs の br4_1・br3_1・br4_2 を --await-log を使う形にする。br4_4 の 2 つは、写すスレッドの仕事が EOF だけなので変えない。テストの名前と確かめる性質は変えない
    category: constraint
    applies_to: crates/runtime/tests/runner_log.rs
    trigger: 作業のとき
    logic: 確かめの行(LogOutcome、行の数、順、中身)の差分が無い
    violation: レビューで差し戻す
    source: FR1.2
  - id: BR1.5
    statement: 本番のコードと DRAIN_LIMIT を変えない。上限を差し替える口を足さない。直った確かめは、手元のワークスペース全体のカバレッジの計測 5 回連続と、CI の coverage
    category: validation
    applies_to: crates/runtime/src/runner.rs、確かめの手順
    trigger: コード生成と Build and Test のとき
    logic: 5 回とも通り、runner.rs に差分が無い
    violation: Build and Test の失敗の手順に入る
    source: FR1.3, FR1.4, R-01
  - id: BR2.1
    statement: team.md の Testing Posture に、単体テストの置き場所の決まりを 1 行足す(functional-spec の 3.3)。計画の承認を経て行う
    category: constraint
    applies_to: aidlc/spaces/default/memory/team.md
    trigger: コード生成のとき
    logic: 差分がその 1 行だけ
    violation: レビューで差し戻す
    source: FR2.1, FR2.2, R-05
  - id: BR2.2
    statement: reader.rs の #[cfg(test)] fn parse_state を mod tests の中に移す。中身は変えない
    category: constraint
    applies_to: crates/runtime/src/state/reader.rs
    trigger: 作業のとき
    logic: reader.rs の最初の #[cfg(test)] が mod tests になる。runtime のテストと nfr_source が通る
    violation: テストが落ちるか、レビューで差し戻す
    source: FR2.1, Q1
  - id: BR3.1
    statement: team.md の Code Style の #[allow] の行を、本番の 1 つとテストの補助の 6 つに書き分ける(functional-spec の 4)。計画の承認を経て行う
    category: constraint
    applies_to: aidlc/spaces/default/memory/team.md
    trigger: コード生成のとき
    logic: 差分がその 1 行だけ
    violation: レビューで差し戻す
    source: FR3.1, FR3.2
  - id: BR4.1
    statement: spec_numbers.rs の試行の理由を、期待する 3 つの名前の並びで突き合わせる。/// に頼る取り出しをやめる
    category: validation
    applies_to: crates/cli/tests/spec_numbers.rs
    trigger: テストのとき
    logic: mod reason に各名前の pub const があり、R10・R12 に各名前があり、R10 の名前の行の数と L12 の N が並びの数と同じ
    violation: どの名前がどこに無いかを書いて落ちる
    source: FR4.1, FR4.2
  - id: BR5.1
    statement: spec_numbers.rs に 7 つの数(functional-spec の 6.1)の検査を足す。実装の値は enum_variants で数え、0 なら落ちる
    category: validation
    applies_to: crates/cli/tests/spec_numbers.rs
    trigger: テストのとき
    logic: 6.2 の決まった場所が無いか、数が違えば落ちる
    violation: 数の名前、ファイル、行、仕様書の値と実装の値を書いて落ちる
    source: FR5.1, FR5.2
  - id: BR5.2
    statement: 版の注記と同じ行にある今の数(R04・L04 のコマンド、R02:157 の変換の誤り)は、決まった場所の検査で見る。別の数(シグナル 4 種、AC-331 の 4 コマンドなど)を拾わない
    category: validation
    applies_to: crates/cli/tests/spec_numbers.rs
    trigger: テストのとき
    logic: 今の仕様書で通る
    violation: テストが誤って落ちる
    source: FR5.2
  - id: BR5.3
    statement: 効くことを、コード生成の中で 3 通りに一時的にずらして確かめる(functional-spec の 6.4)。ずらした変更はコミットしない
    category: validation
    applies_to: コード生成の作業
    trigger: テストを書いた後
    logic: 3 つとも落ち、code-summary.md に記録がある
    violation: 記録が無ければ未完了
    source: FR5.3
  - id: BR6.1
    statement: src/tests/docs.rs に、仕様書の --help の全文 4 つを USAGE と比べるテストを足す。\r\n を \n にしてから比べる
    category: validation
    applies_to: crates/cli/src/tests/docs.rs
    trigger: テストのとき
    logic: 4 つとも assert_eq! で一致する
    violation: どの文書のどの言語かを書いて落ちる
    source: FR6.1
  - id: BR6.2
    statement: 効くことを、仕様書か USAGE を 1 文字ずらして確かめる。ずらした変更はコミットしない
    category: validation
    applies_to: コード生成の作業
    trigger: テストを書いた後
    logic: 落ちることが code-summary.md に記録される
    violation: 記録が無ければ未完了
    source: FR6.2, R-03
  - id: BR7.1
    statement: すべてを片づけてから版を 0.10.5 にする(3852f7a と同じ 22 ファイル)。件名は「版を 0.10.5 にする」
    category: policy
    applies_to: 版
    trigger: 最後
    logic: IF 他の変更が残る THEN 版を上げない
    violation: 差し戻す
    source: FR7.1
  - id: BR7.2
    statement: team.md の「テストの種類:」の行の数を、版を上げる前に数え直す(functional-spec の 8)。計画の承認を経て行う
    category: constraint
    applies_to: aidlc/spaces/default/memory/team.md
    trigger: 版を上げる前
    logic: 数が実測と一致する
    violation: レビューで差し戻す
    source: FR7.2, R-04
  - id: BR8.1
    statement: 本番のコードは版の外を変えない。テストのための pub・引数・環境変数・cfg を足さない。依存を足さない。コミットは functional-spec の 10 の単位
    category: constraint
    applies_to: crates/
    trigger: 作業のとき
    logic: crates/*/src の差分は、補助のバイナリ、reader.rs の mod tests の中、版だけ
    violation: レビューで差し戻す
    source: NFR1, NFR2, NFR4, NFR6
  - id: BR8.2
    statement: fmt、clippy -D warnings、テスト、行カバレッジ 80% 以上、CI のすべてのジョブが通る
    category: validation
    applies_to: 全体
    trigger: ビルドとテストのとき
    logic: Build and Test の確かめ
    violation: 差し戻す
    source: NFR3
```
