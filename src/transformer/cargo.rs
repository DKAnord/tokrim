//! Compacts `cargo` output (`test`, `build`, `check`, `clippy`, `doc`, `bench`, `fmt --check`)
//! while preserving 100% of compiler errors, diagnostic spans, help/note lines, failing tests,
//! panic messages, captured stdout for failures, and summary lines.
//!
//! Strips ANSI escapes, crate progress lines (`Compiling`, `Checking`, `Downloading`, etc.),
//! verbose passing/ignored test lines (`test ... ok`), empty `running 0 tests` blocks, and
//! collapses identical warning blocks into `(xN)`.

use crate::transformer::logs::strip_ansi;
use crate::transformer::{TransformContext, TransformResult, Transformer, collapse_blank_lines};

/// Compacts `cargo` stdout and stderr output without hiding errors or failure details.
pub struct CargoTransformer;

impl Transformer for CargoTransformer {
    fn transform(&self, input: &[u8], _ctx: &TransformContext<'_>) -> TransformResult {
        let Ok(raw_text) = std::str::from_utf8(input) else {
            return TransformResult {
                output: input.to_vec(),
                compacted: false,
            };
        };

        let text = strip_ansi(raw_text);
        let cleaned = compact_cargo(&text);
        let out = cleaned.into_bytes();
        let compacted = out.len() != input.len() || out.as_slice() != input;
        TransformResult {
            output: out,
            compacted,
        }
    }
}

fn compact_cargo(input: &str) -> String {
    if !looks_like_cargo(input) {
        return input.to_string();
    }

    let lines: Vec<&str> = input.lines().collect();
    let mut out = String::with_capacity(input.len() / 2);
    let mut warnings: Vec<(String, usize)> = Vec::new();
    let mut in_failures_block = false;
    let mut pending_empty_suite = false;
    let mut i = 0;

    while i < lines.len() {
        let raw_line = lines[i];
        // Handle carriage-return progress overwrites (`Building [==>  ]\rCompiling foo`).
        let line = raw_line
            .trim_end_matches('\r')
            .rsplit('\r')
            .next()
            .unwrap_or("")
            .trim_end();
        let trimmed = line.trim();

        // Inside `failures:` ... `test result: FAILED.`, preserve every single line verbatim.
        if in_failures_block {
            out.push_str(line);
            out.push('\n');
            if trimmed.starts_with("test result:") {
                in_failures_block = false;
            }
            i += 1;
            continue;
        }

        if trimmed == "failures:" {
            in_failures_block = true;
            pending_empty_suite = false;
            out.push_str(line);
            out.push('\n');
            i += 1;
            continue;
        }

        // Collapse empty `running 0 tests` + `test result: ok. 0 passed; 0 failed; ...` noise blocks.
        if trimmed == "running 0 tests" {
            pending_empty_suite = true;
            i += 1;
            continue;
        }
        if pending_empty_suite && trimmed.is_empty() {
            i += 1;
            continue;
        }
        if pending_empty_suite && trimmed.starts_with("test result: ok. 0 passed; 0 failed;") {
            pending_empty_suite = false;
            i += 1;
            continue;
        }
        if pending_empty_suite {
            pending_empty_suite = false;
            out.push_str("running 0 tests\n");
        }

        // Drop high-volume crate/download/doc progress noise.
        if is_progress_noise(trimmed) {
            i += 1;
            continue;
        }

        // Drop verbose passing/ignored individual test lines (counts remain in `test result:`).
        if is_passing_test_line(trimmed) {
            i += 1;
            continue;
        }

        // Always keep compiler errors and their full diagnostic block verbatim.
        if is_error_header(trimmed) {
            out.push_str(line);
            out.push('\n');
            i += 1;
            while i < lines.len() {
                let next_raw = lines[i]
                    .trim_end_matches('\r')
                    .rsplit('\r')
                    .next()
                    .unwrap_or("")
                    .trim_end();
                let next_trim = next_raw.trim();
                if is_block_boundary(next_trim) {
                    break;
                }
                out.push_str(next_raw);
                out.push('\n');
                i += 1;
            }
            continue;
        }

        // Capture warning blocks and deduplicate identical ones into `(xN)`.
        if trimmed.starts_with("warning:") && !is_warning_summary(trimmed) {
            let mut block = String::new();
            block.push_str(line);
            block.push('\n');
            i += 1;
            while i < lines.len() {
                let next_raw = lines[i]
                    .trim_end_matches('\r')
                    .rsplit('\r')
                    .next()
                    .unwrap_or("")
                    .trim_end();
                let next_trim = next_raw.trim();
                if is_block_boundary(next_trim) {
                    break;
                }
                block.push_str(next_raw);
                block.push('\n');
                i += 1;
            }
            let block_trim = block.trim_end().to_string();
            if let Some((_, count)) = warnings.iter_mut().find(|(b, _)| b == &block_trim) {
                *count += 1;
            } else {
                warnings.push((block_trim, 1));
            }
            continue;
        }

        // Keep warning summary lines, `Finished`, `Running`, `Doc-tests`, `test ... FAILED`, etc.
        out.push_str(line);
        out.push('\n');
        i += 1;
    }

    if !warnings.is_empty() {
        let mut warn_out = String::new();
        for (block, count) in warnings {
            if count > 1 {
                if let Some((first, rest)) = block.split_once('\n') {
                    warn_out.push_str(&format!("{first} (x{count})\n{rest}\n"));
                } else {
                    warn_out.push_str(&format!("{block} (x{count})\n"));
                }
            } else {
                warn_out.push_str(&block);
                warn_out.push('\n');
            }
            warn_out.push('\n');
        }
        warn_out.push_str(&out);
        out = warn_out;
    }

    collapse_blank_lines(&out)
}

fn looks_like_cargo(input: &str) -> bool {
    const MARKERS: &[&str] = &[
        "Compiling ",
        "Checking ",
        "Downloading ",
        "Downloaded ",
        "Updating ",
        "Locking ",
        "Documenting ",
        "Finished ",
        "Fresh ",
        "Running ",
        "Doc-tests ",
        "running ",
        "test result: ",
        "error[E",
        "error: could not compile",
        "warning: ",
        "Blocking waiting for file lock",
    ];
    input.lines().take(80).any(|l| {
        let t = l.trim_start();
        MARKERS.iter().any(|m| t.starts_with(m))
    }) || input.contains("test result: ")
        || input.contains("error[E")
        || input.contains("Finished `")
        || input.contains("Finished dev ")
        || input.contains("Finished release ")
}

fn is_progress_noise(trimmed: &str) -> bool {
    trimmed.starts_with("Compiling ")
        || trimmed.starts_with("Checking ")
        || trimmed.starts_with("Downloading ")
        || trimmed.starts_with("Downloaded ")
        || trimmed.starts_with("Updating ")
        || trimmed.starts_with("Locking ")
        || trimmed.starts_with("Adding ")
        || trimmed.starts_with("Removing ")
        || trimmed.starts_with("Fresh ")
        || trimmed.starts_with("Documenting ")
        || trimmed.starts_with("Fetching ")
        || trimmed.starts_with("Blocking waiting for file lock")
        || trimmed.starts_with("Building [")
}

fn is_passing_test_line(trimmed: &str) -> bool {
    trimmed.starts_with("test ")
        && (trimmed.ends_with(" ... ok") || trimmed.ends_with(" ... ignored"))
}

fn is_error_header(trimmed: &str) -> bool {
    trimmed.starts_with("error[") || trimmed.starts_with("error:")
}

fn is_warning_summary(trimmed: &str) -> bool {
    trimmed.contains("generated ") && trimmed.contains("warning")
}

fn is_block_boundary(trimmed: &str) -> bool {
    trimmed.is_empty()
        || is_progress_noise(trimmed)
        || is_error_header(trimmed)
        || trimmed.starts_with("warning:")
        || trimmed.starts_with("Finished ")
        || trimmed.starts_with("Running ")
}
