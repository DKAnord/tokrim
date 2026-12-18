# `tokrim` (`tkr`) Benchmark Report

**Generated:** 2026-12-18  
**Environment:** Linux (x86_64), `tkr 0.7.2`, `rtk 1.3.0`  
**Generator:** [`scripts/bench/run.py`](./scripts/bench/run.py) (from [`scripts/bench/targets.json`](./scripts/bench/targets.json) and [`scripts/bench/template.md`](./scripts/bench/template.md))  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Summary by Tool

| Tool | Targets | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) | Detailed Report |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `docker` | 7 | 14,728 B (~3,682 tok) | 14,247 B (3.3%) | 6,859 B (**53.4%**) | [`reports/docker.md`](./reports/docker.md) |

**Combined (7 targets):** Raw 14,728 B (~3,682 tok) → `tkr` 6,859 B (~1,715 tok) (**53.4%**) | `rtk` 14,247 B (~3,562 tok) (3.3%)

---

## Per-Tool Reports

- [Docker CLI (`docker`) Benchmark Report](./reports/docker.md) — 7 targets, **53.4%** saved
