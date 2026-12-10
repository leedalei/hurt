use anyhow::{anyhow, Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize)]
pub struct HeaderPair {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AssertResult {
    pub line: usize,
    pub success: bool,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CaptureResult {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntryRunResult {
    pub method: String,
    pub url: String,
    pub http_version: String,
    pub status: Option<u16>,
    pub duration_ms: f64,
    pub request_headers: Vec<HeaderPair>,
    pub query_params: Vec<HeaderPair>,
    pub response_headers: Vec<HeaderPair>,
    pub response_body_pretty: String,
    pub is_json: bool,
    pub response_bytes: usize,
    pub captures: Vec<CaptureResult>,
    pub asserts: Vec<AssertResult>,
    pub curl_cmd: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunResult {
    pub api_path: PathBuf,
    pub executed_at: String,
    pub success: bool,
    pub exit_code: i32,
    pub total_time_ms: u64,
    pub entries: Vec<EntryRunResult>,
    pub raw_stdout: String,
    pub raw_stderr: String,
    pub error_summary: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportFile {
    #[serde(default)]
    success: bool,
    #[serde(default)]
    time: u64,
    #[serde(default)]
    entries: Vec<ReportEntry>,
}

#[derive(Debug, Deserialize)]
struct ReportEntry {
    #[serde(default)]
    time: u64,
    #[serde(default)]
    curl_cmd: String,
    #[serde(default)]
    calls: Vec<ReportCall>,
    #[serde(default)]
    captures: Vec<ReportCapture>,
    #[serde(default)]
    asserts: Vec<ReportAssert>,
}

#[derive(Debug, Deserialize)]
struct ReportCall {
    request: Option<ReportRequest>,
    response: Option<ReportResponse>,
    timings: Option<ReportTimings>,
}

#[derive(Debug, Deserialize)]
struct ReportRequest {
    #[serde(default)]
    method: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    headers: Vec<ReportNameValue>,
    #[serde(default)]
    query_string: Vec<ReportNameValue>,
}

#[derive(Debug, Deserialize)]
struct ReportResponse {
    #[serde(default)]
    http_version: String,
    status: Option<u16>,
    #[serde(default)]
    headers: Vec<ReportNameValue>,
    body: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportTimings {
    total: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ReportNameValue {
    #[serde(default)]
    name: String,
    #[serde(default)]
    value: String,
}

#[derive(Debug, Deserialize)]
struct ReportCapture {
    #[serde(default)]
    name: String,
    #[serde(default)]
    value: Value,
}

#[derive(Debug, Deserialize)]
struct ReportAssert {
    #[serde(default)]
    line: usize,
    #[serde(default)]
    success: bool,
    message: Option<String>,
}

pub fn execute_hurl(hurl_bin: &str, api_path: &Path, env_file: Option<&Path>) -> RunResult {
    execute_hurl_with_options(hurl_bin, api_path, env_file, &[], None)
}

pub fn execute_hurl_with_options(
    hurl_bin: &str,
    api_path: &Path,
    env_file: Option<&Path>,
    variables: &[String],
    html_report_dir: Option<&Path>,
) -> RunResult {
    let executed_at = Local::now().format("%H:%M:%S").to_string();
    let tmp_dir = make_temp_dir("hurt-run");
    let report_dir = tmp_dir.join("report");
    let _ = fs::create_dir_all(&report_dir);

    let mut cmd = Command::new(hurl_bin);
    cmd.arg("--test")
        .arg("--very-verbose")
        .arg("--report-json")
        .arg(&report_dir);
    if let Some(env_path) = env_file {
        cmd.arg("--variables-file").arg(env_path);
    }
    for var in variables {
        cmd.arg("--variable").arg(var);
    }
    if let Some(html_dir) = html_report_dir {
        let _ = fs::create_dir_all(html_dir);
        cmd.arg("--report-html").arg(html_dir);
    }
    if let Some(parent) = api_path.parent() {
        cmd.current_dir(parent);
    }
    cmd.arg(api_path);

    let output = match cmd.output() {
        Ok(output) => output,
        Err(err) => {
            let _ = fs::remove_dir_all(&tmp_dir);
            return RunResult {
                api_path: api_path.to_path_buf(),
                executed_at,
                success: false,
                exit_code: -1,
                total_time_ms: 0,
                entries: Vec::new(),
                raw_stdout: String::new(),
                raw_stderr: format!("启动 `{hurl_bin}` 失败: {err}"),
                error_summary: Some(format!("无法启动 `{hurl_bin}`: {err}")),
            };
        }
    };

    let exit_code = output.status.code().unwrap_or(-1);
    let raw_stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let raw_stderr = String::from_utf8_lossy(&output.stderr).to_string();

    let mut parsed_entries = Vec::new();
    let mut success = output.status.success();
    let mut total_time_ms = 0u64;
    let mut error_summary = None;

    let report_json_path = report_dir.join("report.json");
    if let Ok(json_text) = fs::read_to_string(&report_json_path) {
        if let Ok(reports) = serde_json::from_str::<Vec<ReportFile>>(&json_text) {
            if let Some(report) = reports.into_iter().next() {
                success = report.success && output.status.success();
                total_time_ms = report.time;
                for entry in report.entries {
                    let last_call = entry.calls.last();
                    let (method, url, request_headers, query_params) =
                        if let Some(req) = last_call.and_then(|c| c.request.as_ref()) {
                            (
                                req.method.clone(),
                                req.url.clone(),
                                req.headers
                                    .iter()
                                    .map(|h| HeaderPair {
                                        name: h.name.clone(),
                                        value: h.value.clone(),
                                    })
                                    .collect(),
                                req.query_string
                                    .iter()
                                    .map(|q| HeaderPair {
                                        name: q.name.clone(),
                                        value: q.value.clone(),
                                    })
                                    .collect(),
                            )
                        } else {
                            (String::new(), String::new(), Vec::new(), Vec::new())
                        };

                    let (http_version, status, response_headers, body_raw, response_bytes) =
                        if let Some(resp) = last_call.and_then(|c| c.response.as_ref()) {
                            let (raw, byte_len) = resp
                                .body
                                .as_deref()
                                .map(|rel| load_stored_body(&report_dir, rel))
                                .unwrap_or_else(|| (String::new(), 0));
                            (
                                resp.http_version.clone(),
                                resp.status,
                                resp.headers
                                    .iter()
                                    .map(|h| HeaderPair {
                                        name: h.name.clone(),
                                        value: h.value.clone(),
                                    })
                                    .collect(),
                                raw,
                                byte_len,
                            )
                        } else {
                            (String::new(), None, Vec::new(), String::new(), 0)
                        };

                    let (response_body_pretty, is_json) = pretty_format_body(&body_raw);
                    let duration_ms = last_call
                        .and_then(|c| c.timings.as_ref())
                        .and_then(|t| t.total)
                        .map(|micros| micros as f64 / 1000.0)
                        .unwrap_or(entry.time as f64);

                    let captures = entry
                        .captures
                        .into_iter()
                        .map(|cap| CaptureResult {
                            name: cap.name,
                            value: format_json_value(&cap.value),
                        })
                        .collect();

                    let asserts = entry
                        .asserts
                        .into_iter()
                        .map(|a| AssertResult {
                            line: a.line,
                            success: a.success,
                            message: a.message,
                        })
                        .collect();

                    parsed_entries.push(EntryRunResult {
                        method,
                        url,
                        http_version,
                        status,
                        duration_ms,
                        request_headers,
                        query_params,
                        response_headers,
                        response_body_pretty,
                        is_json,
                        response_bytes,
                        captures,
                        asserts,
                        curl_cmd: entry.curl_cmd,
                    });
                }
            }
        }
    }

    if !success {
        error_summary = extract_error_line(&raw_stderr);
    }

    let _ = fs::remove_dir_all(&tmp_dir);

    RunResult {
        api_path: api_path.to_path_buf(),
        executed_at,
        success,
        exit_code,
        total_time_ms,
        entries: parsed_entries,
        raw_stdout,
        raw_stderr,
        error_summary,
    }
}

pub fn generate_and_open_html_report(
    hurl_bin: &str,
    api_path: &Path,
    env_file: Option<&Path>,
) -> Result<PathBuf> {
    let report_dir = std::env::temp_dir().join("hurt-html-report");
    if report_dir.exists() {
        let _ = fs::remove_dir_all(&report_dir);
    }
    fs::create_dir_all(&report_dir)?;

    let mut cmd = Command::new(hurl_bin);
    cmd.arg("--test").arg("--report-html").arg(&report_dir);
    if let Some(env_path) = env_file {
        cmd.arg("--variables-file").arg(env_path);
    }
    if let Some(parent) = api_path.parent() {
        cmd.current_dir(parent);
    }
    cmd.arg(api_path);

    let _ = cmd
        .output()
        .with_context(|| format!("执行 `{hurl_bin}` 生成 HTML 报告失败"))?;

    let index_path = report_dir.join("index.html");
    if !index_path.exists() {
        return Err(anyhow!("未生成 HTML 报告文件，请检查 .hurl 语法"));
    }

    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "cmd"
    } else {
        "xdg-open"
    };

    if cfg!(target_os = "windows") {
        let _ = Command::new(opener)
            .args(["/C", "start", ""])
            .arg(&index_path)
            .spawn();
    } else {
        let _ = Command::new(opener).arg(&index_path).spawn();
    }

    Ok(index_path)
}

fn load_stored_body(report_dir: &Path, rel: &str) -> (String, usize) {
    let path = report_dir.join(rel);
    match fs::read(&path) {
        Ok(bytes) => {
            let len = bytes.len();
            match String::from_utf8(bytes) {
                Ok(text) => (text, len),
                Err(err) => {
                    let raw_bytes = err.into_bytes();
                    (
                        format!("<二进制响应体，大小 {} 字节>", raw_bytes.len()),
                        raw_bytes.len(),
                    )
                }
            }
        }
        Err(_) => (String::new(), 0),
    }
}

fn pretty_format_body(raw: &str) -> (String, bool) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), false);
    }
    if (trimmed.starts_with('{') || trimmed.starts_with('['))
        && serde_json::from_str::<Value>(trimmed).is_ok()
    {
        if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
            if let Ok(pretty) = serde_json::to_string_pretty(&val) {
                return (pretty, true);
            }
        }
    }
    (raw.to_string(), false)
}

fn format_json_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn extract_error_line(stderr: &str) -> Option<String> {
    for line in stderr.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("error:") {
            return Some(trimmed.to_string());
        }
    }
    stderr
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('*'))
        .map(ToString::to_string)
}

fn make_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("{prefix}-{pid}-{nanos}"))
}
