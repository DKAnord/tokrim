# `tokrim` (`tkr`) Benchmark Report

**Generated:** 2026-12-18  
**Environment:** Linux (x86_64), `tkr 0.9.0`, `rtk 1.3.0`  
**Generator:** [`scripts/bench/run.py`](./scripts/bench/run.py) (from [`scripts/bench/targets.json`](./scripts/bench/targets.json) and [`scripts/bench/template.md`](./scripts/bench/template.md))  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Summary by Tool

| Tool | Targets | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) | Detailed Report |
| :--- | ---: | ---: | ---: | ---: | :--- |
| `gh` | 10 | 291,981 B (~72,996 tok) | 282,486 B (3.3%) | 49,639 B (**83.0%**) | [`reports/gh.md`](./reports/gh.md) |
| `curl_wget` | 7 | 2,159,618 B (~539,905 tok) | 2,159,612 B (0.0%) | 110,388 B (**94.9%**) | [`reports/curl_wget.md`](./reports/curl_wget.md) |
| `glab` | 7 | 61,643 B (~15,411 tok) | 58,303 B (5.4%) | 35,158 B (**43.0%**) | [`reports/glab.md`](./reports/glab.md) |
| `docker` | 7 | 14,728 B (~3,682 tok) | 14,247 B (3.3%) | 6,859 B (**53.4%**) | [`reports/docker.md`](./reports/docker.md) |
| `git` | 6 | 222,580 B (~55,645 tok) | 168,558 B (24.3%) | 64,724 B (**70.9%**) | [`reports/git.md`](./reports/git.md) |

**Combined (37 targets):** Raw 2,750,550 B (~687,638 tok) → `tkr` 266,768 B (~66,692 tok) (**90.3%**) | `rtk` 2,683,206 B (~670,802 tok) (2.4%)

**Where both `rtk` and `tkr` succeeded (35 targets):** Raw 2,741,670 B (~685,418 tok) → `tkr` 259,935 B (~64,984 tok) (**90.5%**) | `rtk` 2,683,206 B (~670,802 tok) (2.1%)

---

## Per-Tool Reports

- [GitHub CLI (`gh`) Benchmark Report](./reports/gh.md) — 10 targets, **83.0%** saved
- [HTTP (`curl` & `wget`) Benchmark Report](./reports/curl_wget.md) — 7 targets, **94.9%** saved
- [GitLab CLI (`glab`) Benchmark Report](./reports/glab.md) — 7 targets, **43.0%** saved
- [Docker CLI (`docker`) Benchmark Report](./reports/docker.md) — 7 targets, **53.4%** saved
- [Git CLI (`git`) Benchmark Report](./reports/git.md) — 6 targets, **70.9%** saved
