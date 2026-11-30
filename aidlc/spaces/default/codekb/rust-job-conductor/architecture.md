# アーキテクチャ

## Architecture Analysis

### System Overview

4 クレートの Cargo ワークスペースで構成する、単一バイナリの CLI。`conductor-cli` が唯一の調整役で、`conductor-core`(定義の検証と、純粋な判断・記録・時刻・図・計画)、`conductor-runtime`(プロセスの起動と出力の写し、ログのファイル、時計、ファイルの入出力)、`conductor-converter`(YAML と TOML の変換)を、決まった順に呼ぶ。入出力の副作用は、core の `definition::intake`、runtime の入出力のモジュール、cli の `deps`・`platform`、converter の `intake` に閉じ込めてある。

### Architectural Style

レイヤー型のモジュラー・モノリス(単一プロセス、単一バイナリ、同期処理。非同期ランタイムは無い)。

- 依存は一方向: cli → {core, runtime, converter}、runtime → core(詳細は `dependencies.md`)。
- 「純粋な判断」と「入出力」の分離: core の `flow`、`time`、`consistency`、`envfile`、`graph`、`plan` は引数だけから結果を決める。現在の時刻は runtime の `clock::now` だけが取る。
- 差し替え口(trait `Runtime`・`Sink`・`Env`・`Signals`。`crates/cli/src/deps.rs`)で、流れのテストに偽の実装を注入する。runtime の中の時間の上限(`runner.rs` の `DRAIN_LIMIT`)と時計(`Instant::now()`)は差し替えの口を持たない。
- クレートの中の可視性: cli は `lib.rs` で全モジュールを private にし、公開は `run_cli`・`run_cli_with`・`install_panic_hook` と差し替え口だけ。core の `definition::walk` と converter の `resolve` も crate の中。
- 大きなモジュールの子への分割(v0.10.4): `definition/walk/`、`args/`、`report/`。親は `pub use` で今のパスを保つ。この intent は関数の単位の分割で、ファイルとモジュールの構成は変えない。
- OS 差は `platform` モジュールに閉じ込める(runtime と cli に各 1 つ)。`unsafe` は runtime の `platform/unix.rs` の `libc::kill` 1 か所だけ。
- 文書と実装の結び: README はテスト(`crates/cli/src/tests/docs.rs`、`crates/cli/tests/msrv_consistency.rs`)と CI の `docs-check` で、仕様書の数は `crates/cli/tests/spec_numbers.rs` で、仕様書の `--help` の全文は `docs.rs`(v0.10.5)で実装と結ばれる。

### Component Relationships

```mermaid
flowchart TD
    main["main.rs (conductor)"] --> runcli["run_cli / run_cli_with (lib.rs)"]
    runcli --> args["args/"]
    runcli --> ctx["ctx::Ctx"]
    ctx --> run["run.rs run_individual"]
    ctx --> pipe["pipeline.rs run_pipeline"]
    ctx --> dry["dry_run.rs"]
    ctx --> aux["aux_commands.rs"]
    run --> step["step.rs run_step / run_job_with_retry"]
    pipe --> step
    ctx --> report["report/"]
    ctx --> deps["deps.rs (Runtime Sink Env Signals)"]
    ctx --> plat["platform"]
    deps --> core["conductor-core"]
    deps --> rt["conductor-runtime (runner: copier threads)"]
    deps --> conv["conductor-converter (resolve: Walker)"]
    step --> core
    dry --> core
    aux --> core
    rt --> core
```

テキストの代替: `main` が `run_cli` を呼ぶ。`run_cli_with` は引数を解釈し(`args`)、`Ctx` を作って、コマンドごとに `run`(`run_individual`)・`pipeline`(`run_pipeline`)・`aux_commands` へ振り分ける(`--dry-run` は `dry_run`)。`run` と `pipeline` は 1 つのジョブの手順を `step`(`run_step` → `run_job_with_retry`)に任せる。`Ctx` は表示(`report`)、差し替え口(`deps`)、シグナル(`platform`)を持つ。`deps` の本番の実装が core・runtime・converter を呼ぶ。converter の展開は `resolve.rs` の `Walker` が行う。runtime の `runner` は、ログのあるときに流れごとの写すスレッドを動かす。

### Data Flow

1. 引数 → `parse_args` → `ParsedArgs`。誤りは最初の 1 つ(68)。`--help` は `messages::USAGE`(標準出力、0)。
2. 定義ファイル → `load_definition`(Intake → Parse → Depth → VersionCheck → Walk)。誤りは位置で安定に並べて返す(64)。
3. `check_command` で全ジョブの command を検査。run ID の決定、`.env` の読み取り、ステートの読み込みと照合。
4. ジョブごとに `decide_from_state` → `run_step`(試行ごとに `merge_env` → `now` → `end_attempt`(リトライのとき)→ `start_attempt` → `write_state(Fast)` → `run_job` → `now` → 警告 → `retry_decision` →(リトライなら知らせて待つ)→ `end_attempt`)→ 分類と記録 → `write_state(Durable)`。
5. `run_job` は、ログの指定があれば子の出力をパイプで受け、流れごとの写すスレッドが端末とファイルへ書く。子の終了の後、写すスレッドの終わりを最大 2 秒待ち、待ち切れたら `output_cut_short`(表示は `LogOutputCutShort`、Notice)。
6. 表示は `DisplayEvent` を `Reporter` が英日の文にし、水準(Error・Notice・Verbose・Output)に従って出す。

### Key Design Decisions

- ジョブはシェルを介さず直接起動する。command は解釈・展開しない。
- 出力の写しは、出力を溜めず 8 KiB ずつ、端末へ書いて flush してからファイルへ同じバイト列を書く。待ちは「子の終了の後の 2 秒」に限り、孫が書き手を持ち続けても戻る(BR4.5)。上限は本番の定数で、テストの都合で変えない。
- ステートは原子的に置き換える。読み取りは厳格(知らないキーは壊れたステート)。試行の始まりは `Fast`、結果は `Durable` で書き、リトライの待ちの間は書かない。
- エラー表示は固定の文だけで組み立て、入力に由来する文字列は escape して切り詰める。
- YAML の展開は明示のスタックで行い(再帰を使わない)、上限(要素数、文字の大きさ、深さ)を超えた時点で打ち切る。表せない値は最初の 1 つを記録し、上限の超過より後に返す。

### Improvement Opportunities

- cli の実バイナリのログのテスト(`binary_log.rs` の 5 つ)が、負荷のもとで写すスレッドが 2 秒のうちに終わることを前提にしている(この intent の依頼 1)。runtime の側は v0.10.5 で補助の `--await-log` に直した。
- 長い関数(`run_job_with_retry` 114 行、`Walker::deliver` 109 行、`run_pipeline` 99 行)(この intent の依頼 2)。
- 同じ 2 秒の前提は `windows_demo.rs` の場面 15、`signals_real.rs:64` にもある(依頼の外)。
- 使い方の表が、`args/`、`report/messages.rs` の `USAGE`、README、仕様書 08 章の 8 節にある(全文の一致は v0.10.5 で検査されるようになった)。
- `watch --follow` の「止まった」の判定は、エラーで止まったステートと再開の直前を見分けられない(README の注意で補う)。

## Interaction Diagrams

### 取引 1: `conductor pipeline <name>`(一括実行。`run_pipeline`、この intent の依頼 2)

```mermaid
sequenceDiagram
    participant U as スケジューラ
    participant P as cli run_pipeline
    participant CTX as cli Ctx
    participant STEP as cli step
    participant CORE as core
    U->>P: pipeline nightly --run-id X
    P->>CTX: enter_flow と prepare_session(check_pipeline)
    CTX->>CORE: load_definition, check_command, load_env_files, read_state, check_consistency
    loop 定義の記述順の各ジョブ
        P->>CORE: decide_from_state(current)
        alt Reject
            P-->>U: 66
        else Skip
            P->>STEP: record_skip (変わったときだけ Durable)
            P->>CTX: show JobSkipped
            P->>P: 完了なら finish
        else Run
            P->>STEP: run_step(current.take())
            P->>P: エラーか分類なしなら停止、完了なら finish
            P->>CTX: 合図があれば apply_interrupt を Durable で書き、128 + 番号
        end
    end
    P-->>U: 0 またはジョブのコード
```

テキストの代替: `run_pipeline` は入口(`enter_flow`、`prepare_session`)の後、記述順の各ジョブについて `decide_from_state` で決める。Reject は 66。Skip は `record_skip` で記録して `JobSkipped` を出し、完了なら `finish`。Run は `run_step` に `current` を移して実行し、結果を「エラーか分類なし → 停止」「完了 → `finish`」「合図 → 再開位置を `Durable` で書いて 128 + 番号」の順に見る。ループを抜けたら完了を判定できない 65。

### 取引 2: 1 つのジョブの試行とリトライ(`run_job_with_retry`、この intent の依頼 2)

```mermaid
sequenceDiagram
    participant S as cli run_step
    participant R as cli run_job_with_retry
    participant RT as deps Runtime
    participant CORE as core
    participant C as Ctx (write と show)
    S->>R: run_job_with_retry(state)
    loop 試行ごと
        R->>CORE: merge_env(attempt)
        R->>RT: now (started_at)
        R->>CORE: end_attempt (前の試行があれば) と start_attempt
        R->>C: write Fast (失敗は 65 で起動しない)
        R->>RT: run_job(line, env, unset, signal, LogTarget)
        R->>RT: now (ended_at。NotStarted なら cancel_attempt)
        R->>C: report_log_warnings
        R->>CORE: retry_decision
        alt リトライしない
            R->>CORE: end_attempt
            R-->>S: (execution, log)
        else リトライ
            R->>C: show RetryScheduled
            R->>RT: wait(wait_secs)
            alt 中断
                R->>CORE: end_attempt (持っていた時刻)
                R-->>S: (not_started, default)
            end
        end
    end
    S->>CORE: classify_and_decide, apply_outcome
    S->>C: write Durable
```

テキストの代替: 試行ごとに環境を作り、時刻を取り、前の試行を閉じてから新しい試行を足して `Fast` で書く。起動し、終わりの時刻を取り、ログの警告を出し、リトライを判断する。リトライしなければ試行を閉じて返す。リトライならリトライの知らせを出して待ち、中断されたら持っていた時刻で閉じて「起動していない」を返す。`run_step` が分類・記録し、`Durable` で 1 回書く。

### 取引 3: ログつきの `run_job`(出力の写しと待ち切り。この intent の依頼 1)

```mermaid
sequenceDiagram
    participant T as 呼び手 (step)
    participant R as runtime run_with_log
    participant C as 子プロセス (補助)
    participant O as 写すスレッド (stdout と stderr)
    participant F as 端末とログのファイル
    T->>R: run_job(line, env, unset, signal, Some(target))
    R->>R: open_log_file (起動の前に作る)
    R->>C: spawn (stdout と stderr はパイプ)
    R->>O: start_copier を 2 つ
    loop 子が書く間
        C->>O: パイプに書く
        O->>F: 端末へ書いて flush、続けてファイルへ書く
    end
    opt 補助の await-log
        C->>F: ログの大きさが書いた量に届くまで 10ms ごとに見る
    end
    C-->>R: 終了 (wait_loop で観測)
    R->>R: wait_copiers(DRAIN_LIMIT 2 秒)
    alt 全員が送り手を手放す
        R-->>T: output_cut_short は None
    else 2 秒で Timeout
        R->>O: stop を立てる
        R-->>T: output_cut_short は Some(path)
    end
```

テキストの代替: ログの指定があると、`run_job` は起動の前にログのファイルを作り、子の標準出力と標準エラーをパイプにして起動する。写すスレッドは読んだ分を端末へ書いてからファイルへ書く。子の終了を観測した後で、写すスレッドの終わりを最大 2 秒待つ。補助が `--await-log` で「ログの大きさが書いた量に届くまで終わらない」と、子の終了の時点で残りの仕事は EOF の読み取りだけになる(runtime のテストは v0.10.5 でこの形。cli の補助にはまだこの口が無い)。

### 取引 4: YAML の展開(`resolve` の `Walker`。この intent の依頼 2)

```mermaid
flowchart TD
    a["Walker::run"] --> b["enter(node): スカラーは値、コレクションはフレームを積む (上限の確認)"]
    b --> c{"値ができた?"}
    c -- "yes、スタックが空" --> z["値を返す"]
    c -- "yes" --> d["deliver(value)"]
    d --> e{"いちばん内側のフレーム"}
    e -- Seq --> f["items に足す"]
    e -- "Map の Key" --> g["文字列でなければ record NON_STRING_KEY、KeyDone へ"]
    e -- "Map の Val" --> h["seen に入れて entries へ。重複なら DUPLICATE_KEY"]
    e -- "Map の MergeVal" --> i["マップの並びにして merges へ。違えば MERGE_NOT_MAP"]
    f --> n["next_child"]
    g --> n
    h --> n
    i --> n
    c -- no --> n
    n --> b
```

テキストの代替: `run` はノードに入り、値ができたら `deliver` でいちばん内側のフレームに渡す。並びなら足す。マップなら段階(`Phase`)に従い、キーでは文字列でないキーを記録し、値では重複を確かめて足し、マージキーの値ではマップの並びにして後で合わせる。続けて `next_child` が次の子を決め、フレームが終われば値を返す。`record` と `error_at` は今の段階から経路を作るので、段階を書き換える前に呼ぶ。

### 取引 5: 引数の解釈と表示

- `parse_args`(`lexopt` の字句 → `options.rs` の表 → `build_command` の手順)。最初の誤りだけを返す。`Help` は `USAGE` の全文を標準出力へ。
- 表示は `Reporter::show` が水準で出し先を決める。Error・Notice は常に標準エラー、Verbose は `-v` のときだけ標準エラー、Output は標準出力。

### 取引 6: `watch --follow`、`graph`、`validate`、`convert`、`init`、`--dry-run`

- `watch --follow`: 合図で 0。ステートを読み直し、完了か止まったなら 0、動いていれば待つ。一度見えたステートが 2 回続けて無ければ 0。読めないのが 3 回続けば 65。
- `graph`: 定義と `.env` の検査 →(`--state`)ステートの読み取りと照合 → `build_graph` → text・Mermaid・DOT。
- `--dry-run`: `dry_run::enter_flow` → `plan_pipeline`・`plan_run` → `render_plan`。
- `validate`: 成功は 0、誤りは 64。`convert`: 成功は標準出力、失敗は 67。`init`: 標準出力か `create_file`(既にあれば 69)。

## 並行性とシグナル

cli は専用のスレッド(UNIX は `signal-hook`、Windows は `ctrlc`)でシグナルを受け、`InterruptSignal` に最初の番号を立てる。runtime の待ちのくり返し(1〜10ms の `try_wait`)が子に 1 回だけ転送する。`log_dir` があるときは、流れごとに 1 つの写すスレッド(`conductor-log-copier`)が動き、`Mutex` の中のファイルへ順に書く。リトライの待機と `watch --follow` の待ちは 50ms 以下の間隔で合図を見る。
