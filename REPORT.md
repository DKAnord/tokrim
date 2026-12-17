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

**Combined (17 targets):** Raw 2,451,208 B (~612,802 tok) → `tkr` 186,907 B (~46,727 tok) (**92.4%**) | `rtk` 2,441,707 B (~610,427 tok) (0.4%)

**Where both `rtk` and `tkr` succeeded (16 targets):** Raw 2,444,600 B (~611,150 tok) → `tkr` 181,703 B (~45,426 tok) (**92.6%**) | `rtk` 2,441,707 B (~610,427 tok) (0.1%)

---

## Per-Tool Reports

- [GitHub CLI (`gh`) Benchmark Report](./reports/gh.md) — 10 targets, **78.6%** saved
- [HTTP (`curl` & `wget`) Benchmark Report](./reports/curl_wget.md) — 7 targets, **94.2%** saved
