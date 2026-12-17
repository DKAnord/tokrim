use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use tokrim::router::{
    JsonProfile, Pipeline, TargetTool, parse_invocation, select_pipeline, should_bypass,
};
use tokrim::spill::{SpillConfig, maybe_spill, prune_expired};
use tokrim::transformer::html::HtmlTransformer;
use tokrim::transformer::json::JsonTransformer;
use tokrim::transformer::logs::LogsTransformer;
use tokrim::transformer::markdown::MarkdownTransformer;
use tokrim::transformer::{TransformContext, Transformer};

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("failed to read fixture {}: {}", path.display(), e))
}

fn s(slice: &[&str]) -> Vec<String> {
    slice.iter().map(|x| (*x).to_string()).collect()
}

// ============================================================================
// 1. Router & Bypass Tests
// ============================================================================

#[test]
fn router_parses_explicit_and_shim_invocations() {
    let explicit_gh = s(&["tkr", "gh", "pr", "view", "42"]);
    assert_eq!(
        parse_invocation(&explicit_gh),
        Some((TargetTool::Gh, s(&["pr", "view", "42"])))
    );

    let explicit_curl = s(&["/usr/local/bin/tkr", "curl", "-s", "https://example.com"]);
    assert_eq!(
        parse_invocation(&explicit_curl),
        Some((TargetTool::Curl, s(&["-s", "https://example.com"])))
    );

    let shim_gh = s(&["/home/dev/.local/bin/gh", "issue", "view", "7"]);
    assert_eq!(
        parse_invocation(&shim_gh),
        Some((TargetTool::Gh, s(&["issue", "view", "7"])))
    );

    let shim_curl = s(&["curl", "https://docs.rs"]);
    assert_eq!(
        parse_invocation(&shim_curl),
        Some((TargetTool::Curl, s(&["https://docs.rs"])))
    );
}

#[test]
fn router_bypasses_machine_and_file_flags() {
    assert!(should_bypass(
        TargetTool::Gh,
        &s(&["api", "repos/a/b", "--jq", ".name"])
    ));
    assert!(should_bypass(
        TargetTool::Gh,
        &s(&["pr", "view", "1", "-q", ".title"])
    ));
    assert!(should_bypass(TargetTool::Gh, &s(&["auth", "status"])));
    assert!(should_bypass(TargetTool::Gh, &s(&["pr", "checkout", "42"])));
    assert!(!should_bypass(TargetTool::Gh, &s(&["pr", "view", "42"])));
    assert!(!should_bypass(TargetTool::Gh, &s(&["api", "repos/a/b"])));

    assert!(should_bypass(
        TargetTool::Curl,
        &s(&["-o", "page.html", "https://example.com"])
    ));
    assert!(should_bypass(
        TargetTool::Curl,
        &s(&["-I", "https://example.com"])
    ));
    assert!(!should_bypass(
        TargetTool::Curl,
        &s(&["-s", "https://example.com"])
    ));
}

#[test]
fn router_selects_expected_pipelines() {
    assert_eq!(
        select_pipeline(TargetTool::Gh, &s(&["pr", "view", "42"]), b"# PR"),
        Pipeline::Markdown
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Gh,
            &s(&["run", "view", "1", "--log-failed"]),
            b"2026-12-10T00:00:00Z err"
        ),
        Pipeline::Logs
    );
    assert_eq!(
        select_pipeline(TargetTool::Gh, &s(&["api", "repos/a/b"]), b"{\"id\":1}"),
        Pipeline::Json(JsonProfile::GitHub)
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Gh,
            &s(&["pr", "view", "--json", "title"]),
            b"{\"title\":\"x\"}"
        ),
        Pipeline::Json(JsonProfile::GitHub)
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Curl,
            &s(&["-s", "https://example.com"]),
            b"<!DOCTYPE html><html></html>"
        ),
        Pipeline::Html
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Curl,
            &s(&["-s", "https://api.search.com"]),
            b"{\"results\":[]}"
        ),
        Pipeline::Json(JsonProfile::Generic)
    );
    // Non-UTF8 binary payload must always pass through untouched
    assert_eq!(
        select_pipeline(
            TargetTool::Curl,
            &s(&["-s", "https://example.com/bin"]),
            &[0xff, 0xfe, 0x00, 0x80]
        ),
        Pipeline::Passthrough
    );
}

// ============================================================================
// 2. Transformer Fixture Tests (Realistic Benchmarks)
// ============================================================================

#[test]
fn markdown_compacts_gh_pr_view_and_preserves_code_and_details() {
    let raw = fixture("gh_pr_view.md");
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["pr", "view", "42"]),
    };
    let res = MarkdownTransformer.transform(&raw, &ctx);
    let out = String::from_utf8(res.output).expect("valid utf8");

    assert!(res.compacted);
    // Bloat removed
    assert!(!out.contains("bot-telemetry"));
    assert!(!out.contains("img.shields.io"));
    assert!(!out.contains("PHN2Zy"));
    assert!(!out.contains("<svg width=\"24\""));
    // <details> unfolded so review findings are visible
    assert!(out.contains("Review findings (1 critical)"));
    assert!(out.contains("stderr` should be inherited"));
    assert!(!out.contains("<details>"));
    // Code block 100% preserved
    assert!(out.contains("const SVG: &str = \"<svg><path d=\\\"M0 0\\\"/></svg>\";"));
    assert!(out.contains("<!-- keep this inside code block -->"));
    assert!(out.contains("data:image/png;base64,iVBORw0KGgoAAAANSUhEUg=="));
    // Meaningful size reduction
    assert!(
        out.len() * 100 <= raw.len() * 60,
        "expected >=40% reduction, got {} -> {}",
        raw.len(),
        out.len()
    );
}

#[test]
fn logs_compacts_ci_failure_and_keeps_compiler_error() {
    let raw = fixture("gh_run_failed.log");
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["run", "view", "100", "--log-failed"]),
    };
    let res = LogsTransformer.transform(&raw, &ctx);
    let out = String::from_utf8(res.output).expect("valid utf8");

    assert!(res.compacted);
    // Timestamps and ANSI escapes stripped
    assert!(!out.contains("2026-12-10T12:00:01"));
    assert!(!out.contains("\x1b["));
    // Repeated "Downloading crates..." deduplicated
    assert_eq!(out.matches("Downloading crates...").count(), 1);
    // Compiler error preserved verbatim
    assert!(out.contains("error[E0308]: mismatched types"));
    assert!(out.contains("expected `Pipeline`, found integer"));
    assert!(
        out.len() * 100 <= raw.len() * 65,
        "expected >=35% reduction, got {} -> {}",
        raw.len(),
        out.len()
    );
}

#[test]
fn json_compacts_github_api_and_embedded_markdown_body() {
    let raw = fixture("gh_api_pr.json");
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["api", "repos/org/dens/pulls/42"]),
    };
    let res = JsonTransformer {
        profile: JsonProfile::GitHub,
    }
    .transform(&raw, &ctx);
    let out = String::from_utf8(res.output).expect("valid utf8");

    assert!(res.compacted);
    let parsed: serde_json::Value = serde_json::from_str(&out).expect("must emit valid JSON");
    // Semantic fields preserved
    assert_eq!(parsed["number"], 42);
    assert_eq!(parsed["title"], "feat: add html compactor");
    assert_eq!(parsed["user"]["login"], "octocat");
    assert_eq!(parsed["html_url"], "https://github.com/org/dens/pull/42");
    // Nulls, empties, and GitHub hypermedia bloat stripped
    assert!(parsed.get("milestone").is_none());
    assert!(parsed.get("assignees").is_none());
    assert!(parsed.get("node_id").is_none());
    assert!(parsed["user"].get("followers_url").is_none());
    assert!(parsed.get("statuses_url").is_none());
    // Embedded markdown body also compacted
    let body = parsed["body"].as_str().expect("body string");
    assert!(body.contains("Adds fast HTML compaction."));
    assert!(!body.contains("bot: telemetry"));
    assert!(!body.contains("PHN2Zz4"));
    assert!(
        out.len() * 100 <= raw.len() * 50,
        "expected >=50% reduction, got {} -> {}",
        raw.len(),
        out.len()
    );
}

#[test]
fn json_compacts_http_search_api_cleanly() {
    let raw = fixture("curl_search_api.json");
    let ctx = TransformContext {
        tool: "curl",
        args: &s(&["-s", "https://api.search.example/v1"]),
    };
    let res = JsonTransformer {
        profile: JsonProfile::Generic,
    }
    .transform(&raw, &ctx);
    let out = String::from_utf8(res.output).expect("valid utf8");

    assert!(res.compacted);
    let parsed: serde_json::Value = serde_json::from_str(&out).expect("valid JSON");
    assert_eq!(parsed["results"].as_array().unwrap().len(), 2);
    assert!(parsed.get("next_page_token").is_none());
    assert!(parsed.get("warnings").is_none());
    assert!(parsed.get("meta").is_none());
    assert_eq!(parsed["results"][0]["title"], "memchr - Rust");
}

#[test]
fn html_extracts_main_content_and_preserves_code_blocks() {
    let raw = fixture("curl_search.html");
    let ctx = TransformContext {
        tool: "curl",
        args: &s(&["-s", "https://docs.rs/memchr"]),
    };
    let res = HtmlTransformer.transform(&raw, &ctx);
    let out = String::from_utf8(res.output).expect("valid utf8");

    assert!(res.compacted);
    // Chrome, scripts, styles, footer stripped
    assert!(!out.contains("__NEXT_DATA__"));
    assert!(!out.contains(".nav { display: flex"));
    assert!(!out.contains("Pricing"));
    assert!(!out.contains("Copyright 2026 Example Corp"));
    // Main content converted to clean markdown
    assert!(out.contains("# memchr — Fast Byte Search"));
    assert!(out.contains("searching bytes & substrings."));
    assert!(out.contains("- Zero-allocation slice scanning"));
    assert!(out.contains("[official documentation](https://docs.rs/memchr)"));
    // Code block preserved and entities decoded
    assert!(out.contains("let pos = memchr::memchr(b'x', haystack); // Option<usize>"));
    assert!(
        out.len() * 100 <= raw.len() * 55,
        "expected >=45% reduction, got {} -> {}",
        raw.len(),
        out.len()
    );
}

#[test]
fn html_handles_multibyte_utf8_inside_skipped_subtrees_without_panicking() {
    // Regression test for panic on `\u{a0}` inside `<nav>`/`<svg>`/`<script>` when skipping.
    let html = "<!DOCTYPE html><html><body><nav>Menu\u{a0}Item</nav><main><p>Real content here for testing.</p></main></body></html>";
    let ctx = TransformContext {
        tool: "curl",
        args: &s(&["-s", "https://github.com/asyncapi/generator"]),
    };
    let res = HtmlTransformer.transform(html.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(out.contains("Real content here for testing."));
    assert!(!out.contains("Menu"));
}

#[test]
fn logs_strips_gh_tab_delimited_job_step_and_bom() {
    let raw = "Build\tRun tests\t\u{feff}2026-12-10T12:10:40.1521623Z ##[group]Setup\nBuild\tRun tests\t2026-12-10T12:10:40.1550000Z Compiling dens\nBuild\tRun tests\t2026-12-10T12:10:40.1560000Z error[E0308]: mismatched types\n";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["run", "view", "1", "--log"]),
    };
    let res = LogsTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(out.contains("=== Build / Run tests ==="));
    assert!(!out.contains("2026-12-10T12:10:40"));
    assert!(!out.contains("##[group]"));
    assert!(out.contains("error[E0308]: mismatched types"));
}

#[test]
fn markdown_unfolds_quoted_details_with_picture_and_strips_empty_alt_icons() {
    let raw = "![](https://sonarsource.github.io/passed-16px.png '') [0 New issues](https://sonarcloud.io)\n> <details>\n> <summary><strong><picture><img src=\"x\"></picture> Run configuration</strong></summary>\n> <dl><dd>\n> - Mode: Auto\n> </dd></dl>\n> </details>\n";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["pr", "view", "2356", "-c"]),
    };
    let res = MarkdownTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(!out.contains("passed-16px.png"));
    assert!(!out.contains("<picture>"));
    assert!(!out.contains("<dl>"));
    assert!(out.contains("### Run configuration"));
    assert!(out.contains("Mode: Auto"));
}

// ============================================================================
// 3. Spill-to-File Tests
// ============================================================================

#[test]
fn spill_persists_raw_when_threshold_met_and_sets_0600_perms() {
    let tmp = std::env::temp_dir().join(format!("tokrim-test-spill-{}", fastrand::u64(..)));
    let cfg = SpillConfig {
        dir: tmp.clone(),
        min_raw_bytes: 4096,
        min_saved_bytes: 1024,
        max_output_bytes: 32_768,
        ttl_secs: 3600,
        ..Default::default()
    };

    let raw = vec![b'a'; 6000];
    let compacted = b"short summary\n";

    let outcome = maybe_spill(&raw, compacted, "gh", &cfg).expect("spill ok");
    let path = outcome.spill_path.expect("should spill");
    assert!(path.exists());
    assert_eq!(fs::read(&path).unwrap(), raw);

    #[cfg(unix)]
    {
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    let out_str = String::from_utf8(outcome.output).unwrap();
    assert!(out_str.contains("short summary"));
    assert!(out_str.contains("[tkr: compacted"));
    assert!(out_str.contains(&path.display().to_string()));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn spill_skips_small_payloads_and_caps_huge_compacted_outputs() {
    let tmp = std::env::temp_dir().join(format!("tokrim-test-cap-{}", fastrand::u64(..)));
    let cfg = SpillConfig {
        dir: tmp.clone(),
        min_raw_bytes: 4096,
        min_saved_bytes: 1024,
        max_output_bytes: 512,
        ttl_secs: 3600,
        ..Default::default()
    };

    // Small payload: no spill
    let small = maybe_spill(b"hello world", b"hello world", "gh", &cfg).unwrap();
    assert!(small.spill_path.is_none());

    // Huge compacted output (> max_output_bytes): Tier-2 soft cap + spill
    let huge_compacted = vec![b'x'; 2048];
    let capped = maybe_spill(&huge_compacted, &huge_compacted, "curl", &cfg).unwrap();
    assert!(capped.spill_path.is_some());
    assert!(
        capped.output.len() < 1024,
        "soft cap should bound output size"
    );

    // TTL cleanup (0 secs expires everything)
    let removed = prune_expired(&tmp, 0).unwrap();
    assert!(removed >= 1);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn spill_tier2_prioritizes_middle_error_context_over_naive_head_tail() {
    let tmp = std::env::temp_dir().join(format!("tokrim-test-errcap-{}", fastrand::u64(..)));
    let cfg = SpillConfig {
        dir: tmp.clone(),
        min_raw_bytes: 4096,
        min_saved_bytes: 1024,
        max_output_bytes: 600,
        ttl_secs: 3600,
        ..Default::default()
    };

    // Build a log where the failure is in the exact middle (surrounded by 100+ normal lines).
    let mut log = String::new();
    for i in 0..80 {
        log.push_str(&format!("Compiling crate_{} v0.1.0\n", i));
    }
    log.push_str("error[E0308]: middle failure\n  --> src/lib.rs:42:5\n");
    for i in 80..160 {
        log.push_str(&format!("Running cleanup step {}\n", i));
    }

    let outcome = maybe_spill(log.as_bytes(), log.as_bytes(), "gh", &cfg).unwrap();
    let out_str = String::from_utf8(outcome.output).unwrap();
    assert!(outcome.spill_path.is_some());
    assert!(
        out_str.contains("error[E0308]: middle failure"),
        "Tier-2 cap must preserve middle error lines, got:\n{}",
        out_str
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn json_preserves_ssh_url_and_git_url_for_github_repos() {
    let raw = br#"{
        "name": "dens",
        "html_url": "https://github.com/org/dens",
        "ssh_url": "git@github.com:org/dens.git",
        "git_url": "git://github.com/org/dens.git",
        "followers_url": "https://api.github.com/users/org/followers"
    }"#;
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["api", "repos/org/dens"]),
    };
    let res = JsonTransformer {
        profile: JsonProfile::GitHub,
    }
    .transform(raw, &ctx);
    let parsed: serde_json::Value = serde_json::from_slice(&res.output).unwrap();
    assert_eq!(parsed["ssh_url"], "git@github.com:org/dens.git");
    assert_eq!(parsed["git_url"], "git://github.com/org/dens.git");
    assert!(parsed.get("followers_url").is_none());
}

#[test]
fn markdown_strips_bot_promo_footers_when_enabled() {
    let raw = "Real review comment.\n\nThanks for using [CodeRabbit](https://coderabbit.ai)! It's free for OSS.\n[![Add Dosu to your team](https://img.shields.io/badge/Add%20Dosu-1f6feb)](https://app.dosu.dev)\n";
    let out = tokrim::transformer::markdown::compact_with_options(raw, true);
    assert!(out.contains("Real review comment."));
    assert!(!out.contains("Thanks for using [CodeRabbit]"));
    assert!(!out.contains("Add Dosu to your team"));
}

#[test]
fn init_configures_all_agents_idempotently_and_supports_dry_run() {
    use tokrim::init::{AgentTarget, InitOutcome, apply_to_target};

    let tmp = std::env::temp_dir().join(format!("tokrim-test-init-{}", fastrand::u64(..)));
    fs::create_dir_all(&tmp).unwrap();

    // Pre-populate an existing GEMINI.md (simulating existing RTK rules)
    let gemini_dir = tmp.join(".gemini");
    fs::create_dir_all(&gemini_dir).unwrap();
    let gemini_md = gemini_dir.join("GEMINI.md");
    fs::write(&gemini_md, "## Existing Rules\n- Use rtk git\n").unwrap();

    // Dry-run does not modify anything
    let dry = apply_to_target(&tmp, AgentTarget::Agy, true).unwrap();
    assert_eq!(dry, InitOutcome::WouldModify(gemini_md.clone()));
    assert!(!fs::read_to_string(&gemini_md).unwrap().contains("tkr gh"));

    // First apply appends to existing GEMINI.md; second apply is a no-op
    let first = apply_to_target(&tmp, AgentTarget::Agy, false).unwrap();
    assert_eq!(first, InitOutcome::Appended(gemini_md.clone()));
    let content = fs::read_to_string(&gemini_md).unwrap();
    assert!(content.contains("Use rtk git"));
    assert!(content.contains("tkr gh"));

    let second = apply_to_target(&tmp, AgentTarget::Agy, false).unwrap();
    assert_eq!(second, InitOutcome::AlreadyPresent(gemini_md));

    // Cursor gets YAML frontmatter; Claude/Codex/OpenCode/Windsurf get created cleanly
    for target in [
        AgentTarget::Claude,
        AgentTarget::Codex,
        AgentTarget::OpenCode,
        AgentTarget::Cursor,
        AgentTarget::Windsurf,
    ] {
        let res = apply_to_target(&tmp, target, false).unwrap();
        assert!(matches!(res, InitOutcome::Created(_)));
        let written = fs::read_to_string(tmp.join(target.rel_path())).unwrap();
        assert!(written.contains("tkr gh"));
        if target == AgentTarget::Cursor {
            assert!(written.contains("alwaysApply: true"));
        }
    }

    let _ = fs::remove_dir_all(&tmp);
}

// ============================================================================
// 4. Real Live Binary Integration Tests (No Mocks!)
//    Run with: cargo test -- --ignored
// ============================================================================

#[test]
#[ignore = "requires live gh auth and network"]
fn live_gh_pr_view_and_error_exit_code() {
    let tkr_bin = env!("CARGO_BIN_EXE_tkr");

    // 1. Real PR view against asyncapi/generator
    let ok_out = Command::new(tkr_bin)
        .args(["gh", "pr", "view", "2356", "-R", "asyncapi/generator", "-c"])
        .output()
        .expect("run tkr gh pr view");
    assert!(ok_out.status.success());
    let stdout = String::from_utf8_lossy(&ok_out.stdout);
    assert!(stdout.contains("protobufjs"));

    // 2. Real non-zero exit code & stderr propagation on non-existent PR
    let err_out = Command::new(tkr_bin)
        .args(["gh", "pr", "view", "999999999", "-R", "asyncapi/generator"])
        .output()
        .expect("run tkr gh pr view on missing PR");
    assert!(!err_out.status.success());
    assert!(!err_out.stderr.is_empty());
}

#[test]
#[ignore = "requires live gh auth and network"]
fn live_gh_api_preserves_ssh_url() {
    let tkr_bin = env!("CARGO_BIN_EXE_tkr");
    let out = Command::new(tkr_bin)
        .args(["gh", "api", "repos/asyncapi/generator"])
        .output()
        .expect("run tkr gh api");
    assert!(out.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert_eq!(parsed["ssh_url"], "git@github.com:asyncapi/generator.git");
    assert!(parsed.get("followers_url").is_none());
}

#[test]
#[ignore = "requires live network"]
fn live_curl_docs_rs_compacts_cleanly() {
    let tkr_bin = env!("CARGO_BIN_EXE_tkr");
    let out = Command::new(tkr_bin)
        .args(["curl", "-sL", "https://docs.rs/memchr/latest/memchr/"])
        .output()
        .expect("run tkr curl");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("memchr"));
    assert!(!stdout.contains("<script>"));
}

#[test]
#[ignore = "requires live gh auth and network"]
fn live_gh_issue_view_preserves_issue_details() {
    let tkr_bin = env!("CARGO_BIN_EXE_tkr");
    let out = Command::new(tkr_bin)
        .args(["gh", "issue", "view", "2351", "-R", "asyncapi/generator"])
        .output()
        .expect("run tkr gh issue view");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("SyntaxError"));
}

#[test]
#[ignore = "requires live gh auth and network"]
fn live_gh_run_view_logs_caps_and_spills_raw_file() {
    let tmp = std::env::temp_dir().join(format!("tokrim-live-log-{}", fastrand::u64(..)));
    let tkr_bin = env!("CARGO_BIN_EXE_tkr");
    let out = Command::new(tkr_bin)
        .args([
            "gh",
            "run",
            "view",
            "48542850387",
            "-R",
            "asyncapi/generator",
            "--log",
        ])
        .env("TOKRIM_SPILL_DIR", &tmp)
        .output()
        .expect("run tkr gh run view --log");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.len() < 40_000,
        "expected Tier-2 cap, got {} bytes",
        stdout.len()
    );
    assert!(stdout.contains("[tkr: compacted"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
#[ignore = "requires live network"]
fn live_curl_github_html_compacts_and_spills() {
    let tmp = std::env::temp_dir().join(format!("tokrim-live-html-{}", fastrand::u64(..)));
    let tkr_bin = env!("CARGO_BIN_EXE_tkr");
    let out = Command::new(tkr_bin)
        .args(["curl", "-sL", "https://github.com/asyncapi/generator"])
        .env("TOKRIM_SPILL_DIR", &tmp)
        .output()
        .expect("run tkr curl github");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("generator"));
    assert!(stdout.contains("[tkr: compacted"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn markdown_empty_input_passes_through_as_zero_bytes() {
    assert_eq!(tokrim::transformer::markdown::compact(""), "");
    assert_eq!(tokrim::transformer::markdown::compact("   \n\n"), "");
}

#[test]
fn diff_omits_lockfiles_and_preserves_source_code_diffs() {
    use tokrim::transformer::diff::DiffTransformer;

    let raw = "\
diff --git a/Cargo.lock b/Cargo.lock
index 1111111..2222222 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -1,4 +1,4 @@
 [[package]]
 name = \"serde\"
-version = \"1.0.0\"
+version = \"1.0.1\"
diff --git a/src/main.rs b/src/main.rs
index 3333333..4444444 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,3 @@
-fn old() {}
+fn new() {}
";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["pr", "diff", "42"]),
    };
    let res = DiffTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(res.compacted);
    assert!(out.contains("[tkr: omitted lockfile diff Cargo.lock"));
    assert!(!out.contains("version = \"1.0.1\""));
    assert!(out.contains("diff --git a/src/main.rs b/src/main.rs"));
    assert!(out.contains("+fn new() {}"));
}

#[test]
fn list_compacts_tabular_gh_output() {
    use tokrim::transformer::list::ListTransformer;

    let raw = "42\tfeat: add tkr init\tOPEN\t\t\t2026-12-10T00:00:00Z\n43\tfix: bug\tMERGED\t\t2026-12-10T01:00:00Z\n";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["pr", "list"]),
    };
    let res = ListTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(res.compacted);
    assert!(out.contains("42 | feat: add tkr init | OPEN"));
    assert!(out.contains("43 | fix: bug | MERGED"));
}

#[test]
fn router_supports_wget_pr_diff_and_pr_list() {
    assert_eq!(
        parse_invocation(&s(&["tkr", "wget", "-qO-", "https://example.com"])),
        Some((TargetTool::Wget, s(&["-qO-", "https://example.com"])))
    );
    assert!(should_bypass(
        TargetTool::Wget,
        &s(&["-O", "out.html", "https://example.com"])
    ));
    assert!(!should_bypass(
        TargetTool::Wget,
        &s(&["-qO-", "https://example.com"])
    ));
    assert_eq!(
        select_pipeline(
            TargetTool::Wget,
            &s(&["-qO-", "https://example.com"]),
            b"<html><body><p>hi</p></body></html>"
        ),
        Pipeline::Html
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Gh,
            &s(&["pr", "diff", "42"]),
            b"diff --git a/x b/x"
        ),
        Pipeline::Diff
    );
    assert_eq!(
        select_pipeline(TargetTool::Gh, &s(&["pr", "list"]), b"42\ttitle\tOPEN"),
        Pipeline::List
    );
}

#[test]
fn stats_records_and_aggregates_savings() {
    let tmp = std::env::temp_dir().join(format!("tokrim-test-stats-{}", fastrand::u64(..)));
    let path = tmp.join("stats.tsv");

    tokrim::stats::record_to_path(&path, 10_000, 2_000).unwrap();
    tokrim::stats::record_to_path(&path, 4_000, 1_000).unwrap();
    let summary = tokrim::stats::read_from_path(&path).unwrap();
    assert_eq!(summary.runs, 2);
    assert_eq!(summary.raw_bytes, 14_000);
    assert_eq!(summary.compacted_bytes, 3_000);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn cli_supports_version_help_and_completions() {
    let tkr_bin = env!("CARGO_BIN_EXE_tkr");

    let ver = Command::new(tkr_bin).arg("--version").output().unwrap();
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains(env!("CARGO_PKG_VERSION")));

    let help = Command::new(tkr_bin).arg("--help").output().unwrap();
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains("Usage:") && help_out.contains("tkr <gh|glab|kubectl|curl|wget>"));

    let comp = Command::new(tkr_bin)
        .args(["completions", "bash"])
        .output()
        .unwrap();
    assert!(comp.status.success());
    assert!(String::from_utf8_lossy(&comp.stdout).contains("_tkr_completions"));
}

#[test]
fn hook_rewrites_allowlisted_and_rtk_gh_curl_without_breaking_other_tools() {
    use tokrim::hook::rewrite_command;

    assert_eq!(
        rewrite_command("gh pr view 42 -R org/repo"),
        Some("tkr gh pr view 42 -R org/repo".to_string())
    );
    assert_eq!(
        rewrite_command("rtk gh api repos/org/repo"),
        Some("tkr gh api repos/org/repo".to_string())
    );
    assert_eq!(
        rewrite_command("curl -sL \"https://docs.rs/memchr\""),
        Some("tkr curl -sL \"https://docs.rs/memchr\"".to_string())
    );
    assert_eq!(
        rewrite_command("wget -qO- https://example.com"),
        Some("tkr wget -qO- https://example.com".to_string())
    );

    // Must NOT touch other tools, bypassable flags, pipes, redirects, or already-tkr commands
    assert_eq!(rewrite_command("rtk git status"), None);
    assert_eq!(rewrite_command("cargo test"), None);
    assert_eq!(rewrite_command("gh auth status"), None);
    assert_eq!(rewrite_command("gh api repos/a/b --jq .name"), None);
    assert_eq!(
        rewrite_command("curl -o page.html https://example.com"),
        None
    );
    assert_eq!(rewrite_command("gh pr view 1 > out.md"), None);
    assert_eq!(rewrite_command("gh pr view 1 | head -n 5"), None);
    assert_eq!(rewrite_command("tkr gh pr view 1"), None);
}

#[test]
fn init_hook_installs_agy_plugin_and_merges_claude_settings_safely() {
    use tokrim::init::{AgentTarget, InitOutcome, apply_hook};

    let tmp = std::env::temp_dir().join(format!("tokrim-test-hook-init-{}", fastrand::u64(..)));
    fs::create_dir_all(&tmp).unwrap();

    // 1. Antigravity plugin install + idempotency
    let agy_first = apply_hook(&tmp, AgentTarget::Agy, false).unwrap();
    assert!(matches!(agy_first, InitOutcome::Created(_)));
    let hooks_json =
        fs::read_to_string(tmp.join(".gemini/config/plugins/tokrim/hooks.json")).unwrap();
    assert!(hooks_json.contains("tkr hook antigravity"));
    assert_eq!(
        apply_hook(&tmp, AgentTarget::Agy, false).unwrap(),
        InitOutcome::AlreadyPresent(tmp.join(".gemini/config/plugins/tokrim/hooks.json"))
    );

    // 2. Claude Code settings.json safe merge (preserving existing theme & hooks)
    let claude_dir = tmp.join(".claude");
    fs::create_dir_all(&claude_dir).unwrap();
    let settings_path = claude_dir.join("settings.json");
    fs::write(
        &settings_path,
        r#"{"theme":"dark","hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"existing-hook"}]}]}}"#,
    )
    .unwrap();

    let claude_first = apply_hook(&tmp, AgentTarget::Claude, false).unwrap();
    assert!(matches!(claude_first, InitOutcome::Appended(_)));
    let merged: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&settings_path).unwrap()).unwrap();
    assert_eq!(merged["theme"], "dark");
    let pre = merged["hooks"]["PreToolUse"].as_array().unwrap();
    assert_eq!(pre.len(), 2);
    assert_eq!(pre[0]["hooks"][0]["command"], "existing-hook");
    assert_eq!(pre[1]["hooks"][0]["command"], "tkr hook claude");

    // Idempotent on second run
    assert_eq!(
        apply_hook(&tmp, AgentTarget::Claude, false).unwrap(),
        InitOutcome::AlreadyPresent(settings_path)
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn init_project_appends_to_existing_agents_md_without_overwriting() {
    use tokrim::init::{InitOutcome, apply_to_file};

    let tmp = std::env::temp_dir().join(format!("tokrim-test-proj-{}", fastrand::u64(..)));
    fs::create_dir_all(&tmp).unwrap();
    let agents_md = tmp.join("AGENTS.md");
    fs::write(&agents_md, "# Project Rules\n- Keep tests green.\n").unwrap();

    let first = apply_to_file(&agents_md, false, false).unwrap();
    assert_eq!(first, InitOutcome::Appended(agents_md.clone()));
    let content = fs::read_to_string(&agents_md).unwrap();
    assert!(content.contains("# Project Rules"));
    assert!(content.contains("Keep tests green."));
    assert!(content.contains("tkr gh"));

    let second = apply_to_file(&agents_md, false, false).unwrap();
    assert_eq!(second, InitOutcome::AlreadyPresent(agents_md));

    let _ = fs::remove_dir_all(&tmp);
}

#[cfg(unix)]
#[test]
fn runner_is_executable_rejects_non_executable_files() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = std::env::temp_dir().join(format!("tokrim-test-exec-{}", fastrand::u64(..)));
    fs::create_dir_all(&tmp).unwrap();
    let file = tmp.join("gh");
    fs::write(&file, "#!/bin/sh\n").unwrap();

    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(!tokrim::runner::is_executable(&file));

    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(tokrim::runner::is_executable(&file));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn router_handles_bundled_curl_flags_and_gh_leading_repo_flag() {
    assert!(should_bypass(
        TargetTool::Curl,
        &s(&["-sI", "https://example.com"])
    ));
    assert!(should_bypass(
        TargetTool::Curl,
        &s(&["-sLo", "out.html", "https://example.com"])
    ));
    assert!(should_bypass(
        TargetTool::Gh,
        &s(&["pr", "view", "42", "--web"])
    ));

    // `-R <owner/repo>` before `pr view` must not confuse positional subcommand detection.
    let gh_leading_r = s(&["-R", "asyncapi/generator", "pr", "view", "2356"]);
    assert!(!should_bypass(TargetTool::Gh, &gh_leading_r));
    assert_eq!(
        select_pipeline(TargetTool::Gh, &gh_leading_r, b"# PR"),
        Pipeline::Markdown
    );
}

#[test]
fn html_handles_less_than_inside_script_and_ignores_data_href() {
    let html = "<!DOCTYPE html><html><head><script>if (a < b && c < d) { console.log(1); }</script></head><body><main><p>Read the <a data-href=\"https://wrong.example\" href=\"https://docs.rs/memchr\">official docs</a> carefully.</p></main></body></html>";
    let ctx = TransformContext {
        tool: "curl",
        args: &s(&["-s", "https://docs.rs/memchr"]),
    };
    let res = HtmlTransformer.transform(html.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(out.contains("[official docs](https://docs.rs/memchr)"));
    assert!(!out.contains("wrong.example"));
    assert!(!out.contains("console.log"));
}

#[test]
fn markdown_handles_uppercase_svg_and_summary_with_attributes() {
    let raw = "<SVG width=\"16\"><path/></SVG>\n<details>\n<summary class=\"x\">Check details</summary>\nFound bug\n</details>\n";
    let out = tokrim::transformer::markdown::compact(raw);
    assert!(!out.contains("<SVG"));
    assert!(out.contains("### Check details"));
    assert!(out.contains("Found bug"));
}

#[test]
fn logs_strips_ansi_osc_hyperlinks() {
    let raw = b"\x1b]8;;https://example.com\x1b\\Click here\x1b]8;;\x1b\\\nerror: failed\n";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["run", "view", "1", "--log"]),
    };
    let res = LogsTransformer.transform(raw, &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(out.contains("Click here"));
    assert!(!out.contains("\x1b]"));
    assert!(out.contains("error: failed"));
}

#[test]
fn spill_tier2_reports_accurate_saved_percentage() {
    let tmp = std::env::temp_dir().join(format!("tokrim-test-pct-{}", fastrand::u64(..)));
    let cfg = SpillConfig {
        dir: tmp.clone(),
        min_raw_bytes: 4096,
        min_saved_bytes: 1024,
        max_output_bytes: 400,
        ttl_secs: 3600,
        ..Default::default()
    };

    let huge = vec![b'a'; 2000];
    let outcome = maybe_spill(&huge, &huge, "curl", &cfg).unwrap();
    let out_str = String::from_utf8(outcome.output).unwrap();
    assert!(!out_str.contains("(0% saved)"));
    assert!(out_str.contains("saved)"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn pipe_sniffs_formats_and_respects_explicit_flags() {
    use tokrim::router::sniff_pipe_pipeline;

    assert_eq!(
        sniff_pipe_pipeline(&[], b"{\"results\":[{\"title\":\"ok\"}]}"),
        Pipeline::Json(JsonProfile::Generic)
    );
    assert_eq!(
        sniff_pipe_pipeline(
            &[],
            b"<!DOCTYPE html><html><body><main><p>hi</p></main></body></html>"
        ),
        Pipeline::Html
    );
    assert_eq!(
        sniff_pipe_pipeline(&[], b"diff --git a/Cargo.lock b/Cargo.lock\n"),
        Pipeline::Diff
    );
    assert_eq!(
        sniff_pipe_pipeline(&[], b"2026-12-10T12:00:00Z error: boom\n"),
        Pipeline::Logs
    );
    assert_eq!(
        sniff_pipe_pipeline(
            &[],
            b"<!-- bot -->\n<details><summary>Hi</summary></details>\n"
        ),
        Pipeline::Markdown
    );
    assert_eq!(
        sniff_pipe_pipeline(&[], b"Just plain prose from a script.\n"),
        Pipeline::Passthrough
    );
    // Explicit flag overrides auto-sniffing
    assert_eq!(
        sniff_pipe_pipeline(&s(&["--md"]), b"plain text"),
        Pipeline::Markdown
    );
}

#[test]
fn cli_pipe_compacts_stdin_html_and_json() {
    use std::io::Write;
    use std::process::Stdio;

    let tkr_bin = env!("CARGO_BIN_EXE_tkr");
    let html_fixture = fixture("curl_search.html");

    let mut child = Command::new(tkr_bin)
        .arg("pipe")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn tkr pipe");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&html_fixture)
        .unwrap();
    let out = child.wait_with_output().unwrap();

    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("# memchr"));
    assert!(!stdout.contains("__NEXT_DATA__"));
    assert!(stdout.len() < html_fixture.len() / 2);
}

#[test]
fn init_code_mode_appends_idempotently_to_existing_rules() {
    use tokrim::init::{AgentTarget, InitOutcome, apply_code_mode_to_target, apply_to_target};

    let tmp = std::env::temp_dir().join(format!("tokrim-test-cm-{}", fastrand::u64(..)));
    fs::create_dir_all(&tmp).unwrap();

    // First add base tkr rules, then append Code Mode rules
    apply_to_target(&tmp, AgentTarget::Claude, false).unwrap();
    let cm_first = apply_code_mode_to_target(&tmp, AgentTarget::Claude, false).unwrap();
    assert!(matches!(cm_first, InitOutcome::Appended(_)));

    let content = fs::read_to_string(tmp.join(AgentTarget::Claude.rel_path())).unwrap();
    assert!(content.contains("tkr gh"));
    assert!(content.contains("## Code Mode (Max Token Efficiency)"));
    assert!(content.contains("| tkr pipe"));

    // Second Code Mode run is a no-op
    let cm_second = apply_code_mode_to_target(&tmp, AgentTarget::Claude, false).unwrap();
    assert!(matches!(cm_second, InitOutcome::AlreadyPresent(_)));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn list_trims_iso_timestamps_and_shrinks_piped_gh_pr_list() {
    use tokrim::transformer::list::ListTransformer;

    let raw = "2350\tfix: clear stop event\tzdantea:fix/ws\tOPEN\t2026-12-06T20:08:21Z\n\
               2347\tci: prevent duplicate prs\tuser:fix/docs\tOPEN\t2026-12-05T10:33:40Z\n";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["pr", "list"]),
    };
    let res = ListTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(res.compacted);
    assert!(out.len() < raw.len());
    assert!(out.contains("2026-12-06\n"));
    assert!(!out.contains("T20:08:21Z"));
}

#[test]
fn json_cap_preserves_valid_json_above_budget_and_handles_nested_arrays() {
    use serde_json::{Value, json};
    use tokrim::transformer::json::cap_json_value;

    let items: Vec<Value> = (0..300)
        .map(|i| json!({"id": i, "num": format!("0.1.{}", i), "yanked": false}))
        .collect();
    let mut val = json!([
        {"meta": "small"},
        {"crate": {"id": "serde_json"}, "versions": items}
    ]);

    let out = cap_json_value(&mut val, 2048).unwrap();
    assert!(out.len() <= 2048);
    let parsed: Value = serde_json::from_slice(&out).expect("capped JSON must remain valid");
    assert_eq!(parsed[1]["crate"]["id"], "serde_json");
    assert!(parsed[1]["versions"].as_array().unwrap().len() < 300);

    let obj_items: Vec<Value> = (0..200).map(|i| json!({"id": i, "name": "item"})).collect();
    let mut obj_val = json!({"crate": "serde_json", "versions": obj_items});
    let obj_out = cap_json_value(&mut obj_val, 1024).unwrap();
    assert!(obj_out.len() <= 1024);
    let obj_parsed: Value = serde_json::from_slice(&obj_out).unwrap();
    assert_eq!(obj_parsed["_tkr_truncated"], json!(true));
}

#[test]
fn spill_respects_cap_utf8_on_overflow_false() {
    let tmp_dir = std::env::temp_dir().join(format!("tokrim-json-spill-{}", fastrand::u64(..)));
    let cfg = SpillConfig {
        dir: tmp_dir.clone(),
        min_raw_bytes: 100,
        min_saved_bytes: 10,
        max_output_bytes: 200,
        ttl_secs: 3600,
        pointer_on_stdout: false,
        cap_utf8_on_overflow: false,
    };
    let raw = vec![b'x'; 500];
    let compacted = br#"{"ok":true,"items":[1,2,3]}"#.repeat(10);
    let outcome = maybe_spill(&raw, &compacted, "curl", &cfg).unwrap();
    assert_eq!(outcome.output, compacted);
    assert!(outcome.spill_path.is_some());
    assert!(outcome.pointer.is_some());

    let _ = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn html_preserves_tables_code_langs_entities_and_spa_metadata() {
    use tokrim::transformer::html::HtmlTransformer;

    let html = r#"
    <html><body><main>
      <h1>Docs &mdash; Guide &#x2192; v2</h1>
      <pre><code class="language-rust">fn main() {}</code></pre>
      <table>
        <tr><th>Flag</th><th>Meaning</th></tr>
        <tr><td><code>-c</code></td><td>Show comments</td></tr>
      </table>
    </main></body></html>"#;
    let ctx = TransformContext {
        tool: "curl",
        args: &s(&["-sL", "https://example.com"]),
    };
    let res = HtmlTransformer.transform(html.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(out.contains("# Docs — Guide → v2"));
    assert!(out.contains("```rust\nfn main() {}\n```"));
    assert!(out.contains("| Flag | Meaning |\n| --- | --- |\n| `-c` | Show comments |"));

    let spa_html = r#"<html><head>
      <title>My SPA App &ndash; Dashboard</title>
      <meta name="description" content="Fast analytics for teams &amp; devs">
    </head><body><div id="root"></div></body></html>"#;
    let spa_res = HtmlTransformer.transform(spa_html.as_bytes(), &ctx);
    let spa_out = String::from_utf8(spa_res.output).unwrap();
    assert!(spa_out.contains("# My SPA App – Dashboard"));
    assert!(spa_out.contains("Fast analytics for teams & devs"));
}

#[test]
fn router_and_diff_handle_expanded_gh_subcommands_and_generated_files() {
    use tokrim::transformer::diff::DiffTransformer;

    assert!(!should_bypass(TargetTool::Gh, &s(&["pr", "checks", "42"])));
    assert!(!should_bypass(
        TargetTool::Gh,
        &s(&["search", "issues", "tokrim"])
    ));
    assert!(!should_bypass(
        TargetTool::Gh,
        &s(&["release", "view", "v0.4.0"])
    ));
    assert!(!should_bypass(TargetTool::Gh, &s(&["repo", "view"])));
    assert_eq!(
        select_pipeline(
            TargetTool::Gh,
            &s(&["pr", "checks", "42"]),
            b"ci\tpass\t1m\n"
        ),
        Pipeline::List
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Gh,
            &s(&["release", "view", "v0.4.0"]),
            b"## Notes\n"
        ),
        Pipeline::Markdown
    );

    let diff = "diff --git a/dist/app.min.js b/dist/app.min.js\n+minified()\n\
                diff --git a/src/lib.rs b/src/lib.rs\n+pub fn ok() {}\n";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["pr", "diff"]),
    };
    let res = DiffTransformer.transform(diff.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(out.contains("[tkr: omitted generated diff dist/app.min.js (2 lines)]"));
    assert!(out.contains("+pub fn ok() {}"));
}

#[test]
fn pr_checks_summarizes_passing_and_preserves_failing_with_urls() {
    use tokrim::transformer::list::ListTransformer;

    let all_green = "\
Analyze (actions)\tpass\t40s\thttps://github.com/org/repo/actions/runs/1/job/10\t\n\
Lint\tpass\t12s\thttps://github.com/org/repo/actions/runs/1/job/11\t\n\
CodeRabbit\tskipping\t0\thttps://app.coderabbit.ai/pr/1\t\n";
    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["-R", "org/repo", "pr", "checks", "2356"]),
    };
    let green_res = ListTransformer.transform(all_green.as_bytes(), &ctx);
    let green_out = String::from_utf8(green_res.output).unwrap();
    assert!(green_res.compacted);
    assert_eq!(green_out, "Checks: 2 passed, 1 skipped\n");

    let mixed = "\
Analyze (actions)\tpass\t40s\thttps://github.com/org/repo/actions/runs/1/job/10\t\n\
Unit tests (ubuntu)\tfail\t1m12s\thttps://github.com/org/repo/actions/runs/2/job/20\t\n\
Acceptance tests (py)\tpending\t0\thttps://github.com/org/repo/actions/runs/2/job/21\t\n\
CodeRabbit\tskipping\t0\thttps://app.coderabbit.ai/pr/1\t\n";
    let mixed_res = ListTransformer.transform(mixed.as_bytes(), &ctx);
    let mixed_out = String::from_utf8(mixed_res.output).unwrap();
    assert!(mixed_out.contains(
        "Unit tests (ubuntu) | fail | 1m12s | https://github.com/org/repo/actions/runs/2/job/20"
    ));
    assert!(mixed_out.contains(
        "Acceptance tests (py) | pending | 0 | https://github.com/org/repo/actions/runs/2/job/21"
    ));
    assert!(!mixed_out.contains("job/10"));
    assert!(mixed_out.ends_with("Checks: 1 passed, 1 skipped, 2 attention\n"));
}

#[test]
fn json_github_strips_links_and_compacts_embedded_pr_repos() {
    use serde_json::{Value, json};

    let raw = serde_json::to_vec(&json!({
        "number": 2356,
        "title": "fix: handle edge case",
        "html_url": "https://github.com/org/repo/pull/2356",
        "_links": {
            "self": {"href": "https://api.github.com/repos/org/repo/pulls/2356"},
            "html": {"href": "https://github.com/org/repo/pull/2356"}
        },
        "base": {
            "ref": "main",
            "sha": "abc123",
            "repo": {
                "id": 1,
                "full_name": "org/repo",
                "html_url": "https://github.com/org/repo",
                "default_branch": "main",
                "description": "Long duplicated repo description",
                "topics": ["rust", "cli"],
                "license": {"key": "mit", "name": "MIT License"}
            }
        },
        "head": {
            "ref": "fix/edge-case",
            "sha": "def456",
            "repo": {
                "id": 2,
                "full_name": "fork/repo",
                "html_url": "https://github.com/fork/repo",
                "fork": true,
                "description": "Long duplicated fork description",
                "topics": ["rust", "cli"]
            }
        }
    }))
    .unwrap();

    let ctx = TransformContext {
        tool: "gh",
        args: &s(&["api", "repos/org/repo/pulls/2356"]),
    };
    let res = JsonTransformer {
        profile: JsonProfile::GitHub,
    }
    .transform(&raw, &ctx);
    assert!(res.compacted);

    let parsed: Value = serde_json::from_slice(&res.output).unwrap();
    assert!(parsed.get("_links").is_none());
    assert_eq!(parsed["base"]["ref"], "main");
    assert_eq!(parsed["base"]["repo"]["full_name"], "org/repo");
    assert!(parsed["base"]["repo"].get("topics").is_none());
    assert!(parsed["base"]["repo"].get("license").is_none());
    assert_eq!(parsed["head"]["repo"]["full_name"], "fork/repo");
    assert_eq!(parsed["head"]["repo"]["fork"], true);
    assert!(parsed["head"]["repo"].get("description").is_none());
}

#[test]
fn cli_pipe_handles_oversized_json_and_keeps_valid_stdout() {
    use serde_json::{Value, json};
    use std::io::Write;
    use std::process::{Command, Stdio};

    let items: Vec<Value> = (0..800)
        .map(|i| json!({"id": i, "name": format!("release-0.1.{}", i), "notes": "changelog entry"}))
        .collect();
    let payload = serde_json::to_vec(&json!({"crate": "tokrim", "versions": items})).unwrap();
    assert!(payload.len() > 32_768);

    let tmp_spill = std::env::temp_dir().join(format!("tokrim-pipe-json-{}", fastrand::u64(..)));
    let bin = env!("CARGO_BIN_EXE_tkr");
    let mut child = Command::new(bin)
        .args(["pipe", "--json"])
        .env("TOKRIM_SPILL_DIR", &tmp_spill)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn tkr pipe --json");
    child.stdin.take().unwrap().write_all(&payload).unwrap();
    let out = child.wait_with_output().unwrap();

    assert!(out.status.success());
    assert!(out.stdout.len() <= 32_768);
    let parsed: Value = serde_json::from_slice(&out.stdout).expect("stdout must stay valid JSON");
    assert_eq!(parsed["crate"], "tokrim");
    assert_eq!(parsed["_tkr_truncated"], json!(true));
    assert!(parsed["versions"].as_array().unwrap().len() < 800);

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("[tkr: compacted "));
    assert!(stderr.contains("| raw: "));

    let _ = fs::remove_dir_all(&tmp_spill);
}

#[test]
fn router_and_hook_support_glab_allowlist_and_bypass_rules() {
    use tokrim::hook::rewrite_command;

    assert_eq!(
        parse_invocation(&s(&["tkr", "glab", "mr", "view", "42"])),
        Some((TargetTool::Glab, s(&["mr", "view", "42"])))
    );
    assert_eq!(
        parse_invocation(&s(&["glab", "ci", "trace", "100"])),
        Some((TargetTool::Glab, s(&["ci", "trace", "100"])))
    );

    // Interactive TUI, auth, and --web stay bypassed
    assert!(should_bypass(TargetTool::Glab, &s(&["auth", "status"])));
    assert!(should_bypass(TargetTool::Glab, &s(&["ci", "view"])));
    assert!(should_bypass(
        TargetTool::Glab,
        &s(&["mr", "view", "42", "--web"])
    ));

    // Allowlisted subcommands are compacted
    assert!(!should_bypass(
        TargetTool::Glab,
        &s(&["-R", "group/proj", "mr", "diff", "42"])
    ));
    assert!(!should_bypass(
        TargetTool::Glab,
        &s(&["api", "projects/1/merge_requests"])
    ));

    assert_eq!(
        select_pipeline(
            TargetTool::Glab,
            &s(&["api", "projects/1/merge_requests"]),
            b"[]"
        ),
        Pipeline::Json(JsonProfile::GitLab)
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Glab,
            &s(&["mr", "view", "42", "-F", "json"]),
            b"{}"
        ),
        Pipeline::Json(JsonProfile::GitLab)
    );
    assert_eq!(
        select_pipeline(TargetTool::Glab, &s(&["mr", "diff", "42"]), b"diff --git"),
        Pipeline::Diff
    );
    assert_eq!(
        select_pipeline(TargetTool::Glab, &s(&["mr", "list"]), b"1\tfeat\n"),
        Pipeline::List
    );
    assert_eq!(
        select_pipeline(TargetTool::Glab, &s(&["ci", "trace", "100"]), b"log line"),
        Pipeline::Logs
    );
    assert_eq!(
        select_pipeline(TargetTool::Glab, &s(&["mr", "view", "42"]), b"# MR"),
        Pipeline::Markdown
    );

    assert_eq!(
        rewrite_command("glab mr view 42").as_deref(),
        Some("tkr glab mr view 42")
    );
    assert_eq!(rewrite_command("glab ci view"), None);
}

#[test]
fn json_gitlab_compacts_description_and_strips_boilerplate() {
    use serde_json::{Value, json};

    let raw = serde_json::to_vec(&json!({
        "iid": 4562,
        "title": "fix: artifact auth",
        "source_branch": "fix/auth",
        "target_branch": "main",
        "web_url": "https://gitlab.com/gitlab-org/cli/-/merge_requests/4562",
        "description": "<!-- bot-meta -->\n<details>\n<summary>Details</summary>\nFixed token refresh.\n</details>\n",
        "author": {
            "id": 99,
            "username": "dev",
            "avatar_url": "https://secure.gravatar.com/avatar/abc",
            "gravatar_id": "abc"
        },
        "_links": {
            "self": "https://gitlab.com/api/v4/projects/1/merge_requests/4562"
        },
        "time_stats": {
            "time_estimate": 0,
            "total_time_spent": 0,
            "human_time_estimate": null,
            "human_total_time_spent": null
        }
    }))
    .unwrap();

    let ctx = TransformContext {
        tool: "glab",
        args: &s(&["api", "projects/1/merge_requests/4562"]),
    };
    let res = JsonTransformer {
        profile: JsonProfile::GitLab,
    }
    .transform(&raw, &ctx);
    assert!(res.compacted);

    let parsed: Value = serde_json::from_slice(&res.output).unwrap();
    assert!(parsed.get("_links").is_none());
    assert!(parsed.get("time_stats").is_none());
    assert!(parsed["author"].get("avatar_url").is_none());
    assert!(parsed["author"].get("gravatar_id").is_none());
    assert_eq!(parsed["iid"], 4562);
    assert_eq!(parsed["source_branch"], "fix/auth");
    assert_eq!(
        parsed["web_url"],
        "https://gitlab.com/gitlab-org/cli/-/merge_requests/4562"
    );
    let desc = parsed["description"].as_str().unwrap();
    assert!(!desc.contains("<!-- bot-meta -->"));
    assert!(desc.contains("### Details"));
    assert!(desc.contains("Fixed token refresh."));
}

#[test]
fn router_and_hook_support_kubectl_allowlist_and_bypass_rules() {
    use tokrim::hook::rewrite_command;

    assert_eq!(
        parse_invocation(&s(&["tkr", "kubectl", "get", "pods", "-n", "prod"])),
        Some((TargetTool::Kubectl, s(&["get", "pods", "-n", "prod"])))
    );
    assert_eq!(
        parse_invocation(&s(&["kubectl", "logs", "my-pod"])),
        Some((TargetTool::Kubectl, s(&["logs", "my-pod"])))
    );

    // Streaming, interactive, mutating, and custom-format commands stay bypassed
    assert!(should_bypass(
        TargetTool::Kubectl,
        &s(&["logs", "-f", "my-pod"])
    ));
    assert!(should_bypass(
        TargetTool::Kubectl,
        &s(&["get", "pods", "--watch"])
    ));
    assert!(should_bypass(
        TargetTool::Kubectl,
        &s(&["exec", "-it", "my-pod", "--", "sh"])
    ));
    assert!(should_bypass(
        TargetTool::Kubectl,
        &s(&["apply", "-f", "deploy.yaml"])
    ));
    assert!(should_bypass(
        TargetTool::Kubectl,
        &s(&["get", "pods", "-o", "yaml"])
    ));
    assert!(should_bypass(
        TargetTool::Kubectl,
        &s(&["get", "pods", "-o", "jsonpath={.items[*].metadata.name}"])
    ));

    // Read-only allowlisted commands are compacted
    assert!(!should_bypass(
        TargetTool::Kubectl,
        &s(&["-n", "kube-system", "get", "pods", "-o", "json"])
    ));
    assert!(!should_bypass(
        TargetTool::Kubectl,
        &s(&["describe", "pod", "api-123"])
    ));
    assert!(!should_bypass(
        TargetTool::Kubectl,
        &s(&["logs", "api-123", "--tail=200"])
    ));

    assert_eq!(
        select_pipeline(
            TargetTool::Kubectl,
            &s(&["get", "pods", "-o", "json"]),
            b"{}"
        ),
        Pipeline::Json(JsonProfile::Kubernetes)
    );
    assert_eq!(
        select_pipeline(TargetTool::Kubectl, &s(&["logs", "api-123"]), b"log line"),
        Pipeline::Logs
    );
    assert_eq!(
        select_pipeline(
            TargetTool::Kubectl,
            &s(&["get", "pods", "-A"]),
            b"NAMESPACE   NAME\n"
        ),
        Pipeline::List
    );

    assert_eq!(
        rewrite_command("kubectl get pods -n default").as_deref(),
        Some("tkr kubectl get pods -n default")
    );
    assert_eq!(rewrite_command("kubectl logs -f api-123"), None);
    assert_eq!(rewrite_command("kubectl exec -it api-123 -- sh"), None);
}

#[test]
fn json_kubernetes_strips_managed_fields_and_last_applied_annotation() {
    use serde_json::{Value, json};

    let raw = serde_json::to_vec(&json!({
        "apiVersion": "v1",
        "kind": "Pod",
        "metadata": {
            "name": "web-0",
            "namespace": "prod",
            "uid": "1234-5678",
            "resourceVersion": "99999",
            "generation": 2,
            "labels": {"app": "web"},
            "annotations": {
                "kubectl.kubernetes.io/last-applied-configuration": "{\"huge\":\"manifest\"}",
                "prometheus.io/scrape": "true"
            },
            "managedFields": [
                {"manager": "kubectl-client-side-apply", "operation": "Update", "fieldsV1": {"a": 1}}
            ]
        },
        "status": {
            "phase": "Running"
        }
    }))
    .unwrap();

    let ctx = TransformContext {
        tool: "kubectl",
        args: &s(&["get", "pod", "web-0", "-o", "json"]),
    };
    let res = JsonTransformer {
        profile: JsonProfile::Kubernetes,
    }
    .transform(&raw, &ctx);
    assert!(res.compacted);

    let parsed: Value = serde_json::from_slice(&res.output).unwrap();
    assert_eq!(parsed["metadata"]["name"], "web-0");
    assert_eq!(parsed["metadata"]["namespace"], "prod");
    assert_eq!(parsed["metadata"]["labels"]["app"], "web");
    assert_eq!(
        parsed["metadata"]["annotations"]["prometheus.io/scrape"],
        "true"
    );
    assert!(
        parsed["metadata"]["annotations"]
            .get("kubectl.kubernetes.io/last-applied-configuration")
            .is_none()
    );
    assert!(parsed["metadata"].get("managedFields").is_none());
    assert!(parsed["metadata"].get("uid").is_none());
    assert!(parsed["metadata"].get("resourceVersion").is_none());
    assert_eq!(parsed["status"]["phase"], "Running");
}

#[test]
fn list_compacts_kubectl_space_padded_tables_losslessly() {
    use tokrim::transformer::list::ListTransformer;

    let raw = "\
NAME                          READY   STATUS             RESTARTS        AGE\n\
web-deployment-7d9f8b-abcde   1/1     Running            0               5d\n\
worker-0                      0/1     CrashLoopBackOff   4 (12m ago)     1h\n";
    let ctx = TransformContext {
        tool: "kubectl",
        args: &s(&["get", "pods"]),
    };
    let res = ListTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(res.compacted);
    assert!(out.len() < raw.len());
    assert!(out.contains("NAME | READY | STATUS | RESTARTS | AGE\n"));
    assert!(out.contains("worker-0 | 0/1 | CrashLoopBackOff | 4 (12m ago) | 1h\n"));
}

#[test]
fn describe_compacts_kubectl_describe_output_losslessly() {
    use tokrim::transformer::describe::DescribeTransformer;

    let raw = concat!(
        "Name:                 coredns-abc\n",
        "Namespace:            kube-system\n",
        "Priority:             2000000000\n",
        "Annotations:          <none>\n",
        "                      kubectl.kubernetes.io/last-applied-configuration: {\"kind\":\"Pod\"}\n",
        "IP:                   \n",
        "Taints:               <none>\n",
        "Containers:\n",
        "  coredns:\n",
        "    Image:            registry.k8s.io/coredns/coredns:v1.14.2\n",
        "    Container ID:     \n",
        "Events:\n",
        "  Type    Reason     Age   From               Message\n",
        "  Normal  Scheduled  14s   default-scheduler  Successfully assigned pod\n",
    );

    let ctx = TransformContext {
        tool: "kubectl",
        args: &s(&["describe", "pod", "coredns-abc"]),
    };
    let res = DescribeTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(res.compacted);
    assert!(out.len() < raw.len());
    assert!(out.contains("Name: coredns-abc\n"));
    assert!(out.contains("  coredns:\n    Image: registry.k8s.io/coredns/coredns:v1.14.2\n"));
    assert!(out.contains("kubectl.kubernetes.io/last-applied-configuration: <omitted>\n"));
    assert!(!out.contains("<none>"));
    assert!(!out.contains("Container ID:"));
    assert!(
        out.contains(
            "  Normal | Scheduled | 14s | default-scheduler | Successfully assigned pod\n"
        )
    );
}

#[test]
fn list_deduplicates_glab_mr_and_release_columns() {
    use tokrim::transformer::list::ListTransformer;

    let raw = "\
!4785\tgitlab-org/cli!4785\tchore(deps): update\t(main) <- (renovate/jwt)\n\
v1.140.0\tv1.140.0\tabout 1 day ago\n";
    let ctx = TransformContext {
        tool: "glab",
        args: &s(&["mr", "list"]),
    };
    let res = ListTransformer.transform(raw.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(res.compacted);
    assert!(out.contains("gitlab-org/cli!4785 | chore(deps): update | (main) <- (renovate/jwt)\n"));
    assert!(out.contains("v1.140.0 | 1 day ago\n"));
}

#[test]
fn html_strips_rustdoc_section_anchor_glyphs() {
    use tokrim::transformer::html::HtmlTransformer;

    let html = r##"<html><body><main>
      <h2>Struct Foo <a href="#struct-foo">§</a></h2>
      <p>See <a href="https://docs.rs">docs.rs</a> for details.</p>
    </main></body></html>"##;
    let ctx = TransformContext {
        tool: "curl",
        args: &s(&["-sL", "https://docs.rs"]),
    };
    let res = HtmlTransformer.transform(html.as_bytes(), &ctx);
    let out = String::from_utf8(res.output).unwrap();
    assert!(!out.contains("[§]"));
    assert!(out.contains("[docs.rs](https://docs.rs)"));
}
