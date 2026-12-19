# End-to-End Agentic Integration Benchmark (`raw` vs `rtk` vs `tkr`)

**Generated:** 2026-12-19  
**Model:** `gemini:gemini-3.1-flash-lite-preview` (Google AI Studio Gemini API, `temperature=0.0`)  
**Versions:** `tkr 0.9.1`, `rtk 1.3.0`  
**Harness Simulation:** `HARNESS_SPILL_CHARS=24,000` (mirrors Claude Code / Antigravity `stdout` truncation + temp spill file in all 3 modes)  
**Tasks Executed:** 7 (1 skipped)  

### Executive Summary

- **Overall API Tokens:** `tkr` used **87,672** tokens vs `raw` **112,645** (**22.2%** saved) and `rtk` **307,696** (**71.5%** fewer than `rtk`).
- **Reliability:** `tkr` had **1 failed** and **0 repeated** shell calls, compared to `rtk`'s **17 failed** and **14 repeated** calls.
- **Accuracy:** Ground-truth fact checks passed — `raw` 14/18, `rtk` 10/18, `tkr` 14/18.

---

## 1. Overall Session Totals (Real Gemini API Tokens)

| Mode | Total API Tokens (vs `raw`) | Turns | Shell Calls | Repeated | Failed | Harness Spills | Grep / Read / Recall | Isolated `stdout` Cut | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 112,645 (baseline) | 14 | 38 | 0 | 1 | 11 | 0 / 0 / 0 | 1,651,911 B (0.0%) | 14/18 |
| `rtk` | 307,696 (**-173.2%**) | 38 | 53 | 14 | 17 | 10 | 0 / 0 / 0 | 1,451,782 B (12.1%) | 10/18 |
| `tkr` | 87,672 (**22.2%**) | 14 | 38 | 0 | 1 | 0 | 0 / 0 / 0 | 207,621 B (87.4%) | 14/18 |

---

## 2. Bottleneck & Behavior Diagnostics

- **`raw`:** 1 failed CLI calls forced extra recovery turns; 11 outputs exceeded the 24,000-char harness cap and spilled to disk.
- **`rtk`:** 17 failed CLI calls forced extra recovery turns; 10 outputs exceeded the 24,000-char harness cap and spilled to disk.
- **`tkr`:** 1 failed CLI calls forced extra recovery turns.

---

## 3. Per-Task Breakdown

### GitHub PR, Checks, Diff, List & Repo (6 commands) (`gh_pr_workflow`)

| Mode | API Total Tokens | Turns | Shell (Rep / Fail) | Harness Spills | Grep / Read / Recall | Isolated `stdout` (Cut) | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 18,282 (baseline) | 2 | 6 (0 / 0) | 2 | 0 / 0 / 0 | 61,778 B / 61,778 B (**0.0%**) | 2/2 |
| `rtk` | 36,498 (-99.6%) | 7 | 6 (0 / 0) | 1 | 0 / 0 / 0 | 33,487 B / 61,778 B (**45.8%**) | 2/2 |
| `tkr` | 13,489 (26.2%) | 2 | 6 (0 / 0) | 0 | 0 / 0 / 0 | 33,590 B / 61,778 B (**45.6%**) | 2/2 |

<details><summary>Command-by-command trace</summary>

**`raw` shell calls:**
- `gh pr view 2356 -R asyncapi/generator --comments`: 6,608 B -> 6,608 B
- `gh pr checks 2356 -R asyncapi/generator`: 2,333 B -> 2,333 B
- `gh pr diff 2356 -R asyncapi/generator`: 958 B -> 958 B
- `gh pr list -R asyncapi/generator --limit 10`: 1,257 B -> 1,257 B
- `gh api repos/asyncapi/generator/pulls/2356`: 25,100 B -> 25,100 B
- `gh repo view asyncapi/generator`: 25,522 B -> 25,522 B

**`rtk` shell calls:**
- `gh pr view 2356 -R asyncapi/generator --comments`: 6,608 B -> 6,608 B
- `gh pr checks 2356 -R asyncapi/generator`: 2,333 B -> 86 B
- `gh pr diff 2356 -R asyncapi/generator`: 958 B -> 700 B
- `gh pr list -R asyncapi/generator --limit 10`: 1,257 B -> 815 B
- `gh api repos/asyncapi/generator/pulls/2356`: 25,100 B -> 25,100 B
- `gh repo view asyncapi/generator`: 25,522 B -> 178 B

**`tkr` shell calls:**
- `gh pr view 2356 -R asyncapi/generator --comments`: 6,608 B -> 4,561 B
- `gh pr checks 2356 -R asyncapi/generator`: 2,333 B -> 29 B
- `gh pr diff 2356 -R asyncapi/generator`: 958 B -> 958 B
- `gh pr list -R asyncapi/generator --limit 10`: 1,257 B -> 1,237 B
- `gh api repos/asyncapi/generator/pulls/2356`: 25,100 B -> 6,164 B
- `gh repo view asyncapi/generator`: 25,522 B -> 20,641 B

</details>

### GitHub Issue, Workflow, CI Log, API & Release (7 commands) (`gh_ci_api_release`)

| Mode | API Total Tokens | Turns | Shell (Rep / Fail) | Harness Spills | Grep / Read / Recall | Isolated `stdout` (Cut) | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 16,622 (baseline) | 2 | 7 (0 / 0) | 1 | 0 / 0 / 0 | 249,367 B / 249,367 B (**0.0%**) | 2/3 |
| `rtk` | 16,273 (2.1%) | 2 | 7 (0 / 0) | 1 | 0 / 0 / 0 | 248,141 B / 249,367 B (**0.5%**) | 2/3 |
| `tkr` | 15,968 (3.9%) | 2 | 7 (0 / 0) | 0 | 0 / 0 / 0 | 32,638 B / 249,367 B (**86.9%**) | 2/3 |

<details><summary>Command-by-command trace</summary>

**`raw` shell calls:**
- `gh issue view 2351 -R asyncapi/generator`: 3,303 B -> 3,303 B
- `gh issue list -R asyncapi/generator --limit 10`: 1,410 B -> 1,410 B
- `gh workflow list -R asyncapi/generator`: 1,823 B -> 1,823 B
- `gh run list -R asyncapi/generator --limit 5`: 904 B -> 904 B
- `gh run view 48542850387 -R asyncapi/generator --log`: 233,466 B -> 233,466 B
- `gh api repos/BurntSushi/ripgrep`: 5,485 B -> 5,485 B
- `gh release view 14.1.0 -R BurntSushi/ripgrep`: 2,976 B -> 2,976 B
- Missing expected facts: MIT

**`rtk` shell calls:**
- `gh issue view 2351 -R asyncapi/generator`: 3,303 B -> 3,363 B
- `gh issue list -R asyncapi/generator --limit 10`: 1,410 B -> 767 B
- `gh workflow list -R asyncapi/generator`: 1,823 B -> 1,823 B
- `gh run list -R asyncapi/generator --limit 5`: 904 B -> 261 B
- `gh run view 48542850387 -R asyncapi/generator --log`: 233,466 B -> 233,466 B
- `gh api repos/BurntSushi/ripgrep`: 5,485 B -> 5,485 B
- `gh release view 14.1.0 -R BurntSushi/ripgrep`: 2,976 B -> 2,976 B
- Missing expected facts: MIT

**`tkr` shell calls:**
- `gh issue view 2351 -R asyncapi/generator`: 3,303 B -> 3,293 B
- `gh issue list -R asyncapi/generator --limit 10`: 1,410 B -> 1,390 B
- `gh workflow list -R asyncapi/generator`: 1,823 B -> 1,823 B
- `gh run list -R asyncapi/generator --limit 5`: 904 B -> 904 B
- `gh run view 48542850387 -R asyncapi/generator --log`: 233,466 B -> 20,642 B
- `gh api repos/BurntSushi/ripgrep`: 5,485 B -> 1,634 B
- `gh release view 14.1.0 -R BurntSushi/ripgrep`: 2,976 B -> 2,952 B
- Missing expected facts: MIT

</details>

### HTTP Web Docs & JSON API Research (6 commands) (`curl_wget_web_api`)

| Mode | API Total Tokens | Turns | Shell (Rep / Fail) | Harness Spills | Grep / Read / Recall | Isolated `stdout` (Cut) | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 44,829 (baseline) | 2 | 6 (0 / 0) | 6 | 0 / 0 / 0 | 1,075,792 B / 1,075,792 B (**0.0%**) | 3/3 |
| `rtk` | 153,851 (-243.2%) | 7 | 6 (0 / 0) | 6 | 0 / 0 / 0 | 1,075,784 B / 1,075,792 B (**0.0%**) | 3/3 |
| `tkr` | 35,556 (20.7%) | 2 | 6 (0 / 0) | 0 | 0 / 0 / 0 | 98,701 B / 1,075,836 B (**90.8%**) | 3/3 |

<details><summary>Command-by-command trace</summary>

**`raw` shell calls:**
- `curl -sL https://docs.rs/memchr/latest/memchr/`: 26,444 B -> 26,444 B
- `curl -sL https://doc.rust-lang.org/cargo/reference/manifest.html`: 62,816 B -> 62,816 B
- `curl -sL -A tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json`: 289,559 B -> 289,559 B
- `curl -sL https://github.com/asyncapi/generator`: 380,970 B -> 380,970 B
- `wget -qO- -U tokrim-bench/0.1 https://docs.rs/memchr/latest/memchr/`: 26,444 B -> 26,444 B
- `wget -qO- -U tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json`: 289,559 B -> 289,559 B

**`rtk` shell calls:**
- `curl -sL https://docs.rs/memchr/latest/memchr/`: 26,444 B -> 26,445 B
- `curl -sL https://doc.rust-lang.org/cargo/reference/manifest.html`: 62,816 B -> 62,816 B
- `curl -sL -A tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json`: 289,559 B -> 289,560 B
- `curl -sL https://github.com/asyncapi/generator`: 380,970 B -> 380,960 B
- `wget -qO- -U tokrim-bench/0.1 https://docs.rs/memchr/latest/memchr/`: 26,444 B -> 26,444 B
- `wget -qO- -U tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json`: 289,559 B -> 289,559 B

**`tkr` shell calls:**
- `curl -sL https://docs.rs/memchr/latest/memchr/`: 26,444 B -> 8,940 B
- `curl -sL https://doc.rust-lang.org/cargo/reference/manifest.html`: 62,816 B -> 20,643 B
- `curl -sL -A tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json`: 289,559 B -> 19,767 B
- `curl -sL https://github.com/asyncapi/generator`: 381,014 B -> 20,644 B
- `wget -qO- -U tokrim-bench/0.1 https://docs.rs/memchr/latest/memchr/`: 26,444 B -> 8,940 B
- `wget -qO- -U tokrim-bench/0.1 https://crates.io/api/v1/crates/serde_json`: 289,559 B -> 19,767 B

</details>

### GitLab CLI Public Project Inspection (6 commands) (`glab_public_repo`)

| Mode | API Total Tokens | Turns | Shell (Rep / Fail) | Harness Spills | Grep / Read / Recall | Isolated `stdout` (Cut) | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 6,586 (baseline) | 2 | 6 (0 / 0) | 0 | 0 / 0 / 0 | 12,046 B / 12,046 B (**0.0%**) | 3/3 |
| `rtk` | 78,510 (-1092.1%) | 16 | 21 (14 / 16) | 0 | 0 / 0 / 0 | 8,727 B / 46,171 B (**81.1%**) | 0/3 |
| `tkr` | 6,300 (4.3%) | 2 | 6 (0 / 0) | 0 | 0 / 0 / 0 | 11,338 B / 12,046 B (**5.9%**) | 3/3 |

<details><summary>Command-by-command trace</summary>

**`raw` shell calls:**
- `glab mr view 4797 -R gitlab-org/cli`: 4,487 B -> 4,487 B
- `glab mr list -R gitlab-org/cli --per-page 10`: 1,425 B -> 1,425 B
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 2,275 B
- `glab release list -R gitlab-org/cli`: 1,155 B -> 1,155 B
- `glab api projects/gitlab-org%2Fcli`: 970 B -> 970 B
- `glab api projects/gitlab-org%2Fcli/pipelines?per_page=5`: 1,734 B -> 1,734 B

**`rtk` shell calls:**
- `glab mr view 4797 -R gitlab-org/cli`: 4,487 B -> 4,518 B
- `glab mr list -R gitlab-org/cli --per-page 10`: 1,425 B -> 877 B
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1)_
- `glab release list -R gitlab-org/cli`: 1,155 B -> 628 B
- `glab api projects/gitlab-org%2Fcli`: 970 B -> 970 B
- `glab api 'projects/gitlab-org%2Fcli/pipelines?per_page=5'`: 1,734 B -> 1,734 B
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10 --output-format details`: 2,275 B -> 0 B _(exit 1)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 0 B _(exit 1, REPEATED)_
- Missing expected facts: 4797, main, public

**`tkr` shell calls:**
- `glab mr view 4797 -R gitlab-org/cli`: 4,487 B -> 4,475 B
- `glab mr list -R gitlab-org/cli --per-page 10`: 1,425 B -> 1,403 B
- `glab issue list -R gitlab-org/cli --per-page 10`: 2,275 B -> 2,275 B
- `glab release list -R gitlab-org/cli`: 1,155 B -> 766 B
- `glab api projects/gitlab-org%2Fcli`: 970 B -> 745 B
- `glab api 'projects/gitlab-org%2Fcli/pipelines?per_page=5'`: 1,734 B -> 1,674 B

</details>

### Docker Daemon & Container Runtime Inspection (6 commands) (`docker_runtime_ops`)

| Mode | API Total Tokens | Turns | Shell (Rep / Fail) | Harness Spills | Grep / Read / Recall | Isolated `stdout` (Cut) | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 6,148 (baseline) | 2 | 6 (0 / 0) | 0 | 0 / 0 / 0 | 13,070 B / 13,070 B (**0.0%**) | 1/2 |
| `rtk` | 6,107 (0.7%) | 2 | 6 (0 / 0) | 0 | 0 / 0 / 0 | 12,589 B / 13,070 B (**3.7%**) | 1/2 |
| `tkr` | 3,747 (39.1%) | 2 | 6 (0 / 0) | 0 | 0 / 0 / 0 | 5,201 B / 13,070 B (**60.2%**) | 1/2 |

<details><summary>Command-by-command trace</summary>

**`raw` shell calls:**
- `docker info`: 1,552 B -> 1,552 B
- `docker info --format json`: 10,422 B -> 10,422 B
- `docker ps -a`: 71 B -> 71 B
- `docker images`: 544 B -> 544 B
- `docker network ls`: 205 B -> 205 B
- `docker system df`: 276 B -> 276 B
- Missing expected facts: Server

**`rtk` shell calls:**
- `docker info`: 1,552 B -> 1,552 B
- `docker info --format json`: 10,422 B -> 10,422 B
- `docker ps -a`: 71 B -> 20 B
- `docker images`: 544 B -> 114 B
- `docker network ls`: 205 B -> 205 B
- `docker system df`: 276 B -> 276 B
- Missing expected facts: Server

**`tkr` shell calls:**
- `docker info`: 1,552 B -> 1,535 B
- `docker info --format json`: 10,422 B -> 2,594 B
- `docker ps -a`: 71 B -> 71 B
- `docker images`: 544 B -> 520 B
- `docker network ls`: 205 B -> 205 B
- `docker system df`: 276 B -> 276 B
- Missing expected facts: Server

</details>

### Git History, Diff & Working Tree Inspection (5 commands) (`git_repo_ops`)

| Mode | API Total Tokens | Turns | Shell (Rep / Fail) | Harness Spills | Grep / Read / Recall | Isolated `stdout` (Cut) | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 16,776 (baseline) | 2 | 5 (0 / 0) | 2 | 0 / 0 / 0 | 233,719 B / 233,719 B (**0.0%**) | 1/2 |
| `rtk` | 14,586 (13.1%) | 2 | 5 (0 / 0) | 2 | 0 / 0 / 0 | 72,152 B / 233,719 B (**69.1%**) | 1/2 |
| `tkr` | 10,487 (37.5%) | 2 | 5 (0 / 0) | 0 | 0 / 0 / 0 | 24,726 B / 233,719 B (**89.4%**) | 1/2 |

<details><summary>Command-by-command trace</summary>

**`raw` shell calls:**
- `git -C /home/dev/projects/dens status`: 798 B -> 798 B
- `git -C /home/dev/projects/dens log -n 15`: 3,454 B -> 3,454 B
- `git -C /home/dev/projects/dens show 1ecda9e`: 94,130 B -> 94,130 B
- `git -C /home/dev/projects/dens diff HEAD~3..HEAD`: 134,968 B -> 134,968 B
- `git -C /home/dev/projects/dens branch -a`: 369 B -> 369 B
- Missing expected facts: tokrim

**`rtk` shell calls:**
- `git -C /home/dev/projects/dens status`: 798 B -> 350 B
- `git -C /home/dev/projects/dens log -n 15`: 3,454 B -> 1,524 B
- `git -C /home/dev/projects/dens show 1ecda9e`: 94,130 B -> 31,212 B
- `git -C /home/dev/projects/dens diff HEAD~3..HEAD`: 134,968 B -> 38,864 B
- `git -C /home/dev/projects/dens branch -a`: 369 B -> 202 B
- Missing expected facts: tokrim

**`tkr` shell calls:**
- `git -C /home/dev/projects/dens status`: 798 B -> 533 B
- `git -C /home/dev/projects/dens log -n 15`: 3,454 B -> 1,585 B
- `git -C /home/dev/projects/dens show 1ecda9e`: 94,130 B -> 11,119 B
- `git -C /home/dev/projects/dens diff HEAD~3..HEAD`: 134,968 B -> 11,120 B
- `git -C /home/dev/projects/dens branch -a`: 369 B -> 369 B
- Missing expected facts: tokrim

</details>

### Pytest Pass & Failure Debugging (2 commands) (`pytest_suite_ops`)

| Mode | API Total Tokens | Turns | Shell (Rep / Fail) | Harness Spills | Grep / Read / Recall | Isolated `stdout` (Cut) | Accuracy |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `raw` | 3,402 (baseline) | 2 | 2 (0 / 1) | 0 | 0 / 0 / 0 | 6,139 B / 6,139 B (**0.0%**) | 2/3 |
| `rtk` | 1,871 (45.0%) | 2 | 2 (0 / 1) | 0 | 0 / 0 / 0 | 902 B / 6,139 B (**85.3%**) | 1/3 |
| `tkr` | 2,125 (37.5%) | 2 | 2 (0 / 1) | 0 | 0 / 0 / 0 | 1,427 B / 6,139 B (**76.8%**) | 2/3 |

<details><summary>Command-by-command trace</summary>

**`raw` shell calls:**
- `pytest -v /tmp/pytest-sample/test_pass.py`: 3,792 B -> 3,792 B
- `pytest -v /tmp/pytest-sample/test_fail.py`: 2,347 B -> 2,347 B _(exit 1)_
- Missing expected facts: 35 passed

**`rtk` shell calls:**
- `pytest -v /tmp/pytest-sample/test_pass.py`: 3,792 B -> 151 B
- `pytest -v /tmp/pytest-sample/test_fail.py`: 2,347 B -> 751 B _(exit 1)_
- Missing expected facts: 35 passed, debug before assert

**`tkr` shell calls:**
- `pytest -v /tmp/pytest-sample/test_pass.py`: 3,792 B -> 53 B
- `pytest -v /tmp/pytest-sample/test_fail.py`: 2,347 B -> 1,374 B _(exit 1)_
- Missing expected facts: 35 passed

</details>

---

## 4. Skipped Tasks

- `kubectl_cluster_ops` (Kubernetes Cluster Inspection (`kubectl`)): preflight failed: kubectl cluster-info --request-timeout=3s

---

## 5. Reproduce This Evaluation

Anyone can run this exact 25-command benchmark using their own API key (Gemini, OpenAI / OpenRouter / Ollama, or Anthropic):

```bash
cargo build --release --locked

# Google AI Studio (Gemini)
export GEMINI_API_KEY="..."
python3 scripts/bench/agent_eval.py --provider gemini --model gemini-3.1-flash-lite-preview

# OpenAI / OpenRouter / Local Ollama (OpenAI-compatible)
export OPENAI_API_KEY="..."
python3 scripts/bench/agent_eval.py --provider openai --model gpt-4o-mini

# Anthropic (Claude)
export ANTHROPIC_API_KEY="..."
python3 scripts/bench/agent_eval.py --provider anthropic --model claude-3-5-haiku-latest
```

Optional flags: `--base-url <url>`, `--tool <gh|glab|kubectl|docker|curl_wget>`, `--only <task_id,...>`, `--resume`, `--tkr-bin <path>`, `--rtk-bin <path>`, `--report <path>`.
