// Copyright 2026 agwlvssainokuni
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! テスト専用の補助の実行ファイル(配布には使わない。NFR5.1)。`unsafe` も `libc` も使わない。
//!
//! `conductor-cli-test-helper [--out <file>] [--await-log <dir> <stem>] <mode> [args...]`
//!
//! `--out` を指定すると、`pid=`・`ready`・`ran=` などの記録を、そのファイルに追記する(テストは、
//! ジョブの標準出力を、`conductor` を介して読めないことがある)。指定がなければ、標準出力に書く。
//!
//! `--await-log <dir> <stem>`(v0.10.6 の BR1.1〜BR1.5): `say` と `flood` のモードで、書き終えて flush
//! した後、終わる前に、`<dir>` の中の `<stem>.<時刻>.<試行>.log` の形のファイル(ログのファイル)の大きさが、
//! このモードが標準出力と標準エラーに書いた合計のバイト数以上になるまで、10 ms ごとに見て待つ。
//! こうすると、子が終わった時点で出力はすべてログに入っており、写すスレッドの残りの仕事は EOF を読む
//! ことだけになる。
//! - 試行の番号は、環境変数 `CONDUCTOR_ATTEMPT` から読む。無い、または 1 以上の整数でなければ、待たずに
//!   1 行を標準エラーに書き、終了コード 98 で終わる(BR1.2)。
//! - 時刻は 16 文字で、9 文字目が `T`、16 文字目が `Z`、ほかは数字。形に当たる名前がちょうど 1 つで、
//!   その大きさが足りたときに待ちを終える。0 個、2 個以上、ディレクトリが読めない、大きさが足りない、の
//!   いずれかなら待ち続ける(BR1.3)。
//! - 待つ上限は 10 秒。超えたら、何を待っていたかを 1 行で標準エラーに書き、終了コード 98 で終わる(BR1.4)。
//! - 大きさは `std::fs::metadata` だけで読み、ファイルを開かない(BR1.5)。
//! - `--out` と一緒に渡したときは待たない。ほかのモードでは、受け取っても使わない(BR1.1)。
//!
//! | モード | 動作 |
//! |--------|------|
//! | `exit <n>` | 終了コード n で終わる |
//! | `run <label> <n>` | `ran=<label>` を記録して、終了コード n で終わる(ジョブの流れのテスト用) |
//! | `echo <args...>` | 引数を、1 つずつ `arg[i]="..."` で標準出力に書く |
//! | `env <NAME>...` | 環境変数の値を、`env[NAME]=Some("...")` / `None` で標準出力に書く |
//! | `say <out-text> <err-text> [n]` | 標準出力と標準エラーに、そのまま書いて、終了コード n(既定 0)で終わる(`--await-log` があれば、終わる前に待つ) |
//! | `sleep [seconds]` | `pid=N` と `ready` を記録して眠り続ける(秒数があれば、その後 99 で終わる)。ハンドラは持たず、シグナルは既定の動作で終わる |
//! | `timing` | 起動の直後と終了の直前に、UNIX 時刻(ナノ秒)を、`start_ns=`・`end_ns=` で書いて終わる |
//! | `burn <ms>` | 指定のミリ秒、CPU を使い続けて終わる(CPU 時間の測定用) |
//! | `flood <bytes>` | 64 バイトごとに改行する英小文字の並び(`i` バイト目は、64 で割った余りが 63 なら改行、それ以外は `a` + 余り % 26)を、標準出力に指定のバイト数だけ書いて終わる(ログの大量の出力の確かめ。`--await-log` があれば、flush の後に待つ) |
//!
//! 時刻は、プロセスをまたいで比べられる `SystemTime`(UNIX 時刻)で出す(`Instant` は、プロセスをまたいだ
//! 値を持たず、`unsafe` なしでは、取り出せないため)。

#![forbid(unsafe_code)]

use std::fs::OpenOptions;
use std::io::Write;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// `--await-log` の待つ上限(BR1.4。テストの 30 秒の上限より短くする)。
const AWAIT_LIMIT: Duration = Duration::from_secs(10);
/// `--await-log` の大きさを見る間隔。
const AWAIT_INTERVAL: Duration = Duration::from_millis(10);
/// `--await-log` の待ちが尽きた、または試行の番号を読めないときの終了コード。
const AWAIT_EXIT_CODE: i32 = 98;

fn unix_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// 名前が `<stem>.<YYYYMMDDTHHMMSSZ>.<attempt>.log` の形か(BR1.3)。
fn is_log_name(name: &str, stem: &str, attempt: u32) -> bool {
    let Some(rest) = name.strip_prefix(stem).and_then(|r| r.strip_prefix('.')) else {
        return false;
    };
    let Some(time) = rest.strip_suffix(&format!(".{attempt}.log")) else {
        return false;
    };
    let b = time.as_bytes();
    b.len() == 16
        && b[8] == b'T'
        && b[15] == b'Z'
        && b[..8].iter().chain(&b[9..15]).all(u8::is_ascii_digit)
}

/// `dir` の中の、形に当たるファイルの数と、ちょうど 1 つのときのその大きさ(BR1.3、BR1.5)。
/// ディレクトリが読めなければ、0 個とみなす。
fn find_log(dir: &str, stem: &str, attempt: u32) -> (usize, u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (0, 0);
    };
    let matched: Vec<std::path::PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| is_log_name(&e.file_name().to_string_lossy(), stem, attempt))
        .map(|e| e.path())
        .collect();
    let size = match matched.as_slice() {
        [only] => std::fs::metadata(only).map(|m| m.len()).unwrap_or(0),
        _ => 0,
    };
    (matched.len(), size)
}

/// ログのファイルの大きさが `expected` バイト以上になるまで待つ(BR1.2〜BR1.4)。試行の番号を
/// 読めなければすぐに、上限を超えたら待った後に、1 行を標準エラーに書き、終了コード 98 で終わる。
fn await_log(dir: &str, stem: &str, expected: u64) {
    let attempt = std::env::var("CONDUCTOR_ATTEMPT")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|n| *n >= 1);
    let Some(attempt) = attempt else {
        eprintln!(
            "conductor-cli-test-helper: await-log: CONDUCTOR_ATTEMPT is not a positive integer"
        );
        std::process::exit(AWAIT_EXIT_CODE);
    };
    let deadline = Instant::now() + AWAIT_LIMIT;
    loop {
        let (count, found) = find_log(dir, stem, attempt);
        if count == 1 && found >= expected {
            return;
        }
        if Instant::now() >= deadline {
            eprintln!(
                "conductor-cli-test-helper: await-log: waited {}s for {expected} bytes in the log, found {found} ({count} matching files)",
                AWAIT_LIMIT.as_secs()
            );
            std::process::exit(AWAIT_EXIT_CODE);
        }
        std::thread::sleep(AWAIT_INTERVAL);
    }
}

fn main() {
    let started = unix_nanos();
    let mut args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

    let mut out_path: Option<String> = None;
    if args.first().map(String::as_str) == Some("--out") && args.len() >= 2 {
        args.remove(0);
        out_path = Some(args.remove(0));
    }

    // `--await-log <dir> <stem>`。後ろに 2 つの引数が無ければ、選択肢として扱わない(`--out` と同じ読み方)。
    let mut await_log_at: Option<(String, String)> = None;
    if args.first().map(String::as_str) == Some("--await-log") && args.len() >= 3 {
        args.remove(0);
        let dir = args.remove(0);
        let stem = args.remove(0);
        await_log_at = Some((dir, stem));
    }
    // `--out` と一緒のときは待たない(BR1.1)。
    if out_path.is_some() {
        await_log_at = None;
    }
    // 書き終えた後、終わる前に待つ(`say` と `flood` だけが呼ぶ)。
    let await_written = |written: u64| {
        if let Some((dir, stem)) = &await_log_at {
            await_log(dir, stem, written);
        }
    };

    let emit = |line: String| match &out_path {
        Some(path) => {
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
                let _ = writeln!(file, "{line}");
            }
        }
        None => println!("{line}"),
    };

    let mode = if args.is_empty() {
        String::new()
    } else {
        args.remove(0)
    };
    let number = |index: usize, default: i32| {
        args.get(index)
            .and_then(|a| a.parse::<i32>().ok())
            .unwrap_or(default)
    };

    match mode.as_str() {
        "exit" => std::process::exit(number(0, 2)),
        "run" => {
            let label = args.first().cloned().unwrap_or_default();
            emit(format!("ran={label}"));
            std::process::exit(number(1, 0));
        }
        "echo" => {
            for (i, a) in args.iter().enumerate() {
                println!("arg[{i}]={a:?}");
            }
        }
        "env" => {
            for name in &args {
                println!("env[{name}]={:?}", std::env::var(name).ok());
            }
        }
        "say" => {
            let out_text = args.first().cloned().unwrap_or_default();
            let err_text = args.get(1).cloned().unwrap_or_default();
            print!("{out_text}");
            eprint!("{err_text}");
            let _ = std::io::stdout().flush();
            let _ = std::io::stderr().flush();
            await_written((out_text.len() + err_text.len()) as u64);
            std::process::exit(number(2, 0));
        }
        "sleep" => {
            emit(format!("pid={}", std::process::id()));
            emit("ready".to_string());
            match args.first().and_then(|a| a.parse::<u64>().ok()) {
                Some(seconds) => {
                    std::thread::sleep(Duration::from_secs(seconds));
                    std::process::exit(99);
                }
                None => loop {
                    std::thread::sleep(Duration::from_secs(3600));
                },
            }
        }
        "timing" => {
            println!("start_ns={started}");
            println!("end_ns={}", unix_nanos());
        }
        "burn" => {
            let limit =
                Duration::from_millis(args.first().and_then(|a| a.parse().ok()).unwrap_or(100));
            let begin = Instant::now();
            let mut x: u64 = 1;
            while begin.elapsed() < limit {
                x = x
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                std::hint::black_box(x);
            }
        }
        "flood" => {
            let total: usize = args.first().and_then(|a| a.parse().ok()).unwrap_or(0);
            let block: Vec<u8> = (0..64usize)
                .map(|i| {
                    if i == 63 {
                        b'\n'
                    } else {
                        b'a' + (i % 26) as u8
                    }
                })
                .collect();
            let mut out = std::io::stdout().lock();
            let mut left = total;
            while left > 0 {
                let n = left.min(block.len());
                if out.write_all(&block[..n]).is_err() {
                    std::process::exit(3);
                }
                left -= n;
            }
            let _ = out.flush();
            drop(out);
            await_written(total as u64);
        }
        _ => std::process::exit(2),
    }
}
