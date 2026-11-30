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

//! ステートの読み込み(StateReader。BR2.1〜BR2.3、NFR4.3、NFR4.5、NFR4.7)。
//!
//! パスの種別の確認(通常のファイルでなければ開かない)→ 開いたハンドルの種別と大きさの確認 →
//! 上限 + 1 バイトまでの読み取り(`bounded_read::read_regular_file`)→ 長さ 0 は空 → UTF-8 →
//! TOML → 版の確認(先) → 型付きの構造への走査と内容の矛盾の検査 → `completed` は空として返す。
//! 失敗の表示は、kind ごとの固定の文と、ステートファイルのパスだけで組み立てる。

use std::collections::HashSet;
use std::path::Path;

use conductor_core::{
    Attempt, JobState, JobStatus, PipelineState, RunId, SkipReason, Timestamp, parse_rfc3339,
};

use crate::bounded_read::{ReadFailure, read_regular_file};
use crate::error::{StateError, StateErrorKind, reason};
use crate::types::StateLocation;

/// ステートファイルの大きさの上限(1 MiB)。
pub(crate) const MAX_STATE_BYTES: u64 = 1024 * 1024;

/// 書式の版(初版)。
pub(crate) const FORMAT_VERSION: i64 = 1;

/// ステートを読む(契約 C3 の `read_state`。W2)。
///
/// 入力は、定義ファイルのパスと run ID。ステートファイルの場所は、同じディレクトリの
/// `<定義ファイル名>.state`(run ID があれば `<定義ファイル名>.<run-id>.state`。BR2.1、FR3.1)。
/// 中身の `run_id` が、ファイル名の run ID と食い違えば `corrupt`(FR3.2)。
///
/// - ファイルが存在しない、長さが 0、または `completed` が `true`(完了の初期化が、失敗または
///   中断されて残ったもの)のとき、`Ok(None)`(空のステート)。
/// - 読めない: `unreadable`。大きさが上限(1 MiB)を超える: `tooLarge`。TOML として読めない、
///   内容に誤りや矛盾がある: `corrupt`。版が 1 でない: `versionMismatch`(版の確認は、
///   ほかの検査より先)。
///
/// ファイルは、読み取りでは消さない。
pub fn read_state(
    definition_path: &Path,
    run_id: Option<&RunId>,
) -> Result<Option<PipelineState>, StateError> {
    Ok(read_state_raw(definition_path, run_id)?.filter(|state| !state.completed))
}

/// ステートを、完了のものも含めて、そのまま読む(`watch` と `graph --state` が使う。FR3.1、FR3.4)。
///
/// 場所・読み取り・検査(版、破損、run ID の食い違い、大きさの上限)は、[`read_state`] と同じ。
/// 違いは、`completed` が `true` のステートを、空にせず、返すことだけ。ファイルがない、
/// または長さが 0 のときは `Ok(None)`。ファイルは、読み取りでは消さない。
pub fn read_state_raw(
    definition_path: &Path,
    run_id: Option<&RunId>,
) -> Result<Option<PipelineState>, StateError> {
    let location = StateLocation::of(definition_path, run_id);
    let path = location.path();
    // 上限(1 MiB)つきで、通常のファイルだけを読む(形 B。`.env` の読み込みと共有する)。通常のファイルで
    // ない(名前付きパイプ、ディレクトリ、デバイスへのリンクなど)は、開かずに `unreadable`。
    let bytes = match read_regular_file(path, MAX_STATE_BYTES) {
        Ok(bytes) => bytes,
        Err(ReadFailure::Missing) => return Ok(None),
        Err(ReadFailure::Unreadable) => {
            return Err(StateError::new(
                path,
                StateErrorKind::Unreadable,
                reason::UNREADABLE,
            ));
        }
        Err(ReadFailure::TooLarge) => {
            return Err(StateError::new(
                path,
                StateErrorKind::TooLarge,
                reason::TOO_LARGE,
            ));
        }
    };
    parse_state_raw_for(&bytes, run_id).map_err(|e| StateError::new(path, e.kind, e.reason))
}

/// `reset --all` の候補のファイルを、中身で見分けた結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Inspected {
    /// 中身の `run_id` が、名前の run ID と一致する(読める。完了のまま残ったものを含む)。
    Ours,
    /// 読めるが、中身の `run_id` がない、または値が違う(別の定義のステートの可能性)。
    NotOurs,
    /// 読めない、または壊れている。
    Broken,
}

/// 名前が `<定義>.<run-id>.state` の形のファイルを、中身で見分ける。
pub(crate) fn inspect_run_state(path: &Path, run_id: &RunId) -> Inspected {
    // ファイルが無い、読めない(通常のファイルでないを含む)、上限を超える、はどれも読めないものとして扱う。
    let Ok(bytes) = read_regular_file(path, MAX_STATE_BYTES) else {
        return Inspected::Broken;
    };
    match parse_state_raw_for(&bytes, Some(run_id)) {
        // 空のファイルは、中身の run_id がなく、だれのものか分からない。
        Ok(None) => Inspected::NotOurs,
        Ok(Some(_)) => Inspected::Ours,
        Err(ParseFailure {
            cause: FailureCause::RunIdMismatch,
            ..
        }) => Inspected::NotOurs,
        Err(_) => Inspected::Broken,
    }
}

/// パスを持たない、解釈の失敗。
struct ParseFailure {
    kind: StateErrorKind,
    reason: &'static str,
    /// 失敗の原因(`reset --all` の見分けに使う。理由の文では比べない)。
    cause: FailureCause,
}

/// 解釈の失敗の原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FailureCause {
    /// ファイル名の run ID と中身の `run_id` が違う(FR3.2)。
    RunIdMismatch,
    /// そのほか。
    Other,
}

fn corrupt(reason: &'static str) -> ParseFailure {
    ParseFailure {
        kind: StateErrorKind::Corrupt,
        reason,
        cause: FailureCause::Other,
    }
}

/// ファイル名の run ID と中身の `run_id` の食い違い(`corrupt`。FR3.2)。
fn run_id_mismatch() -> ParseFailure {
    ParseFailure {
        cause: FailureCause::RunIdMismatch,
        ..corrupt(reason::RUN_ID_MISMATCH)
    }
}

/// 読み取ったバイト列を、ステートにする。空のファイルは `Ok(None)`。完了のステートも、そのまま返す
/// (空として扱うのは [`read_state`]。BR2.3、FR3.1、FR3.4)。
///
/// `expected_run_id` は、ファイル名の run ID。中身の `run_id` と一致しなければ `corrupt`(FR3.2)。
fn parse_state_raw_for(
    bytes: &[u8],
    expected_run_id: Option<&RunId>,
) -> Result<Option<PipelineState>, ParseFailure> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| corrupt(reason::NOT_UTF8))?;
    let table: toml::Table = text.parse().map_err(|_| corrupt(reason::NOT_TOML))?;

    // 版の確認は、ほかのキーや型の検査より先(将来の版が、未知のキーで corrupt にならないように)。
    match table.get("format_version") {
        None => return Err(corrupt(reason::NO_VERSION)),
        Some(toml::Value::Integer(v)) if *v == FORMAT_VERSION => {}
        Some(toml::Value::Integer(_)) => {
            return Err(ParseFailure {
                kind: StateErrorKind::VersionMismatch,
                reason: reason::UNSUPPORTED_VERSION,
                cause: FailureCause::Other,
            });
        }
        Some(_) => return Err(corrupt(reason::BAD_VERSION_TYPE)),
    }

    Ok(Some(walk(&table, expected_run_id)?))
}

const TOP_KEYS: [&str; 10] = [
    "format_version",
    "run_id",
    "definition_key",
    "definition_path",
    "pipeline_name",
    "job_order",
    "job",
    "resume_job_id",
    "end_reached",
    "completed",
];

const JOB_KEYS: [&str; 5] = ["id", "status", "exit_code", "skip_reason", "attempt"];

/// `[[job.attempt]]` のキー(開始と終了の時刻だけ。v0.10.0 の U6 の BR2.2)。
const ATTEMPT_KEYS: [&str; 2] = ["started_at", "ended_at"];

fn required<'a>(table: &'a toml::Table, key: &str) -> Result<&'a toml::Value, ParseFailure> {
    table.get(key).ok_or_else(|| corrupt(reason::MISSING_KEY))
}

fn as_string(value: &toml::Value) -> Result<String, ParseFailure> {
    value
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| corrupt(reason::WRONG_TYPE))
}

fn as_bool(value: &toml::Value) -> Result<bool, ParseFailure> {
    value.as_bool().ok_or_else(|| corrupt(reason::WRONG_TYPE))
}

fn walk(
    table: &toml::Table,
    expected_run_id: Option<&RunId>,
) -> Result<PipelineState, ParseFailure> {
    if table.keys().any(|k| !TOP_KEYS.contains(&k.as_str())) {
        return Err(corrupt(reason::UNKNOWN_KEY));
    }

    // ファイル名の run ID と中身の `run_id` の照合(FR3.2)。ほかのキーの検査より先に行う。
    let run_id = match table.get("run_id") {
        None => None,
        Some(v) => Some(as_string(v)?),
    };
    if run_id.as_deref() != expected_run_id.map(RunId::as_str) {
        return Err(run_id_mismatch());
    }

    // `definition_key` は必須のキーとして、存在と型(文字列)を確かめるだけで、持たない。
    as_string(required(table, "definition_key")?)?;
    let definition_path = as_string(required(table, "definition_path")?)?;
    let pipeline_name = as_string(required(table, "pipeline_name")?)?;
    let end_reached = as_bool(required(table, "end_reached")?)?;
    let completed = as_bool(required(table, "completed")?)?;

    let job_order = required(table, "job_order")?
        .as_array()
        .ok_or_else(|| corrupt(reason::WRONG_TYPE))?
        .iter()
        .map(as_string)
        .collect::<Result<Vec<_>, _>>()?;

    let jobs = required(table, "job")?
        .as_array()
        .ok_or_else(|| corrupt(reason::WRONG_TYPE))?;
    let mut job_states = Vec::with_capacity(jobs.len());
    for job in jobs {
        let job = job.as_table().ok_or_else(|| corrupt(reason::WRONG_TYPE))?;
        job_states.push(walk_job(job)?);
    }

    let resume_job_id = match table.get("resume_job_id") {
        None => None,
        Some(v) => Some(as_string(v)?),
    };

    // 内容の矛盾の検査(BR2.3)。
    let mut seen = HashSet::new();
    if !job_states.iter().all(|j| seen.insert(j.job_id.as_str())) {
        return Err(corrupt(reason::DUPLICATE_JOB));
    }
    let same_order = job_states.len() == job_order.len()
        && job_states
            .iter()
            .zip(&job_order)
            .all(|(j, id)| &j.job_id == id);
    if !same_order {
        return Err(corrupt(reason::ORDER_MISMATCH));
    }
    if let Some(resume) = &resume_job_id {
        if !job_order.contains(resume) {
            return Err(corrupt(reason::RESUME_NOT_IN_ORDER));
        }
        if completed {
            return Err(corrupt(reason::COMPLETED_WITH_RESUME));
        }
    }

    // `job_order` は、上の検査(`job_states` の並びとの一致、再開位置を含むこと)だけに使い、持たない。
    Ok(PipelineState {
        pipeline_name,
        definition_path,
        job_states,
        resume_job_id,
        end_reached,
        completed,
        run_id,
    })
}

fn walk_job(job: &toml::Table) -> Result<JobState, ParseFailure> {
    if job.keys().any(|k| !JOB_KEYS.contains(&k.as_str())) {
        return Err(corrupt(reason::UNKNOWN_KEY));
    }
    let job_id = as_string(required(job, "id")?)?;
    let status = JobStatus::parse(&as_string(required(job, "status")?)?)
        .ok_or_else(|| corrupt(reason::BAD_STATUS))?;
    let exit_code = match job.get("exit_code") {
        None => None,
        Some(v) => {
            let n = v.as_integer().ok_or_else(|| corrupt(reason::WRONG_TYPE))?;
            Some(i32::try_from(n).map_err(|_| corrupt(reason::WRONG_TYPE))?)
        }
    };
    let skip_reason = match job.get("skip_reason") {
        None => None,
        Some(v) => Some(
            SkipReason::parse(&as_string(v)?).ok_or_else(|| corrupt(reason::BAD_SKIP_REASON))?,
        ),
    };

    if (status == JobStatus::Skipped) != skip_reason.is_some() {
        return Err(corrupt(reason::SKIP_REASON_MISMATCH));
    }
    let has_result = matches!(
        status,
        JobStatus::Success | JobStatus::Warning | JobStatus::Error
    );
    if exit_code.is_some() && !has_result {
        return Err(corrupt(reason::EXIT_CODE_MISMATCH));
    }
    let attempts = match job.get("attempt") {
        None => Vec::new(),
        Some(v) => walk_attempts(v)?,
    };
    // 動いたジョブに試行が無いのは、v0.9.9 までのステートか壊れたステート(U6 の BR3.1)。
    if has_result && attempts.is_empty() {
        return Err(corrupt(reason::NO_ATTEMPT));
    }
    Ok(JobState {
        job_id,
        status,
        exit_code,
        skip_reason,
        attempts,
    })
}

/// `[[job.attempt]]` の表の並びを読む(v0.10.0 の U6 の BR2.1、BR2.2、BR3.2)。
///
/// 各表のキーは `started_at`(必須)と `ended_at`(任意)だけで、値は
/// `YYYY-MM-DDTHH:MM:SSZ` の文字列。`ended_at` が無くてよいのは最後の試行だけ。終わりが始まりより
/// 前でも誤りにしない(時計の戻り)。
fn walk_attempts(value: &toml::Value) -> Result<Vec<Attempt>, ParseFailure> {
    let tables = value
        .as_array()
        .ok_or_else(|| corrupt(reason::WRONG_TYPE))?;
    let mut attempts = Vec::with_capacity(tables.len());
    for table in tables {
        let table = table
            .as_table()
            .ok_or_else(|| corrupt(reason::WRONG_TYPE))?;
        if table.keys().any(|k| !ATTEMPT_KEYS.contains(&k.as_str())) {
            return Err(corrupt(reason::UNKNOWN_KEY));
        }
        let started_at = as_time(required(table, "started_at")?)?;
        let ended_at = match table.get("ended_at") {
            None => None,
            Some(v) => Some(as_time(v)?),
        };
        attempts.push(Attempt {
            started_at,
            ended_at,
        });
    }
    if let Some((_, earlier)) = attempts.split_last()
        && earlier.iter().any(|a| a.ended_at.is_none())
    {
        return Err(corrupt(reason::UNFINISHED_ATTEMPT));
    }
    Ok(attempts)
}

/// 時刻の文字列を読む。文字列でなければ `WRONG_TYPE`、形が違えば `BAD_TIME`(U6 の BR2.1)。
fn as_time(value: &toml::Value) -> Result<Timestamp, ParseFailure> {
    let text = value.as_str().ok_or_else(|| corrupt(reason::WRONG_TYPE))?;
    parse_rfc3339(text).ok_or_else(|| corrupt(reason::BAD_TIME))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 引数なしの検査(run ID なしの期待)。単体テストが使う。
    fn parse_state(bytes: &[u8]) -> Result<Option<PipelineState>, ParseFailure> {
        parse_state_raw_for(bytes, None).map(|s| s.filter(|s| !s.completed))
    }

    const VALID: &str = r#"
format_version = 1
definition_key = "conductor.toml"
definition_path = "conductor.toml"
pipeline_name = "p"
job_order = ["a", "b"]
end_reached = false
completed = false
resume_job_id = "b"

[[job]]
id = "a"
status = "success"
exit_code = 0

[[job.attempt]]
started_at = "2026-11-25T09:12:48Z"
ended_at = "2026-11-25T09:13:05Z"

[[job]]
id = "b"
status = "pending"
"#;

    /// `VALID` の `[[job]]` の並び全体(配列を別の値に置き換えるテストが使う)。
    const JOB_TABLES: &str = "\n[[job]]\nid = \"a\"\nstatus = \"success\"\nexit_code = 0\n\n\
        [[job.attempt]]\nstarted_at = \"2026-11-25T09:12:48Z\"\nended_at = \"2026-11-25T09:13:05Z\"\n\n\
        [[job]]\nid = \"b\"\nstatus = \"pending\"\n";

    fn kind_of(text: &str) -> (StateErrorKind, &'static str) {
        match parse_state(text.as_bytes()) {
            Err(e) => (e.kind, e.reason),
            Ok(_) => panic!("拒否されるはず: {text}"),
        }
    }

    #[test]
    fn 正しいステートを読める() {
        let state = parse_state(VALID.as_bytes())
            .ok()
            .flatten()
            .expect("読める");
        assert_eq!(state.pipeline_name, "p");
        let ids: Vec<&str> = state.job_states.iter().map(|j| j.job_id.as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(state.resume_job_id.as_deref(), Some("b"));
        assert_eq!(state.job_states[0].status, JobStatus::Success);
        assert_eq!(state.job_states[0].exit_code, Some(0));
        assert_eq!(state.job_states[1].status, JobStatus::Pending);
    }

    #[test]
    fn job_のテーブルを読み_format_version_は_1() {
        assert!(VALID.contains("format_version = 1"));
        assert!(VALID.contains("[[job]]"));
        let state = parse_state(VALID.as_bytes())
            .ok()
            .flatten()
            .expect("読める");
        assert_eq!(state.job_states.len(), 2);
    }

    #[test]
    fn 旧キー_jobs_のステートは壊れたステートとして拒否される() {
        let old = VALID.replace("[[job]]", "[[jobs]]");
        assert_eq!(
            kind_of(&old),
            (StateErrorKind::Corrupt, reason::UNKNOWN_KEY)
        );
    }

    #[test]
    fn 長さ_0_は空() {
        assert!(matches!(parse_state(b""), Ok(None)));
    }

    #[test]
    fn 版を先に確認する() {
        let future = "format_version = 2\nunknown_key = 1\njob = 5\n";
        assert_eq!(kind_of(future).0, StateErrorKind::VersionMismatch);
        assert_eq!(
            kind_of("format_version = 0\n").0,
            StateErrorKind::VersionMismatch
        );
        assert_eq!(
            kind_of("a = 1\n"),
            (StateErrorKind::Corrupt, reason::NO_VERSION)
        );
        assert_eq!(
            kind_of("format_version = \"1\"\n"),
            (StateErrorKind::Corrupt, reason::BAD_VERSION_TYPE)
        );
    }

    #[test]
    fn 壊れた_toml_と不正な_utf8() {
        assert_eq!(
            kind_of("format_version = = 1"),
            (StateErrorKind::Corrupt, reason::NOT_TOML)
        );
        match parse_state(&[0xff, 0xfe, b'a']) {
            Err(e) => assert_eq!(
                (e.kind, e.reason),
                (StateErrorKind::Corrupt, reason::NOT_UTF8)
            ),
            Ok(_) => panic!("拒否されるはず"),
        }
    }

    #[test]
    fn 未知のキー() {
        let t = VALID.replace("completed = false", "completed = false\nextra = 1");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::UNKNOWN_KEY));
        let t = VALID.replace("status = \"pending\"", "status = \"pending\"\nextra = 1");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::UNKNOWN_KEY));
    }

    #[test]
    fn 型の誤りと必須のキーの欠落() {
        let t = VALID.replace("pipeline_name = \"p\"", "pipeline_name = 5");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        let t = VALID.replace("end_reached = false\n", "");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::MISSING_KEY));
        let t = VALID.replace("job_order = [\"a\", \"b\"]", "job_order = \"a\"");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        let t = VALID.replace("job_order = [\"a\", \"b\"]", "job_order = [1, 2]");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        let t = VALID.replace("exit_code = 0", "exit_code = \"0\"");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        let t = VALID.replace("exit_code = 0", "exit_code = 99999999999");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        let t = VALID.replace("id = \"a\"\n", "");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::MISSING_KEY));
        let t = VALID.replace("resume_job_id = \"b\"", "resume_job_id = 3");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        let t = VALID.replace("[[job]]\nid = \"a\"", "[[job]]\nid = 1");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        assert!(VALID.contains(JOB_TABLES));
        let t = VALID.replace(JOB_TABLES, "job = [1]\n");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
        let t = VALID.replace(JOB_TABLES, "job = \"x\"\n");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::WRONG_TYPE));
    }

    #[test]
    fn status_と_skip_reason_の不正() {
        let t = VALID.replace("status = \"pending\"", "status = \"done\"");
        assert_eq!(kind_of(&t), (StateErrorKind::Corrupt, reason::BAD_STATUS));
        // skipped なのに skip_reason が無い
        let t = VALID.replace("status = \"pending\"", "status = \"skipped\"");
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::SKIP_REASON_MISMATCH)
        );
        // skipped でないのに skip_reason がある
        let t = VALID.replace(
            "status = \"pending\"",
            "status = \"pending\"\nskip_reason = \"byEnd\"",
        );
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::SKIP_REASON_MISMATCH)
        );
        let t = VALID.replace(
            "status = \"pending\"",
            "status = \"skipped\"\nskip_reason = \"other\"",
        );
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::BAD_SKIP_REASON)
        );
    }

    #[test]
    fn exit_code_の矛盾() {
        let t = VALID.replace(
            "status = \"pending\"",
            "status = \"pending\"\nexit_code = 1",
        );
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::EXIT_CODE_MISMATCH)
        );
        let t = VALID.replace(
            "status = \"pending\"",
            "status = \"skipped\"\nskip_reason = \"byEnd\"\nexit_code = 1",
        );
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::EXIT_CODE_MISMATCH)
        );
    }

    #[test]
    fn id_の重複と並びの不一致() {
        let t = VALID.replace("id = \"b\"", "id = \"a\"");
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::DUPLICATE_JOB)
        );
        let t = VALID.replace("job_order = [\"a\", \"b\"]", "job_order = [\"b\", \"a\"]");
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::ORDER_MISMATCH)
        );
        let t = VALID.replace("job_order = [\"a\", \"b\"]", "job_order = [\"a\"]");
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::ORDER_MISMATCH)
        );
    }

    #[test]
    fn resume_job_id_の矛盾() {
        let t = VALID.replace("resume_job_id = \"b\"", "resume_job_id = \"zz\"");
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::RESUME_NOT_IN_ORDER)
        );
        let t = VALID.replace("completed = false", "completed = true");
        assert_eq!(
            kind_of(&t),
            (StateErrorKind::Corrupt, reason::COMPLETED_WITH_RESUME)
        );
    }

    #[test]
    fn completed_のステートは空() {
        let t = VALID
            .replace("completed = false", "completed = true")
            .replace("resume_job_id = \"b\"\n", "");
        assert!(matches!(parse_state(t.as_bytes()), Ok(None)));
    }

    #[test]
    fn resume_job_id_は省略できる() {
        let t = VALID.replace("resume_job_id = \"b\"\n", "");
        let state = parse_state(t.as_bytes()).ok().flatten().expect("読める");
        assert_eq!(state.resume_job_id, None);
    }
}
