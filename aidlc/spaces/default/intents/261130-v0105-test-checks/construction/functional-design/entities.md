# 実体: v0.10.5 のテストと検査の整理

出典: 要件(`requirements.md`、承認済み)、設計の質問(`functional-design-questions.md`)、`functional-spec.md`。

この作業は refactor で、Units もドメインの設計もありません。本番のデータの形は変えません。ここで挙げる実体は、足すテストと補助が扱う値の形です。

```yaml
entities:
  - name: AwaitLog
    description: テスト用の補助のバイナリの選択肢 --await-log。書いた出力がログのファイルに入るまで待つ
    attributes:
      - name: path
        type: string
        required: true
        constraints: ログのファイルのパス(テストが target と TIME から作る)
      - name: written_bytes
        type: integer
        required: true
        constraints: 補助のバイナリが標準出力と標準エラーに書いた合計のバイト数
      - name: limit
        type: duration
        constraints: 10 秒。超えたら終了コード 98
  - name: SpecNumber
    description: spec_numbers.rs が確かめる 1 つの数(v0.10.3 の形)。今回 13〜19 の 7 つを足す
    attributes:
      - name: implementation
        type: string
        constraints: enum_variants のファイルと見出しの行
      - name: anchors
        type: list
        constraints: 必ず見る決まった場所(語か表の行)。1 つ以上
      - name: search
        type: list
        constraints: 全体の探しの手がかり。持たない数もある(コマンド)
  - name: AttemptReasonList
    description: 期待する試行の理由の名前の並び
    attributes:
      - name: names
        type: list
        constraints: NO_ATTEMPT、BAD_TIME、UNFINISHED_ATTEMPT
  - name: HelpBlock
    description: 仕様書の --help の全文のブロック(4 つ)
    attributes:
      - name: document
        type: enum
        allowed: [rust, language-agnostic]
      - name: language
        type: enum
        allowed: [en, ja]
      - name: heading
        type: string
        constraints: "## 8. の後の ### 8.1(en)か ### 8.2(ja)"
```

## まとめ

- `AwaitLog`: 子が終わるまでに出力をログへ入れきることで、`DRAIN_LIMIT` の待ちを EOF だけにする。
- `SpecNumber`: v0.10.3 の検査の形に、7 つの数を足す。
- `AttemptReasonList`: 試行の理由を、名前の並びで突き合わせる。
- `HelpBlock`: `USAGE` と比べる 4 つの全文。
