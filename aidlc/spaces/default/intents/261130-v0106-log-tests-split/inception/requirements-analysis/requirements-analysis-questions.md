# 要件の分析: 質問

v0.10.6 で直すものの形を決めます。今の状態は、読み直したコードの知識(`aidlc/spaces/default/codekb/rust-job-conductor/`)と、引き渡し(`inception/reverse-engineering/developer-scan.md` の 1〜3)に基づいています。

次の 2 つは、決まりからそうするしかないので、質問にせず要件に書きます。
- `fr5_5` は、ログのある定義とない定義で `jobs` を共有している。待ちを付けるのはログのある側だけなので、2 つの定義に分ける。
- 3 つの関数を分けるときは、次の 3 つを変えない(v0.10.4 と同じ)。
  - 動き(時計を呼ぶ回数と順、ステートを書く回数と時、表示の順、誤りの順、判定の順)
  - 公開の範囲
  - 呼ぶ側

## Q1. [プロダクト] cli の補助が、待つログのファイルをどう特定するか

ログの名前には、`conductor` が試行ごとに取る時刻が入るため、テストからは前もって分かりません。分かるのは、ディレクトリ、stem(安全にしたジョブ ID)、試行の番号です。試行の番号は、ジョブに渡る環境変数 `CONDUCTOR_ATTEMPT` で分かります。

A. テストが、ディレクトリと stem を引数で渡す。補助は `CONDUCTOR_ATTEMPT` から試行の番号を読み、`<dir>/<stem>.*.<試行>.log` に当たる 1 つのファイルの大きさが、書いたバイト数に届くまで待つ。補助は本番のクレートに頼らない
B. 補助が `CONDUCTOR_JOB_ID` も読み、本番の公開の関数 `conductor_runtime::safe_log_stem` で stem を自分で作る。テストはディレクトリだけを渡す。補助が本番のクレートに頼る
X. Other (please specify)

[Answer]: A

## Q2. [プロダクト] 依頼の外にある、同じ 2 秒の前提を持つテスト

`windows_demo.rs` の場面 15 と、`signals_real.rs:64` にも、同じ前提があります。

A. 今回は扱わず、後の候補として記録する
B. 今回の範囲に入れる
X. Other (please specify)

[Answer]: A

## Q3. [プロダクト] 仕様書の補助の表

rust 版の仕様書の 11 章にある補助の表(319〜350 行)に、v0.10.5 で足した runtime の補助の `--await-log` が書かれていません。今回の cli の補助の口も、まだ書かれていません。

A. どちらも書き足す(今回の cli の口と、v0.10.5 の runtime の口)
B. 今回の cli の口だけを書き足す
C. 書き足さない
X. Other (please specify)

[Answer]: A

## Q4. [プロダクト] 3 つの関数の分け方の細かさ

A. 中くらいに分ける
   - `run_job_with_retry`: 試行の始め、起動と終わり、待機を関数に出す。ループと 3 つの可変の値は、そのまま残す
   - `run_pipeline`: 入口、`Skip` の腕、`Run` の腕、ジョブのあいだの中断を関数に出す。腕は「続ける / 終える」を返す
   - `deliver`: `Phase` の 3 つの腕と、マージの値の直しを関数に出す
B. 少なめに分ける(各関数の大きな腕だけを出す)
C. 多めに分ける(A に加えて、`run_job_with_retry` の 3 つの可変の値を、1 つの構造体にまとめる)
X. Other (please specify)

[Answer]: A

## Consolidated Summary Confirmation

Does this all look correct before I generate the artifact?

- **1. binary_log の時間に頼るテストの直し方(Q1 A)**
  - cli の補助 `conductor-cli-test-helper` に、待つための口を足す。
    - テストは、ログのディレクトリと stem を引数で渡す。
    - 補助は `CONDUCTOR_ATTEMPT` から試行の番号を読み、その番号のログのファイルに、書いたバイト数が入るまで待つ。
    - 待つのは最大 10 秒。超えたら 98 で終わる。
    - 本番のクレートには頼らない。
  - 使うモードは `say` と `flood`。
  - 直すテストは、時間に頼る 5 つ(`fr5_2`、`fr5_3`、`fr5_5`、`nfr1_3`、`nfr1_9`)。`fr5_5` は、ログのある定義とない定義に分ける。
  - 確かめる性質は変えない。本番のコードと `DRAIN_LIMIT` も変えない。
- **依頼の外のテスト(Q2 A)**: `windows_demo.rs` の場面 15 と `signals_real.rs` は扱わない。後の候補にする。
- **仕様書(Q3 A)**: rust 版の 11 章の補助の表に、cli の補助の新しい口と、v0.10.5 の runtime の補助の `--await-log` を書き足す。
- **2. 3 つの関数の分け方(Q4 A)**: 中くらいの細かさで分ける。
  - 変えないもの: 動き(時計の呼び出しの回数と順、ステートの書き込み、表示の順、誤りの順、判定の順)、公開の範囲、呼ぶ側。
  - v0.10.4 と同じく、移すコミットと分けるコミットを別にする。
- **版**: 最後に 0.10.6 にする。team.md のテストの数は、計画の承認を経て数え直す。

- Looks correct
- Request changes

[Answer]: Looks correct
