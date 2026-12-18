# `tokrim` (`tkr`) Benchmark Report

**Generated:** 2026-12-18  
**Environment:** Linux (x86_64), `tkr 0.7.2`, `rtk 1.3.0`  
**Generator:** [`scripts/bench/run.py`](./scripts/bench/run.py) (from [`scripts/bench/targets.json`](./scripts/bench/targets.json) and [`scripts/bench/template.md`](./scripts/bench/template.md))  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Summary by Tool

| Tool | Targets | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) | Detailed Report |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `gh` | 10 | 291,981 B (~72,996 tok) | 282,486 B (3.3%) | 49,639 B (**83.0%**) | [`reports/gh.md`](./reports/gh.md) |
| `curl_wget` | 7 | 2,159,583 B (~539,896 tok) | 2,159,577 B (0.0%) | 110,388 B (**94.9%**) | [`reports/curl_wget.md`](./reports/curl_wget.md) |
| `glab` | 7 | 61,719 B (~15,430 tok) | 58,376 B (5.4%) | 35,253 B (**42.9%**) | [`reports/glab.md`](./reports/glab.md) |
| `docker` | 7 | 14,727 B (~3,682 tok) | 14,247 B (3.3%) | 6,859 B (**53.4%**) | [`reports/docker.md`](./reports/docker.md) |

**Combined (31 targets):** Raw 2,528,010 B (~632,003 tok) → `tkr` 202,139 B (~50,535 tok) (**92.0%**) | `rtk` 2,514,686 B (~628,672 tok) (0.5%)

**Where both `rtk` and `tkr` succeeded (29 targets):** Raw 2,519,127 B (~629,782 tok) → `tkr` 195,303 B (~48,826 tok) (**92.2%**) | `rtk` 2,514,686 B (~628,672 tok) (0.2%)

---

## Per-Tool Reports

- [GitHub CLI (`gh`) Benchmark Report](./reports/gh.md) — 10 targets, **83.0%** saved
- [HTTP (`curl` & `wget`) Benchmark Report](./reports/curl_wget.md) — 7 targets, **94.9%** saved
- [GitLab CLI (`glab`) Benchmark Report](./reports/glab.md) — 7 targets, **42.9%** saved
- [Docker CLI (`docker`) Benchmark Report](./reports/docker.md) — 7 targets, **53.4%** saved
