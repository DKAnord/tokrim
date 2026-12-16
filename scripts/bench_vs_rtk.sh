#!/usr/bin/env bash
set -u
TKR="${TKR:-./target/release/tkr}"
RTK="${RTK:-$(command -v rtk)}"
OUT_DIR="${OUT_DIR:-/tmp/tkr_bench_out}"
mkdir -p "$OUT_DIR"

echo "rtk: $($RTK --version)"
echo "tkr: $($TKR --version)"
echo "---"

bench() {
  local name="$1"
  shift
  local raw_f="$OUT_DIR/${name}.raw"
  local rtk_f="$OUT_DIR/${name}.rtk"
  local tkr_f="$OUT_DIR/${name}.tkr"

  "$@" > "$raw_f" 2>/dev/null || true
  "$RTK" "$@" 2>/dev/null | cat > "$rtk_f" || true
  "$TKR" "$@" 2>/dev/null | cat > "$tkr_f" || true

  local raw_b rtk_b tkr_b rtk_pct tkr_pct
  raw_b=$(wc -c < "$raw_f")
  rtk_b=$(wc -c < "$rtk_f")
  tkr_b=$(wc -c < "$tkr_f")

  if [ "$raw_b" -gt 0 ]; then
    rtk_pct=$(( (raw_b - rtk_b) * 100 / raw_b ))
    tkr_pct=$(( (raw_b - tkr_b) * 100 / raw_b ))
  else
    rtk_pct=0
    tkr_pct=0
  fi

  printf "%-26s | raw: %7d B | rtk: %7d B (%3d%%) | tkr: %7d B (%3d%%)\n" \
    "$name" "$raw_b" "$rtk_b" "$rtk_pct" "$tkr_b" "$tkr_pct"
}

bench "gh_pr_view_comments"    gh pr view 2356 -R asyncapi/generator -c
bench "gh_pr_view_json"        gh pr view 2356 -R asyncapi/generator --json title,body,comments
bench "gh_issue_view"          gh issue view 2351 -R asyncapi/generator
bench "gh_api_pr"              gh api repos/asyncapi/generator/pulls/2356
bench "gh_api_repo"            gh api repos/BurntSushi/ripgrep
bench "gh_pr_diff"             gh pr diff 2356 -R asyncapi/generator
bench "gh_pr_list"             gh pr list -R asyncapi/generator --limit 10
bench "gh_pr_checks"           gh pr checks 2356 -R asyncapi/generator
bench "gh_release_view"        gh release view 14.1.0 -R BurntSushi/ripgrep
bench "gh_run_view_log"        gh run view 48542850387 -R asyncapi/generator --log
bench "curl_docs_rs"           curl -sL https://docs.rs/memchr/latest/memchr/
bench "curl_cargo_docs"        curl -sL https://doc.rust-lang.org/cargo/reference/manifest.html
bench "curl_github_html"       curl -sL https://github.com/asyncapi/generator
bench "curl_wikipedia_rust"    curl -sL -A "tokrim-bench/0.1" "https://en.wikipedia.org/wiki/Rust_(programming_language)"
bench "curl_crates_io_json"    curl -sL -A "tokrim-bench/0.1" https://crates.io/api/v1/crates/serde_json
bench "wget_docs_rs"           wget -qO- https://docs.rs/memchr/latest/memchr/
bench "wget_crates_io_json"    wget -qO- -U "tokrim-bench/0.1" https://crates.io/api/v1/crates/serde_json
