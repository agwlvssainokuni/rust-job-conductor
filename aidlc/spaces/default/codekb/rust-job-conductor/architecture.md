# アーキテクチャ

## Architecture Analysis

### System Overview

4 クレートの Cargo ワークスペースで構成する、単一バイナリの CLI。`conductor-cli` が唯一の調整役で、`conductor-core`(定義の検証と、純粋な判断・記録・時刻・図・計画)、`conductor-runtime`(プロセスの起動と出力の写し、ログのファイル、時計、ファイルの入出力)、`conductor-converter`(YAML と TOML の変換)を、決まった順に呼ぶ。入出力の副作用は、core の `definition::intake`、runtime の入出力のモジュール、cli の `deps`・`platform`、converter の `intake` に閉じ込めてある。

### Architectural Style

レイヤー型のモジュラー・モノリス(単一プロセス、単一バイナリ、同期処理。非同期ランタイムは無い)。

- 依存は一方向: cli → {core, runtime, converter}、runtime → core(詳細は `dependencies.md`)。
- 「純粋な判断」と「入出力」の分離: core の `flow`、`time`、`consistency`、`envfile`、`graph`、`plan` は引数だけから結果を決める。現在の時刻は runtime の `clock::now` だけが取る。
- 差し替え口(trait `Runtime`・`Sink`・`Env`・`Signals`。`crates/cli/src/deps.rs`)で、流れのテストに偽の実装を注入する。runtime の中の時間の上限(`runner.rs` の `DRAIN_LIMIT`)と時計(`Instant::now()`)は差し替えの口を持たない。
- クレートの中の可視性: cli は `lib.rs` で全モジュールを private にし、公開は `run_cli`・`run_cli_with`・`install_panic_hook` と差し替え口だけ。core の `definition::walk` も private。
- 大きなモジュールの子への分割(v0.10.4): `definition/walk/`(`mod.rs` + `values`・`transition`・`cross_check`・`retry`・`env`)、`args/`(`mod.rs` + `options`・`tokens`・`values`)、`report/`(`mod.rs` + `event`・`render`・`lines`・`escape` と整形の子)。親は `pub use` で今のパスを保つ。
- OS 差は `platform` モジュールに閉じ込める(runtime と cli に各 1 つ)。`unsafe` は runtime の `platform/unix.rs` の `libc::kill` 1 か所だけ。
- 文書と実装の結び: README はテスト(`crates/cli/src/tests/docs.rs`、`crates/cli/tests/msrv_consistency.rs`)と CI の `docs-check` で、仕様書の数は `crates/cli/tests/spec_numbers.rs` で実装と結ばれる。`spec_numbers.rs` は実装の値をソースのファイルを文字列として読んで数える(本番を曲げない)。

### Component Relationships

```mermaid
flowchart TD
    main["main.rs (conductor)"] --> runcli["run_cli / run_cli_with (lib.rs)"]
    runcli --> args["args/ (parse_args, options, tokens, values)"]
    runcli --> ctx["ctx::Ctx"]
    ctx --> run["run.rs"]
    ctx --> pipe["pipeline.rs"]
    ctx --> dry["dry_run.rs"]
    ctx --> aux["aux_commands.rs"]
    run --> step["step.rs"]
    pipe --> step
    ctx --> report["report/ (Reporter, event, render, lines, escape, messages)"]
    ctx --> deps["deps.rs (Runtime Sink Env Signals)"]
    ctx --> plat["platform"]
    deps --> core["conductor-core"]
    deps --> rt["conductor-runtime (runner: copier threads)"]
    deps --> conv["conductor-converter"]
    step --> core
    dry --> core
    aux --> core
    rt --> core
```

テキストの代替: `main` が `run_cli` を呼ぶ。`run_cli_with` は引数を解釈し(`args`)、`Ctx` を作って、コマンドごとに `run`・`pipeline`・`aux_commands` へ振り分ける(`--dry-run` は `dry_run`)。`run` と `pipeline` は 1 つのジョブの手順を `step` に任せる。`Ctx` は表示(`report`)、差し替え口(`deps`)、シグナル(`platform`)を持つ。`deps` の本番の実装が core・runtime・converter を呼ぶ。runtime の `runner` は、ログのあるときに流れごとの写すスレッドを動かす。

### Data Flow

1. 引数 → `parse_args`(字句 → `build_command`)→ `ParsedArgs`。誤りは最初の 1 つ(68)。`--help` は `DisplayEvent::Help` → `messages::USAGE`(標準出力、0)。
2. 定義ファイル → `load_definition`(Intake → Parse → Depth → VersionCheck → Walk)。誤りは位置で安定に並べて返す(64)。
3. `check_command` で全ジョブの command を検査。run ID の決定、`.env` の読み取り、ステートの読み込みと照合。
4. ジョブごとに `decide_from_state` → `run_step`(試行ごとに `merge_env` → `now` → `start_attempt` → `write_state(Fast)` → `run_job` → `now` → `retry_decision` → `end_attempt`)→ 分類と記録 → `write_state(Durable)`。
5. `run_job` は、ログの指定があれば子の出力をパイプで受け、流れごとの写すスレッドが端末とファイルへ書く。子の終了の後、写すスレッドの終わりを最大 2 秒待ち、待ち切れたら `output_cut_short`(表示は `LogOutputCutShort`、Notice)。
6. 表示は `DisplayEvent` を `Reporter` が英日の文にし、水準(Error・Notice・Verbose・Output)に従って出す。

### Key Design Decisions

- ジョブはシェルを介さず直接起動する。command は解釈・展開しない。
- 出力の写しは、出力を溜めず 8 KiB ずつ、端末とファイルへ同じバイト列を書く。待ちは「子の終了の後の 2 秒」に限り、孫が書き手を持ち続けても戻る(BR4.5)。上限は本番の定数で、テストの都合で変えない。
- ステートは原子的に置き換える。読み取りは厳格(知らないキーは壊れたステート)。
- エラー表示は固定の文だけで組み立て、入力に由来する文字列は escape して切り詰める。
- 数の一覧の網羅は、本番に公開の配列を持たせず、テスト側の写しと網羅の `match` で保つ(公開の `ALL` は `CommandKind` だけ)。仕様書の数は、ソースを文字列として読んで数える。

### Improvement Opportunities

- ログつきの起動のテスト(`runner_log.rs`、cli の `binary_log.rs`)が、負荷のもとで写すスレッドが 2 秒のうちに終わることを前提にしている(この intent の A-1)。
- `spec_numbers.rs` の試行の理由の取り出しが `///` の文に依存している(A-4)。数の検査の範囲が、定義・ステートのキー、試行、`watch`、`--interval`、`--format`、デモに限られる(B-1)。`--help` の全文の一致は確かめていない(B-2)。
- 使い方の表が、`args/`、`report/messages.rs` の `USAGE`、README、仕様書 08 章の 8 節にある。
- `watch --follow` の「止まった」の判定は、エラーで止まったステートと再開の直前を見分けられない(README の注意で補う)。

## Interaction Diagrams

### 取引 1: `conductor pipeline <name>`(一括実行)

```mermaid
sequenceDiagram
    participant U as スケジューラ
    participant CLI as cli run_cli_with
    participant CTX as cli Ctx
    participant STEP as cli step
    participant CORE as core
    participant RT as runtime
    U->>CLI: pipeline nightly --run-id X
    CLI->>CLI: parse_args
    CLI->>CTX: prepare_session(check_pipeline)
    CTX->>CORE: load_definition (walk)
    CTX->>RT: check_command と load_env_files
    CTX->>RT: read_state
    CTX->>CORE: check_consistency
    loop 定義の記述順の各ジョブ
        CLI->>CORE: decide_from_state
        alt Run
            CLI->>STEP: run_step
            STEP->>RT: now + start_attempt + write_state Fast
            STEP->>RT: run_job (ログとリトライを含む)
            STEP->>CORE: end_attempt + classify_and_decide + apply_outcome
            STEP->>RT: write_state Durable
        else Skip
            CLI->>STEP: record_skip
        else Reject
            CLI-->>U: 終了コード 66
        end
    end
    CLI-->>U: 終了コード 0 またはジョブのコード
```

テキストの代替: スケジューラが `pipeline` を呼ぶ。cli は引数を解釈し、シグナルの監視を始めてから、定義の読み込み、command の検査、`.env` の読み取り、ステートの読み込みと照合を行う。ジョブごとに起動前の判断をし、Run なら `run_step` が試行を始めて `Fast` で書き、起動、試行を閉じて分類、記録、`Durable` で書く。Skip なら `record_skip`、Reject なら 66。

### 取引 6a: ログつきの `run_job`(出力の写しと待ち切り。この intent の A-1)

```mermaid
sequenceDiagram
    participant T as 呼び手 (step またはテスト)
    participant R as runtime run_with_log
    participant C as 子プロセス
    participant O as 写すスレッド (stdout と stderr)
    participant F as 端末とログのファイル
    T->>R: run_job(line, env, unset, signal, Some(target))
    R->>R: open_log_file
    R->>C: spawn (stdout と stderr はパイプ)
    R->>O: start_copier を 2 つ (送り手 done の写し)
    loop 子が書く間
        C->>O: パイプに書く
        O->>F: 8 KiB ずつ書く (端末は毎回 flush)
    end
    R->>C: wait_loop (1 から 10ms の try_wait)
    C-->>R: 終了
    R->>R: wait_copiers(done_rx, DRAIN_LIMIT 2 秒)
    alt 全員が送り手を drop (Disconnected)
        R-->>T: LogOutcome の output_cut_short は None
    else 2 秒で Timeout
        R->>O: stop を立てる (以後どこにも書かない)
        R-->>T: output_cut_short は Some(path)
    end
```

テキストの代替: ログの指定があると、`run_job` はログのファイルを作り、子の標準出力と標準エラーをパイプにして起動する。流れごとに写すスレッドを始め、各スレッドは終わりの合図のチャネルの送り手を持つ。写すスレッドは読んだ分を端末とファイルへ書く。子の終了を観測した後で、全員の送り手が手放される(チャネルが切れる)のを最大 2 秒待つ。切れれば待ち切れなし、2 秒を超えれば「止める」印を立て、`output_cut_short` にログのパスを入れて返す。孫がパイプを持ち続ける場合(正しい待ち切れ)と、写すスレッドの処理が負荷で遅れる場合(テストの誤った失敗)の両方が、同じ「2 秒を超えた」になる。

### 取引 2: 引数の解釈と `--help`(`args::parse_args`)

```mermaid
sequenceDiagram
    participant L as lib run_cli_with
    participant P as args parse_args
    participant B as args build_command
    participant R as report Reporter
    participant S as deps Sink
    L->>P: parse_args(args)
    P->>P: lexopt で字句にし options の表を引く (-h -V は先取り)
    alt help
        P-->>L: ParsedArgs Help
        L->>R: show(Help)
        R->>S: write_out(USAGE の英語か日本語)
    else
        P->>B: build_command(tokens)
        B->>B: collect_tokens command_kind check_options fill_options check_operands
        B-->>L: ParsedArgs Command または 最初の UsageError
    end
```

テキストの代替: `parse_args` は `lexopt` で引数を字句にし、`options.rs` の表で長い名前を引く。`-h`・`-V` は誤りより先に返す。`Help` なら `Reporter` が `messages::USAGE` の言語に合う全文を標準出力へ書き、0 で終わる。そうでなければ `build_command` が手順の関数(`collect_tokens`、`command_kind`、`check_options`、`fill_options`、`check_operands`)で検査と組み立てをし、最初の誤りだけを返す。

### 取引 3: 定義の検査(`definition::walk::walk`)

```mermaid
flowchart TD
    a["walk(root)"] --> b["check_keys ROOT_KEYS"]
    b --> c["pipeline_section: pipeline_retry (retry.rs), pipeline_head (values.rs, env.rs), log_dir"]
    a --> d["job ごと: check_keys JOB_KEYS, values.rs の string command exit_codes, transition.rs, retry.rs, env.rs"]
    d --> e["cross_check.rs: ID の一意, 遷移先, check_exit_codes, check_retry, check_unset_env"]
    e --> f{"誤りが無い?"}
    f -- yes --> g["build_jobs と PipelineDefinition"]
    f -- no --> h["誤りを位置で安定に並べて返す"]
```

テキストの代替: `walk` は根のキーを検査し、`[pipeline]` を読む。ジョブごとにキー、値、遷移、`retry`、`env` を子モジュールのメソッドで読む。その後ジョブをまたぐ検査をし、誤りが無ければジョブを組み立てて返し、あれば位置で安定に並べて返す。

### 取引 4: 表示(`Reporter::show`)

```mermaid
sequenceDiagram
    participant F as 流れ
    participant R as report Reporter (mod.rs)
    participant N as report render.rs と lines.rs
    participant S as deps Sink
    F->>R: show(sink, event)
    R->>R: event.level()
    alt Error または Notice
        R->>N: render の振り分け (変種ごとのメソッド)
        R->>S: write_err
    else Verbose
        R->>N: -v のときだけ
        R->>S: write_err
    else Output
        R->>N: render
        R->>S: write_out
    end
```

テキストの代替: 流れは `DisplayEvent` を作って `show` に渡す。水準で出し方を決め、`render` が変種ごとのメソッド(`render.rs`)と 1 行の組み立て(`lines.rs`)とエスケープ(`escape.rs`)で文を作る。Error・Notice は常に、Verbose は `-v` のときだけ標準エラーへ、Output は標準出力へ書く。

### 取引 5: `conductor watch --follow`

```mermaid
flowchart TD
    a["run_watch"] --> b["start_signals (失敗は 70)"]
    b --> d["follow_watch"]
    d --> e{"合図?"}
    e -- yes --> z0["0"]
    e -- no --> f["read_state_raw"]
    f --> g{"結果"}
    g -- "有る" --> h["表を描く"]
    h --> i{"pipeline_activity"}
    i -- "完了 または 止まった" --> z1["0"]
    i -- "動いている" --> w["interval 秒待つ"]
    g -- "無い 2 回" --> z2["0"]
    g -- "読めない 3 回 ほか" --> z4["65"]
    w --> e
```

テキストの代替: 合図が立てば 0。ステートを読み直し、有れば表を描いて、完了か止まったなら 0、動いていれば待つ。一度見えたステートが 2 回続けて無ければ 0。読めないのが 3 回続くか、ほかの誤りは 65。

### 取引 7: `graph`、`validate`、`convert`、`init`、`--dry-run`

- `graph`: `check_definition_and_env` →(`--state`)ステートの読み取りと照合 → `build_graph` → `render_text`・`render_mermaid`・`render_dot` → 標準出力。
- `--dry-run`: `dry_run::enter_flow` → `plan_pipeline` → `render_plan`。
- `validate`: 成功は 0(`-v` で 1 行)、誤りは 64。`convert`: 成功は標準出力、失敗は 67。`init`: `render_template` → 標準出力か `create_file`(既にあれば 69)。

## 並行性とシグナル

cli は専用のスレッド(UNIX は `signal-hook`、Windows は `ctrlc`)でシグナルを受け、`InterruptSignal` に最初の番号を立てる。runtime の待ちのくり返し(1〜10ms の `try_wait`)が子に 1 回だけ転送する。`log_dir` があるときは、流れごとに 1 つの写すスレッド(`conductor-log-copier`)が動き、`Mutex` の中のファイルへ順に書く。リトライの待機と `watch --follow` の待ちは 50ms 以下の間隔で合図を見る。
