//! Structural JSON compactor for `gh api`, `gh --json`, and HTTP JSON APIs.
//!
//! Parses JSON into `serde_json::Value`, strips empty fields (`null`, `""`, `[]`, `{}`),
//! removes GitHub hypermedia URLs when using [`JsonProfile::GitHub`], and serializes back
//! to valid compact JSON.

use serde_json::Value;

use crate::router::JsonProfile;
use crate::transformer::markdown;
use crate::transformer::{TransformContext, TransformResult, Transformer};

/// Structural JSON compactor for `gh api`, `gh --json`, and HTTP search APIs.
///
/// Prunes `null`, empty strings/arrays/objects, and (for `JsonProfile::GitHub`)
/// hypermedia `*_url` boilerplate while recursively compacting `"body"` markdown.
pub struct JsonTransformer {
    pub profile: JsonProfile,
}

impl Transformer for JsonTransformer {
    fn transform(&self, input: &[u8], _ctx: &TransformContext<'_>) -> TransformResult {
        // If upstream returned malformed JSON, pass through untouched rather than corrupting data.
        let Ok(mut val) = serde_json::from_slice::<Value>(input) else {
            return TransformResult {
                output: input.to_vec(),
                compacted: false,
            };
        };

        compact_value(&mut val, self.profile);

        let max_bytes = max_json_bytes();
        match cap_json_value(&mut val, max_bytes) {
            Ok(out) => {
                let compacted = out.len() != input.len() || out != input;
                TransformResult {
                    output: out,
                    compacted,
                }
            }
            Err(_) => TransformResult {
                output: input.to_vec(),
                compacted: false,
            },
        }
    }
}

/// Resolves the JSON output budget from `TOKRIM_MAX_BYTES` (default `32_768`).
pub fn max_json_bytes() -> usize {
    std::env::var("TOKRIM_MAX_BYTES")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(32_768)
}

/// Serializes `val` and structurally trims the largest arrays when needed so the
/// output fits within `max_bytes` while remaining valid JSON.
pub fn cap_json_value(val: &mut Value, max_bytes: usize) -> serde_json::Result<Vec<u8>> {
    let mut out = serde_json::to_vec(val)?;
    while out.len() > max_bytes {
        if !shrink_largest_array(val) {
            break;
        }
        out = serde_json::to_vec(val)?;
    }
    Ok(out)
}

/// Finds the largest multi-element array in `val` and halves its length.
fn shrink_largest_array(val: &mut Value) -> bool {
    fn find_best<'a>(v: &'a mut Value, best_len: &mut usize) -> Option<&'a mut Vec<Value>> {
        match v {
            Value::Array(arr) => {
                let mut best: Option<&mut Vec<Value>> = None;
                if arr.len() > *best_len {
                    *best_len = arr.len();
                    // Check children first only if we don't keep a reference to `arr`.
                    return Some(arr);
                }
                for item in arr.iter_mut() {
                    if let Some(cand) = find_best(item, best_len) {
                        best = Some(cand);
                    }
                }
                best
            }
            Value::Object(map) => {
                let mut best: Option<&mut Vec<Value>> = None;
                for child in map.values_mut() {
                    if let Some(cand) = find_best(child, best_len) {
                        best = Some(cand);
                    }
                }
                best
            }
            _ => None,
        }
    }

    let mut best_len = 1;
    if let Some(arr) = find_best(val, &mut best_len) {
        let keep = (arr.len() / 2).max(1);
        arr.truncate(keep);
        true
    } else {
        false
    }
}

/// Recursively cleans a JSON value in place according to `profile`.
fn compact_value(val: &mut Value, profile: JsonProfile) {
    match val {
        Value::Object(map) => {
            // Move out and rebuild in-place instead of cloning every key into a temporary Vec.
            let old = std::mem::take(map);
            for (key, mut child) in old {
                if profile == JsonProfile::GitHub && is_github_noise_key(&key) {
                    continue;
                }
                if profile == JsonProfile::GitHub
                    && key == "body"
                    && let Value::String(ref mut s) = child
                {
                    *s = markdown::compact(s);
                }
                compact_value(&mut child, profile);
                if !is_empty_value(&child) {
                    map.insert(key, child);
                }
            }
        }
        Value::Array(arr) => {
            for item in arr.iter_mut() {
                compact_value(item, profile);
            }
            arr.retain(|item| !is_empty_value(item));
        }
        Value::String(s) if profile == JsonProfile::Generic && s.contains("  ") => {
            let collapsed: Vec<&str> = s.split_whitespace().collect();
            *s = collapsed.join(" ");
        }
        _ => {}
    }
}

/// Returns true for `null`, empty arrays, empty objects, and whitespace-only strings.
fn is_empty_value(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        Value::String(s) => s.trim().is_empty(),
        _ => false,
    }
}

/// Returns true for GitHub API metadata keys (`node_id`, `avatar_url`, and secondary `*_url` fields).
fn is_github_noise_key(key: &str) -> bool {
    if matches!(key, "node_id" | "gravatar_id" | "avatar_url") {
        return true;
    }
    // GitHub REST APIs attach 30+ template URLs (`followers_url`, `statuses_url`, etc.) per object;
    // keep only the primary clickable/diff links an agent actually uses.
    if key.ends_with("_url")
        && !matches!(
            key,
            "html_url" | "diff_url" | "patch_url" | "clone_url" | "ssh_url" | "git_url"
        )
    {
        return true;
    }
    false
}
