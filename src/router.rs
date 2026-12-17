//! Command allowlist and content-based pipeline routing for `tkr`.
//!
//! `tkr` uses an allowlist rather than a denylist: only known-noisy `gh` subcommands
//! and `curl`/`wget` HTML or JSON outputs enter a compaction pipeline. All other
//! commands pass straight through to the upstream binary.

use std::path::Path;

/// Upstream CLI tool recognized by `tkr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetTool {
    Gh,
    Glab,
    Kubectl,
    Curl,
    Wget,
    Unknown,
}

impl TargetTool {
    /// Returns the canonical lowercase binary name for this tool.
    pub fn as_str(&self) -> &'static str {
        match self {
            TargetTool::Gh => "gh",
            TargetTool::Glab => "glab",
            TargetTool::Kubectl => "kubectl",
            TargetTool::Curl => "curl",
            TargetTool::Wget => "wget",
            TargetTool::Unknown => "unknown",
        }
    }

    fn from_name(name: &str) -> Self {
        match name {
            "gh" => TargetTool::Gh,
            "glab" => TargetTool::Glab,
            "kubectl" => TargetTool::Kubectl,
            "curl" => TargetTool::Curl,
            "wget" => TargetTool::Wget,
            _ => TargetTool::Unknown,
        }
    }
}

/// Selects JSON cleanup rules based on the upstream source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonProfile {
    /// Strips GitHub REST/GraphQL boilerplate (`*_url`, `node_id`, etc.) and cleans `"body"` Markdown.
    GitHub,
    /// Strips GitLab REST/GraphQL boilerplate (`avatar_url`, `gravatar_id`, `_links`, empty `time_stats`)
    /// and cleans `"description"` and `"body"` Markdown.
    GitLab,
    /// Strips Kubernetes `managedFields`, `last-applied-configuration` annotation, and empty fields.
    Kubernetes,
    /// Prunes empty values and collapses repeated spaces in strings.
    Generic,
}

/// Compaction pipeline chosen for a command or `tkr pipe` input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pipeline {
    Markdown,
    Logs,
    Describe,
    Diff,
    List,
    Json(JsonProfile),
    Html,
    Passthrough,
}

/// Parses either shim invocation (`gh pr view 1`) or explicit invocation (`tkr gh pr view 1`).
pub fn parse_invocation(argv: &[String]) -> Option<(TargetTool, Vec<String>)> {
    let first = argv.first()?;
    let raw_name = Path::new(first)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(first.as_str());
    let bin_name = raw_name.strip_suffix(".exe").unwrap_or(raw_name);

    match TargetTool::from_name(bin_name) {
        TargetTool::Gh
        | TargetTool::Glab
        | TargetTool::Kubectl
        | TargetTool::Curl
        | TargetTool::Wget => Some((TargetTool::from_name(bin_name), argv[1..].to_vec())),
        TargetTool::Unknown => {
            let second = argv.get(1)?;
            let tool = TargetTool::from_name(second.as_str());
            if tool == TargetTool::Unknown {
                None
            } else {
                Some((tool, argv[2..].to_vec()))
            }
        }
    }
}

/// Returns true when `tkr` should bypass compaction and pass through directly.
/// Uses an allowlist for `gh` subcommands so auth/git/interactive commands are never touched.
pub fn should_bypass(tool: TargetTool, args: &[String]) -> bool {
    if std::env::var_os("TOKRIM_BYPASS").is_some_and(|v| v == "1") {
        return true;
    }

    match tool {
        TargetTool::Gh => {
            for arg in args {
                if matches!(
                    arg.as_str(),
                    "--jq"
                        | "-q"
                        | "--template"
                        | "-t"
                        | "--web"
                        | "-w"
                        | "--help"
                        | "-h"
                        | "--version"
                ) || arg.starts_with("--jq=")
                    || arg.starts_with("--template=")
                {
                    return true;
                }
            }
            !is_gh_allowlisted(args)
        }
        TargetTool::Glab => {
            for arg in args {
                if matches!(
                    arg.as_str(),
                    "--web" | "-w" | "--help" | "-h" | "--version" | "-v"
                ) {
                    return true;
                }
            }
            !is_glab_allowlisted(args)
        }
        TargetTool::Kubectl => {
            for (idx, arg) in args.iter().enumerate() {
                if matches!(
                    arg.as_str(),
                    "-f" | "--follow"
                        | "-w"
                        | "--watch"
                        | "--watch-only"
                        | "-i"
                        | "--stdin"
                        | "-t"
                        | "--tty"
                        | "--help"
                        | "-h"
                        | "--version"
                ) || arg.starts_with("--template=")
                    || arg == "--template"
                    || arg.starts_with("--raw=")
                    || arg == "--raw"
                {
                    return true;
                }
                if let Some(fmt) = kubectl_output_format(args, idx, arg)
                    && (fmt == "yaml"
                        || fmt.starts_with("jsonpath")
                        || fmt.starts_with("go-template")
                        || fmt.starts_with("custom-columns"))
                {
                    return true;
                }
            }
            !is_kubectl_allowlisted(args)
        }
        TargetTool::Curl => args.iter().any(|arg| {
            if matches!(
                arg.as_str(),
                "-o" | "--output"
                    | "-O"
                    | "--remote-name"
                    | "-I"
                    | "--head"
                    | "-T"
                    | "--upload-file"
                    | "-w"
                    | "--write-out"
                    | "-h"
                    | "--help"
                    | "-V"
                    | "--version"
            ) || arg.starts_with("--output=")
            {
                return true;
            }
            // Handle bundled short flags like `-sI`, `-sLo`, or `-ofile.html`.
            if arg.starts_with('-') && !arg.starts_with("--") {
                return arg[1..]
                    .chars()
                    .any(|c| matches!(c, 'o' | 'O' | 'I' | 'T' | 'w'));
            }
            false
        }),
        TargetTool::Wget => {
            // Only compact when writing to stdout (`-O-` or `-O -` or `-qO-`);
            // otherwise `wget` writes to a file and stdout is empty/progress.
            let writes_stdout = args.iter().enumerate().any(|(idx, arg)| {
                arg == "-O-"
                    || (arg.starts_with('-') && arg.ends_with("O-"))
                    || ((arg == "-O" || arg == "--output-document")
                        && args.get(idx + 1).is_some_and(|next| next == "-"))
                    || arg == "--output-document=-"
            });
            let has_bypass_flag = args.iter().any(|arg| {
                matches!(
                    arg.as_str(),
                    "--spider" | "-h" | "--help" | "-V" | "--version"
                )
            });
            !writes_stdout || has_bypass_flag
        }
        TargetTool::Unknown => true,
    }
}

/// Extracts the first two positional subcommands from `gh` arguments (e.g. `("pr", "view")`),
/// skipping flags and known flag-value pairs like `-R owner/repo`.
pub(crate) fn gh_positional_subcommands(args: &[String]) -> (&str, &str) {
    let mut first = "";
    let mut second = "";
    let mut skip_next = false;
    for arg in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg.starts_with('-') {
            if matches!(
                arg.as_str(),
                "-R" | "--repo" | "-C" | "--hostname" | "-X" | "--method" | "-F" | "-f" | "-H"
            ) {
                skip_next = true;
            }
            continue;
        }
        if first.is_empty() {
            first = arg.as_str();
        } else {
            second = arg.as_str();
            break;
        }
    }
    (first, second)
}

/// Extracts the `-o <fmt>` / `--output=<fmt>` value when `arg` is an output flag.
fn kubectl_output_format<'a>(args: &'a [String], idx: usize, arg: &'a str) -> Option<&'a str> {
    if arg == "-o" || arg == "--output" {
        return args.get(idx + 1).map(String::as_str);
    }
    if let Some(rest) = arg.strip_prefix("--output=") {
        return Some(rest);
    }
    if let Some(rest) = arg.strip_prefix("-o")
        && !rest.is_empty()
    {
        return Some(rest);
    }
    None
}

/// Extracts the first positional subcommand from `kubectl` arguments (e.g. `"get"`, `"logs"`).
fn kubectl_positional_subcommand(args: &[String]) -> &str {
    let mut skip_next = false;
    for arg in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg.starts_with('-') {
            if matches!(
                arg.as_str(),
                "-n" | "--namespace"
                    | "-c"
                    | "--container"
                    | "--context"
                    | "--cluster"
                    | "--user"
                    | "--kubeconfig"
                    | "-s"
                    | "--server"
                    | "-o"
                    | "--output"
                    | "-l"
                    | "--selector"
                    | "--field-selector"
                    | "--tail"
                    | "--since"
                    | "--since-time"
                    | "--sort-by"
                    | "--chunk-size"
                    | "--request-timeout"
                    | "-v"
                    | "--v"
            ) {
                skip_next = true;
            }
            continue;
        }
        return arg.as_str();
    }
    ""
}

/// Returns true when the `kubectl` subcommand is a read-only command on `tkr`'s allowlist.
fn is_kubectl_allowlisted(args: &[String]) -> bool {
    matches!(
        kubectl_positional_subcommand(args),
        "get" | "describe" | "logs" | "events" | "top" | "api-resources" | "cluster-info"
    )
}

/// Returns true when the `glab` subcommand is on `tkr`'s compaction allowlist.
fn is_glab_allowlisted(args: &[String]) -> bool {
    let (cmd, sub) = glab_positional_subcommands(args);
    matches!(
        (cmd, sub),
        ("api", _)
            | ("mr", "view" | "diff" | "list" | "note")
            | ("issue", "view" | "list" | "note")
            | ("ci", "trace" | "list" | "status")
            | ("release", "view" | "list")
            | ("repo", "view")
    )
}

/// Extracts the first two positional subcommands from `glab` arguments,
/// skipping flags and known flag-value pairs like `-R owner/repo` or `-F json`.
fn glab_positional_subcommands(args: &[String]) -> (&str, &str) {
    let mut first = "";
    let mut second = "";
    let mut skip_next = false;
    for arg in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg.starts_with('-') {
            if matches!(
                arg.as_str(),
                "-R" | "--repo"
                    | "-g"
                    | "--group"
                    | "-X"
                    | "--method"
                    | "-F"
                    | "--field"
                    | "--output"
                    | "--output-format"
                    | "-H"
                    | "--header"
                    | "-b"
                    | "--branch"
                    | "-p"
                    | "--pipeline-id"
                    | "-P"
                    | "--per-page"
            ) {
                skip_next = true;
            }
            continue;
        }
        if first.is_empty() {
            first = arg.as_str();
        } else {
            second = arg.as_str();
            break;
        }
    }
    (first, second)
}

/// Returns true when the `gh` subcommand is on `tkr`'s compaction allowlist.
fn is_gh_allowlisted(args: &[String]) -> bool {
    let (cmd, sub) = gh_positional_subcommands(args);
    matches!(
        (cmd, sub),
        ("api", _)
            | ("pr", "view" | "comment" | "diff" | "list" | "checks")
            | ("issue", "view" | "comment" | "list")
            | ("run", "view" | "list")
            | ("search", "issues" | "prs" | "code" | "repos")
            | ("release", "view" | "list")
            | ("repo", "view")
    )
}

/// Picks the transformer pipeline for `(tool, args, payload)`.
pub fn select_pipeline(tool: TargetTool, args: &[String], payload: &[u8]) -> Pipeline {
    if std::str::from_utf8(payload).is_err() {
        return Pipeline::Passthrough;
    }

    match tool {
        TargetTool::Gh => {
            let (cmd, sub) = gh_positional_subcommands(args);
            let has_json_flag = args
                .iter()
                .any(|a| a == "--json" || a.starts_with("--json="));
            if cmd == "api" || has_json_flag {
                return Pipeline::Json(JsonProfile::GitHub);
            }
            if cmd == "pr" && sub == "diff" {
                return Pipeline::Diff;
            }
            if matches!(
                (cmd, sub),
                ("pr" | "issue" | "run" | "release", "list")
                    | ("pr", "checks")
                    | ("search", "issues" | "prs" | "code" | "repos")
            ) {
                return Pipeline::List;
            }
            if cmd == "run" && sub == "view" {
                let has_log = args.iter().any(|a| a == "--log" || a == "--log-failed");
                return if has_log {
                    Pipeline::Logs
                } else {
                    Pipeline::Passthrough
                };
            }
            if matches!(
                (cmd, sub),
                ("pr", "view" | "comment")
                    | ("issue", "view" | "comment")
                    | ("release" | "repo", "view")
            ) {
                return Pipeline::Markdown;
            }
            Pipeline::Passthrough
        }
        TargetTool::Glab => {
            let (cmd, sub) = glab_positional_subcommands(args);
            let has_json_flag = args.windows(2).any(|w| {
                matches!(
                    (w[0].as_str(), w[1].as_str()),
                    ("-F" | "--output" | "--output-format", "json")
                )
            }) || args.iter().any(|a| {
                matches!(
                    a.as_str(),
                    "--output=json" | "--output-format=json" | "-Fjson"
                )
            });
            if cmd == "api" || has_json_flag {
                return Pipeline::Json(JsonProfile::GitLab);
            }
            if cmd == "mr" && sub == "diff" {
                return Pipeline::Diff;
            }
            if matches!((cmd, sub), ("mr" | "issue" | "ci" | "release", "list")) {
                return Pipeline::List;
            }
            if cmd == "ci" && sub == "trace" {
                return Pipeline::Logs;
            }
            if matches!((cmd, sub), ("mr" | "issue" | "release" | "repo", "view")) {
                return Pipeline::Markdown;
            }
            Pipeline::Passthrough
        }
        TargetTool::Kubectl => {
            let cmd = kubectl_positional_subcommand(args);
            let output_fmt = args
                .iter()
                .enumerate()
                .find_map(|(idx, arg)| kubectl_output_format(args, idx, arg));
            if output_fmt == Some("json") {
                return Pipeline::Json(JsonProfile::Kubernetes);
            }
            if output_fmt.is_some_and(|fmt| fmt == "yaml") {
                return Pipeline::Passthrough;
            }
            match cmd {
                "logs" => Pipeline::Logs,
                "describe" => Pipeline::Describe,
                "get" | "events" | "top" | "api-resources" => Pipeline::List,
                _ => Pipeline::Passthrough,
            }
        }
        TargetTool::Curl | TargetTool::Wget => {
            let body = strip_http_headers_if_present(payload);
            let trimmed = trim_ascii_start(body);
            if trimmed.starts_with(b"{") || trimmed.starts_with(b"[") {
                return Pipeline::Json(JsonProfile::Generic);
            }
            if looks_like_html(trimmed) {
                return Pipeline::Html;
            }
            Pipeline::Passthrough
        }
        TargetTool::Unknown => Pipeline::Passthrough,
    }
}

/// Selects a pipeline for `tkr pipe` from explicit flags (`--json`, `--html`, `--md`,
/// `--log`, `--diff`, `--list`) or by auto-sniffing `payload`.
pub fn sniff_pipe_pipeline(args: &[String], payload: &[u8]) -> Pipeline {
    for arg in args {
        match arg.as_str() {
            "--json" => return Pipeline::Json(JsonProfile::Generic),
            "--html" => return Pipeline::Html,
            "--md" | "--markdown" => return Pipeline::Markdown,
            "--log" | "--logs" => return Pipeline::Logs,
            "--diff" => return Pipeline::Diff,
            "--list" => return Pipeline::List,
            _ => {}
        }
    }

    if std::str::from_utf8(payload).is_err() {
        return Pipeline::Passthrough;
    }

    let body = strip_http_headers_if_present(payload);
    let trimmed = trim_ascii_start(body);
    if trimmed.is_empty() {
        return Pipeline::Passthrough;
    }

    if trimmed.starts_with(b"{") || trimmed.starts_with(b"[") {
        return Pipeline::Json(JsonProfile::Generic);
    }

    let sample_len = trimmed.len().min(4096);
    let sample = String::from_utf8_lossy(&trimmed[..sample_len]);

    if sample.starts_with("diff --git ") || sample.contains("\ndiff --git ") {
        return Pipeline::Diff;
    }
    if looks_like_html(trimmed) {
        return Pipeline::Html;
    }
    if sample.contains("\x1b[")
        || sample.contains("\x1b]")
        || sample.contains("##[group]")
        || sample.contains("##[error]")
        || has_rfc3339_timestamp(&sample)
    {
        return Pipeline::Logs;
    }
    if sample.contains("<!--")
        || sample.contains("<details")
        || sample.contains("<svg")
        || sample.contains("data:image/")
        || sample.contains("img.shields.io")
    {
        return Pipeline::Markdown;
    }

    Pipeline::Passthrough
}

/// Checks the first five lines for an RFC3339 timestamp prefix (`YYYY-MM-DDTHH:MM:SS...`).
fn has_rfc3339_timestamp(sample: &str) -> bool {
    sample
        .lines()
        .take(5)
        .any(crate::transformer::logs::starts_with_rfc3339_timestamp)
}

/// Strips leading `HTTP/...` response headers (`curl -i`) so content sniffing inspects the body.
fn strip_http_headers_if_present(payload: &[u8]) -> &[u8] {
    if payload.starts_with(b"HTTP/")
        && let Some(pos) = payload.windows(4).position(|w| w == b"\r\n\r\n")
    {
        return &payload[pos + 4..];
    }
    payload
}

/// Returns a slice with leading ASCII whitespace skipped.
fn trim_ascii_start(bytes: &[u8]) -> &[u8] {
    let idx = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    &bytes[idx..]
}

/// Checks the first 1 KB (case-insensitively) for common root or block HTML tags.
fn looks_like_html(bytes: &[u8]) -> bool {
    let sample_len = bytes.len().min(1024);
    let sample = String::from_utf8_lossy(&bytes[..sample_len]).to_ascii_lowercase();
    sample.contains("<!doctype")
        || sample.contains("<html")
        || sample.contains("<head")
        || sample.contains("<body")
        || sample.contains("<main")
        || sample.contains("<article")
        || sample.contains("<div")
}
