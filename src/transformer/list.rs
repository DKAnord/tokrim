//! Compacts tabular `gh` list outputs (`pr list`, `issue list`, `run list`, `pr checks`, `search`).
//!
//! `gh` separates columns with tabs when piped. For list tables, this module trims each
//! cell, shortens RFC3339 timestamps to `YYYY-MM-DD`, and joins columns with ` | `.
//! For `gh pr checks`, passing and skipped checks are summarized into counts while any
//! failing, pending, or cancelled checks keep their full row and job URL.

use crate::transformer::{TransformContext, TransformResult, Transformer};

/// Compacts tabular `gh` list and check outputs into concise lines.
pub struct ListTransformer;

impl Transformer for ListTransformer {
    fn transform(&self, input: &[u8], ctx: &TransformContext<'_>) -> TransformResult {
        let Ok(text) = std::str::from_utf8(input) else {
            return TransformResult {
                output: input.to_vec(),
                compacted: false,
            };
        };

        if text.trim().is_empty() {
            return TransformResult {
                output: Vec::new(),
                compacted: !input.is_empty(),
            };
        }

        let out = if is_pr_checks(ctx) {
            compact_pr_checks(text)
        } else if ctx.tool == "kubectl" {
            compact_whitespace_table(text)
        } else {
            compact_table(text)
        };

        let compacted = out.len() != input.len() || out.as_bytes() != input;
        TransformResult {
            output: out.into_bytes(),
            compacted,
        }
    }
}

/// Returns true when the command is `gh pr checks`.
fn is_pr_checks(ctx: &TransformContext<'_>) -> bool {
    ctx.tool == "gh" && crate::router::gh_positional_subcommands(ctx.args) == ("pr", "checks")
}

/// Summarizes passing/skipped checks into counts while keeping any failing,
/// pending, or cancelled checks in full (including their Actions job URL).
fn compact_pr_checks(text: &str) -> String {
    let mut passed = 0usize;
    let mut skipped = 0usize;
    let mut attention_rows = Vec::new();

    for line in text.lines() {
        let cols: Vec<&str> = line
            .split('\t')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();
        if cols.len() < 2 {
            if !cols.is_empty() {
                attention_rows.push(cols.join(" | "));
            }
            continue;
        }
        match cols[1].to_ascii_lowercase().as_str() {
            "pass" => passed += 1,
            "skipping" | "neutral" => skipped += 1,
            _ => attention_rows.push(cols.join(" | ")),
        }
    }

    let mut out = String::new();
    for row in &attention_rows {
        out.push_str(row);
        out.push('\n');
    }

    let mut summary_parts = Vec::new();
    if passed > 0 {
        summary_parts.push(format!("{} passed", passed));
    }
    if skipped > 0 {
        summary_parts.push(format!("{} skipped", skipped));
    }
    if !attention_rows.is_empty() {
        summary_parts.push(format!("{} attention", attention_rows.len()));
    }
    if summary_parts.is_empty() {
        out.push_str("Checks: 0 passed\n");
    } else {
        out.push_str("Checks: ");
        out.push_str(&summary_parts.join(", "));
        out.push('\n');
    }
    out
}

/// Formats tab-separated list rows into ` | `-delimited lines with date-only timestamps.
fn compact_table(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let cols: Vec<&str> = line
            .split('\t')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(compact_list_cell)
            .collect();
        if !cols.is_empty() {
            out.push_str(&cols.join(" | "));
            out.push('\n');
        }
    }
    out
}

/// Formats space-padded tables (`kubectl get`, `kubectl events`, `kubectl top`)
/// by splitting on runs of two or more spaces and joining columns with ` | `.
fn compact_whitespace_table(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols = split_multi_space(trimmed);
        if !cols.is_empty() {
            out.push_str(&cols.join(" | "));
            out.push('\n');
        }
    }
    out
}

/// Splits a line on runs of 2+ ASCII spaces (or tabs), keeping single spaces inside cell values.
fn split_multi_space(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let mut cols = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\t' {
            let cell = line[start..i].trim();
            if !cell.is_empty() {
                cols.push(cell);
            }
            i += 1;
            start = i;
            continue;
        }
        if bytes[i] == b' ' && i + 1 < bytes.len() && bytes[i + 1] == b' ' {
            let cell = line[start..i].trim();
            if !cell.is_empty() {
                cols.push(cell);
            }
            while i < bytes.len() && bytes[i] == b' ' {
                i += 1;
            }
            start = i;
            continue;
        }
        i += 1;
    }
    let tail = line[start..].trim();
    if !tail.is_empty() {
        cols.push(tail);
    }
    cols
}

/// Trims RFC3339 timestamps (`YYYY-MM-DDTHH:MM:SSZ`) down to the date (`YYYY-MM-DD`)
/// so list tables stay compact without dropping any column.
fn compact_list_cell(cell: &str) -> &str {
    let b = cell.as_bytes();
    if b.len() >= 20
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && b.ends_with(b"Z")
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
    {
        return &cell[..10];
    }
    cell
}
