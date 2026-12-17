# `tokrim` (`tkr`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Generator:** [`scripts/bench/run.py`](./scripts/bench/run.py) (from [`scripts/bench/targets.json`](./scripts/bench/targets.json) and [`scripts/bench/template.md`](./scripts/bench/template.md))  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Summary by Tool

| Tool | Targets | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) | Detailed Report |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `gh` | 10 | 291,981 B (~72,996 tok) | 282,486 B (3.3%) | 62,245 B (**78.7%**) | [`reports/gh.md`](./reports/gh.md) |
| `curl_wget` | 7 | 2,159,227 B (~539,807 tok) | 2,159,221 B (0.0%) | 123,862 B (**94.3%**) | [`reports/curl_wget.md`](./reports/curl_wget.md) |
| `kubectl` | 8 | 165,779 B (~41,445 tok) | 164,719 B (0.6%) | 44,857 B (**72.9%**) | [`reports/kubectl.md`](./reports/kubectl.md) |
| `glab` | 7 | 58,807 B (~14,702 tok) | 55,668 B (5.3%) | 46,506 B (**20.9%**) | [`reports/glab.md`](./reports/glab.md) |

**Combined (32 targets):** Raw 2,675,794 B (~668,949 tok) → `tkr` 277,470 B (~69,368 tok) (**89.6%**) | `rtk` 2,662,094 B (~665,524 tok) (0.5%)

**Where both `rtk` and `tkr` succeeded (30 targets):** Raw 2,666,985 B (~666,747 tok) → `tkr` 270,061 B (~67,516 tok) (**89.9%**) | `rtk` 2,662,094 B (~665,524 tok) (0.2%)

---

## Per-Tool Reports

- [GitHub CLI (`gh`) Benchmark Report](./reports/gh.md) — 10 targets, **78.7%** saved
- [HTTP (`curl` & `wget`) Benchmark Report](./reports/curl_wget.md) — 7 targets, **94.3%** saved
- [Kubernetes (`kubectl`) Benchmark Report](./reports/kubectl.md) — 8 targets, **72.9%** saved
- [GitLab CLI (`glab`) Benchmark Report](./reports/glab.md) — 7 targets, **20.9%** saved
