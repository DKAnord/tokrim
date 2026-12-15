//! Compacts tabular `gh pr list`, `gh issue list`, and `gh run list` output.
//!
//! `gh` separates columns with tabs and padding when piped. This module trims each
//! cell and joins columns with ` | ` while keeping every column and row intact.

use crate::transformer::{TransformContext, TransformResult, Transformer};

/// Compacts tabular `gh pr list`, `gh issue list`, and `gh run list` output
/// by collapsing tab/whitespace padding into ` | `-separated rows.
pub struct ListTransformer;

impl Transformer for ListTransformer {
    fn transform(&self, input: &[u8], _ctx: &TransformContext<'_>) -> TransformResult {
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

        let compacted = out.len() != input.len() || out.as_bytes() != input;
        TransformResult {
            output: out.into_bytes(),
            compacted,
        }
    }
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
