# 実体: v0.10.6 のログのテストの安定化と長い関数の分割

出典: 要件(`requirements.md`、承認済み。R-01〜R-05)、設計の質問(`functional-design-questions.md` の Q1・Q2)、`functional-spec.md`。

この作業は refactor で、Units もドメインの設計もありません。本番のデータの形は変えません。ここで挙げる実体は、足す補助の口が扱う値の形と、分けた後の関数の一覧です。

```yaml
entities:
  - name: AwaitLogArgs
    description: cli のテスト用の補助の先頭の選択肢 --await-log <dir> <stem>。書いた出力が、その試行のログのファイルに入るまで待つ
    attributes:
      - name: dir
        type: string
        required: true
        constraints: ログのディレクトリの絶対パス。テストが一時ディレクトリから作り、helper_command_out と同じ単一引用符で囲んで渡す(R-04)
      - name: stem
        type: string
        required: true
        constraints: 安全にしたジョブ ID。テストが書く(補助は作らない。FR1.4)。今回のテストの値は a_b、flaky、one、two、big、a、b
      - name: attempt
        type: integer
        required: true
        constraints: 環境変数 CONDUCTOR_ATTEMPT から読む 1 以上の整数。読めなければすぐ 98 で終わる
      - name: written_bytes
        type: integer
        required: true
        constraints: 補助が標準出力と標準エラーに書いた合計のバイト数(say は 2 つの文字列の長さの和、flood は指定のバイト数)
      - name: limit
        type: duration
        constraints: 10 秒。超えたら終了コード 98
  - name: LogFileName
    description: 補助が探すログのファイルの名前の形(R-03)
    attributes:
      - name: shape
        type: string
        constraints: "<stem>.<YYYYMMDDTHHMMSSZ>.<attempt>.log。時刻は 16 文字で、9 文字目が T、16 文字目が Z、ほかは数字(binary_log.rs の time_part と同じ形)"
      - name: matches
        type: integer
        constraints: ディレクトリの中で形に当たる名前の数。1 のときだけ大きさを見る。0 か 2 以上なら待ち続ける
  - name: Attempt
    description: run_job_with_retry の 1 試行の値をまとめる private の構造体(step.rs の中。出す関数の引数を 7 個以下にするため)
    attributes:
      - name: env
        type: object
        required: true
        constraints: merge_env の戻り値(足す環境と消す名前)
      - name: started_at
        type: timestamp
        required: true
        constraints: 試行の始めに 1 回だけ取った時刻
      - name: number
        type: integer
        required: true
        constraints: 試行の番号(retries_done + 1)
  - name: SplitFunction
    description: 分けた後に出す関数(functional-spec の 4)。すべて private で、元の関数と同じモジュールに置く
    attributes:
      - name: origin
        type: enum
        allowed: [run_job_with_retry, deliver, run_pipeline]
      - name: name
        type: string
        constraints: functional-spec の 4 の一覧の名前
      - name: body_limit
        type: integer
        constraints: 元の関数の本体の行数の上限。run_job_with_retry 60、deliver 25、run_pipeline 45(Q1 A)
```

## まとめ

- `AwaitLogArgs`: 子が終わるまでに、出力をその試行のログのファイルに入れきる。これで、`DRAIN_LIMIT` の 2 秒の待ちは EOF を読むだけになる。
- `LogFileName`: ジョブ ID にドットがあっても別のジョブのファイルに当たらないよう、時刻の部分を決まった形に限る。
- `SplitFunction`: 分け終わりは、一覧の関数がすべてあることと、元の関数の本体の行数で判定する。
