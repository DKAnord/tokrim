# HTTP (`curl` & `wget`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `curl-doc` | `curl -sL https://docs.rs/memchr/latest/memchr/` | 26,444 B (~6,611 tok) | 26,445 B (0%) | 8,940 B (**66%**) |
| `curl-doc` | `curl -sL https://doc.rust-lang.org/cargo/reference/manifest.html` | 62,816 B (~15,704 tok) | 62,816 B (0%) | 26,149 B (**58%**) |
| `curl-web` | `curl -sL https://github.com/asyncapi/generator` | 380,688 B (~95,172 tok) | 380,679 B (0%) | 22,355 B (**94%**) |
| `curl-web` | `curl -sL -A tokrim-bench/0.1 'https://en.wikipedia.org/wiki/Rust_(programming_language)'` | 1,083,717 B (~270,930 tok) | 1,083,718 B (0%) | 17,944 B (**98%**) |
| `curl-api` | `curl -sL -A tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json` | 289,559 B (~72,390 tok) | 289,560 B (0%) | 19,767 B (**93%**) |
| `wget-doc` | `wget -qO- https://docs.rs/memchr/latest/memchr/` | 26,444 B (~6,611 tok) | 26,444 B (0%) | 8,940 B (**66%**) |
| `wget-api` | `wget -qO- -U tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json` | 289,559 B (~72,390 tok) | 289,559 B (0%) | 19,767 B (**93%**) |

---

## Totals

- **All 7 targets**: Raw 2,159,227 B (~539,807 tok) → `tkr` 123,862 B (~30,966 tok) (**94.3%**) | `rtk` 2,159,221 B (~539,806 tok) (0.0%)

---

## Notes

- HTML pages isolate `<main>` / `<article>` when present, strip `<script>`/`<style>`/`<nav>`/`<footer>`/`<aside>`/`<svg>`, and convert headings, lists, links, tables, and `<pre><code class="language-...">` blocks to Markdown.
- `crates.io` JSON (`~290 KB`) exceeds the `32 KB` default budget after pruning empty fields, so `tkr` structurally trims the `versions` array (`_tkr_truncated: true`), keeps `stdout` valid JSON, and writes the full raw JSON to a `.raw` file on disk.
