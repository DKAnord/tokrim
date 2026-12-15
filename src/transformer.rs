//! Format-specific output cleaners used by `tkr` after routing.
//!
//! Each submodule implements [`Transformer`] for one output kind:
//! - [`markdown`] cleans GitHub PR, issue, and comment Markdown.
//! - [`logs`] cleans GitHub Actions / CI logs.
//! - [`json`] prunes empty fields and GitHub API boilerplate from JSON.
//! - [`html`] converts web pages into clean Markdown.
//! - [`diff`] replaces lockfile hunks in `gh pr diff` with one-line summaries.
//! - [`list`] turns tab-padded `gh pr/issue/run list` tables into ` | `-separated rows.

pub mod diff;
pub mod html;
pub mod json;
pub mod list;
pub mod logs;
pub mod markdown;

/// Contextual metadata passed to every transformer.
#[derive(Debug, Clone, Copy)]
pub struct TransformContext<'a> {
    /// Name of the wrapped tool (`"gh"`, `"curl"`, `"wget"`, or `"pipe"`).
    pub tool: &'a str,
    /// Arguments passed to the wrapped tool after the tool name.
    pub args: &'a [String],
}

/// Output produced by a transformer pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformResult {
    /// Cleaned bytes ready to send to `stdout` or pass to `spill`.
    pub output: Vec<u8>,
    /// True when the transformer actively rewrote or compacted the input.
    pub compacted: bool,
}

/// Rule-based output compactor that runs locally using fixed format rules.
pub trait Transformer {
    /// Transforms `input` bytes using `ctx` metadata and returns the cleaned output.
    fn transform(&self, input: &[u8], ctx: &TransformContext<'_>) -> TransformResult;
}

/// Collapses runs of multiple blank lines into at most one blank line and trims trailing spaces.
pub(crate) fn collapse_blank_lines(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut blank_run = 0usize;
    for line in input.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            blank_run += 1;
            if blank_run <= 1 && !out.is_empty() {
                out.push('\n');
            }
        } else {
            blank_run = 0;
            out.push_str(trimmed);
            out.push('\n');
        }
    }
    if out.is_empty() {
        String::new()
    } else {
        out.trim_end().to_string() + "\n"
    }
}
