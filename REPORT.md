# `tokrim` (`tkr`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Generator:** [`scripts/bench/run.py`](./scripts/bench/run.py) (from [`scripts/bench/targets.json`](./scripts/bench/targets.json) and [`scripts/bench/template.md`](./scripts/bench/template.md))  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Summary by Tool

| Tool | Targets | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) | Detailed Report |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `gh` | 10 | 291,981 B (~72,996 tok) | 282,486 B (3.3%) | 62,479 B (**78.6%**) | [`reports/gh.md`](./reports/gh.md) |
| `curl_wget` | 7 | 2,159,227 B (~539,807 tok) | 2,159,221 B (0.0%) | 124,428 B (**94.2%**) | [`reports/curl_wget.md`](./reports/curl_wget.md) |
| `kubectl` | 5 | 133,002 B (~33,251 tok) | 132,370 B (0.5%) | 29,849 B (**77.6%**) | [`reports/kubectl.md`](./reports/kubectl.md) |
| `glab` | 4 | 32,409 B (~8,103 tok) | 29,264 B (9.7%) | 27,053 B (**16.5%**) | [`reports/glab.md`](./reports/glab.md) |

**Combined (26 targets):** Raw 2,616,619 B (~654,155 tok) → `tkr` 243,809 B (~60,953 tok) (**90.7%**) | `rtk` 2,603,341 B (~650,836 tok) (0.5%)

**Where both `rtk` and `tkr` succeeded (24 targets):** Raw 2,607,804 B (~651,951 tok) → `tkr` 236,334 B (~59,084 tok) (**90.9%**) | `rtk` 2,603,341 B (~650,836 tok) (0.2%)

---

## Per-Tool Reports

- [GitHub CLI (`gh`) Benchmark Report](./reports/gh.md) — 10 targets, **78.6%** saved
- [HTTP (`curl` & `wget`) Benchmark Report](./reports/curl_wget.md) — 7 targets, **94.2%** saved
- [Kubernetes (`kubectl`) Benchmark Report](./reports/kubectl.md) — 5 targets, **77.6%** saved
- [GitLab CLI (`glab`) Benchmark Report](./reports/glab.md) — 4 targets, **16.5%** saved
