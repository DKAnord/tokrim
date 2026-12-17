//! Compacts `kubectl describe` output while keeping resource hierarchy and events intact.
//!
//! Removes alignment padding after `Key:`, omits empty/`<none>`/`<unset>` leaf fields
//! and `kubectl.kubernetes.io/last-applied-configuration` blobs, and collapses multi-space
//! table padding in `Conditions:` and `Events:` sections into ` | `.

use crate::transformer::{
    TransformContext, TransformResult, Transformer, collapse_blank_lines, split_multi_space,
};

/// Compacts `kubectl describe` output without losing resource status or event details.
pub struct DescribeTransformer;

impl Transformer for DescribeTransformer {
    fn transform(&self, input: &[u8], _ctx: &TransformContext<'_>) -> TransformResult {
        let Ok(text) = std::str::from_utf8(input) else {
            return TransformResult {
                output: input.to_vec(),
                compacted: false,
            };
        };

        let mut out = String::with_capacity(text.len());
        for raw_line in text.lines() {
            let line_no_cr = raw_line.trim_end_matches('\r');
            if line_no_cr.trim().is_empty() {
                out.push('\n');
                continue;
            }

            let indent_len = line_no_cr.len() - line_no_cr.trim_start().len();
            let indent = &line_no_cr[..indent_len];
            let raw_body = &line_no_cr[indent_len..];
            let body = raw_body.trim_end();

            if body.starts_with("kubectl.kubernetes.io/last-applied-configuration:") {
                out.push_str(indent);
                out.push_str("kubectl.kubernetes.io/last-applied-configuration: <omitted>\n");
                continue;
            }

            // Empty leaf fields in `kubectl describe` (`IP:   `, `Container ID:  `) have spaces after `:`,
            // whereas section headers (`Containers:`, `Events:`) end directly at `:`.
            if let Some((key, val)) = split_kv_line(raw_body) {
                if val.is_empty() || is_empty_describe_value(val) {
                    continue;
                }
                out.push_str(indent);
                out.push_str(key);
                out.push_str(": ");
                out.push_str(val);
                out.push('\n');
                continue;
            }

            // Collapse multi-space column padding inside Conditions/Events rows while keeping indent.
            let collapsed = split_multi_space(body).join(" | ");
            out.push_str(indent);
            out.push_str(&collapsed);
            out.push('\n');
        }

        let final_out = collapse_blank_lines(&out);
        let compacted = final_out.len() != input.len() || final_out.as_bytes() != input;
        TransformResult {
            output: final_out.into_bytes(),
            compacted,
        }
    }
}

/// Splits `Key:     Value` (at least one space after `:`) into `("Key", "Value")` while
/// leaving section headers (`Containers:`) and URLs (`http://...`) untouched.
fn split_kv_line(raw_body: &str) -> Option<(&str, &str)> {
    let colon = raw_body.find(": ")?;
    let key = &raw_body[..colon];
    if key.is_empty() || key.contains("  ") || key.starts_with("http") {
        return None;
    }
    let rest = raw_body[colon + 1..].trim();
    Some((key, rest))
}

fn is_empty_describe_value(val: &str) -> bool {
    matches!(val, "<none>" | "<unset>" | "<nil>")
}
