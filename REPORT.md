# `tokrim` (`tkr`) Benchmark Report

**Environment**: Linux, `tkr 0.4.0` (`opt-level=3`, `lto="fat"`), `rtk 1.3.0`, live `gh` CLI and `curl`.
**Token estimate**: `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## 1. Raw vs `rtk 1.3.0` vs `tkr 0.4.0` (Issue #1)

Script: [`scripts/bench_vs_rtk.sh`](./scripts/bench_vs_rtk.sh)

| Category   | Command                                                                                      |         Raw | `rtk 1.3.0` (Cut) |   `tkr 0.4.0` (Cut) |
| :--------- | :------------------------------------------------------------------------------------------- | ----------: | ----------------: | ------------------: |
| `gh-pr`    | `gh pr view 2356 -R asyncapi/generator -c`                                                   |     6,608 B |    0 B *(error)*¹ |   5,204 B (**21%**) |
| `gh-pr`    | `gh pr view 2356 -R asyncapi/generator --json title,body,comments`                           |    10,495 B |     10,495 B (0%) |   8,696 B (**17%**) |
| `gh-issue` | `gh issue view 2351 -R asyncapi/generator`                                                   |     3,303 B |     3,363 B (-1%) |    3,293 B (**0%**) |
| `gh-api`   | `gh api repos/asyncapi/generator/pulls/2356`                                                 |    25,100 B |     25,100 B (0%) |  10,217 B (**59%**) |
| `gh-api`   | `gh api repos/BurntSushi/ripgrep`                                                            |     5,483 B |      5,483 B (0%) |   1,658 B (**69%**) |
| `gh-diff`  | `gh pr diff 2356 -R asyncapi/generator`                                                      |       958 B |       700 B (26%) |    108 B (**88%**)² |
| `gh-list`  | `gh pr list -R asyncapi/generator --limit 7`                                                 |       836 B |  560 B (**33%**)³ |        892 B (-6%)³ |
| `gh-ci`    | `gh run view 48542850387 -R asyncapi/generator --log`                                        |   233,466 B |    233,466 B (0%) |  32,930 B (**85%**) |
| `curl-doc` | `curl -sL https://docs.rs/memchr/latest/memchr/`                                             |    26,444 B |     26,445 B (0%) |   9,223 B (**65%**) |
| `curl-doc` | `curl -sL https://doc.rust-lang.org/cargo/reference/manifest.html`                           |    62,816 B |     62,816 B (0%) |  26,049 B (**58%**) |
| `curl-web` | `curl -sL https://github.com/asyncapi/generator`                                             |   380,362 B |    380,353 B (0%) |  21,658 B (**94%**) |
| `curl-web` | `curl -sL -A "tokrim-bench/0.1" "https://en.wikipedia.org/wiki/Rust_(programming_language)"` | 1,085,012 B |  1,085,013 B (0%) |  17,954 B (**98%**) |
| `curl-api` | `curl -sL -A "tokrim-bench/0.1" https://crates.io/api/v1/crates/serde_json`                  |   289,559 B |    289,560 B (0%) | 32,827 B (**88%**)⁴ |

### Totals

- **`gh` (7 targets where both worked)**: Raw `279,641 B` → `rtk` `279,167 B` (**0.2%**) | `tkr` `57,794 B` (**79.3%**)
  - All 8 `gh` targets (counting the `rtk` error as `0 B`): Raw `286,249 B` → `rtk` `279,167 B` (**2.5%**) | `tkr` `62,998 B` (**78.0%**)
- **`curl` (5 targets)**: Raw `1,844,193 B` → `rtk` `1,844,187 B` (**0.0%**) | `tkr` `107,711 B` (**94.2%**)
- **Combined (12 targets where both worked)**: Raw `2,123,834 B` (~530,959 tok) → `rtk` `2,123,354 B` (~530,839 tok, **0.0%**) | `tkr` `165,505 B` (~41,377 tok, **92.2%**)
  - All 13 targets: Raw `2,130,442 B` → `rtk` `2,123,354 B` (**0.3%**) | `tkr` `170,709 B` (**92.0%**)

### Notes on the runs

1. **¹ `rtk` failed on `gh pr view -c`**: `rtk 1.3.0` adds `--json` internally on `gh pr view`, so passing `-c` makes `gh` exit `1` (`specify only one of --comments or --json`) with `0 B` on `stdout`. `tkr` passes `-c` through and strips bot comments (`21%` cut).
2. **² `gh pr diff` lockfile**: PR #2356 only touched `package-lock.json`. `tkr` replaced the lockfile hunk with a one-line summary (`108 B`), while `rtk` kept the diff lines (`700 B`).
3. **³ `rtk` beat `tkr` on `gh pr list`**: `rtk` prints `[open] #2350 <short title> (author)` (`560 B`, **33%** cut), dropping branch names and timestamps. `tkr` keeps every column and turns tabs into `" | "`, which adds a few bytes (`892 B`, **-6%**).
4. **⁴ `curl` JSON over 32 KB**: `gh api` and `gh pr view --json` outputs under 32 KB stayed valid JSON under `tkr`. `curl https://crates.io/api/v1/crates/serde_json` stayed above 32 KB even after JSON cleanup (`32,827 B`), so `tkr`'s head/tail cap cut the middle of the JSON on `stdout`. The full raw JSON is saved in the `.raw` spill file.
5. **Different scopes**: `rtk` handles many dev tools (`git`, `cargo`, `pytest`, `npm`) and passed `gh api`, `gh run view --log`, and these `curl` commands through untouched. `tkr` only targets `gh`, `curl`, and `wget`, so many people run both together.

---

## 2. Full 15-Target `tkr` Dataset

| Category | Source / Command | Raw Size (Est. Tokens) | `tkr` Size (Est. Tokens) | Cut | Total Time (incl. network) |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `gh-pr` | `gh pr view 2356 -R asyncapi/generator -c` | 6,536 B (~1,634 tok) | 5,132 B (~1,283 tok) | **21%** | 1,662 ms |
| `gh-pr` | `gh pr view 2356 -R asyncapi/generator --json title,body,comments` | 12,167 B (~3,042 tok) | 10,320 B (~2,580 tok) | **15%** | 922 ms |
| `gh-pr` | `gh pr view 15307 -R cli/cli -c` *(0 comments)* | 0 B (~0 tok) | 1 B (~1 tok) | 0% | 1,331 ms |
| `gh-issue` | `gh issue view 2351 -R asyncapi/generator` | 3,303 B (~826 tok) | 3,293 B (~824 tok) | **0%** | 1,042 ms |
| `gh-api` | `gh api repos/asyncapi/generator/pulls/2356` | 26,739 B (~6,685 tok) | 11,792 B (~2,948 tok) | **55%** | 935 ms |
| `gh-api` | `gh api "repos/cli/cli/issues?per_page=5"` | 34,069 B (~8,518 tok) | 20,360 B (~5,090 tok) | **40%** | 821 ms |
| `gh-api` | `gh api repos/BurntSushi/ripgrep` | 5,483 B (~1,371 tok) | 1,658 B (~415 tok) | **69%** | 718 ms |
| `gh-ci` | `gh run view 48542850387 -R asyncapi/generator --log` | 233,466 B (~58,367 tok) | 32,930 B (~8,233 tok) | **85%** | 1,940 ms |
| `gh-ci` | `gh run view 48551266804 -R astral-sh/uv --log-failed` *(no failed step logs)* | 0 B (~0 tok) | 0 B (~0 tok) | 0% | 11,878 ms |
| `curl-doc` | `curl -sL https://docs.rs/memchr/latest/memchr/` | 26,433 B (~6,609 tok) | 9,223 B (~2,306 tok) | **65%** | 101 ms |
| `curl-doc` | `curl -sL https://doc.rust-lang.org/cargo/reference/manifest.html` | 62,816 B (~15,704 tok) | 26,049 B (~6,513 tok) | **58%** | 110 ms |
| `curl-web` | `curl -sL https://github.com/asyncapi/generator` | 379,943 B (~94,986 tok) | 21,658 B (~5,415 tok) | **94%** | 314 ms |
| `curl-web` | `curl -sL -A "tokrim-bench/0.1" "https://en.wikipedia.org/wiki/Rust_(programming_language)"` | 1,084,808 B (~271,202 tok) | 17,954 B (~4,489 tok) | **98%** | 749 ms |
| `curl-api` | `curl -sL -A "tokrim-bench/0.1" https://crates.io/api/v1/crates/serde_json` | 289,604 B (~72,401 tok) | 32,827 B (~8,207 tok) | **88%** | 461 ms |
| `curl-sch` | `curl -sL -A "Mozilla/5.0" "https://html.duckduckgo.com/html/?q=rust+memchr"` | 15,116 B (~3,779 tok) | 390 B (~98 tok) | **97%** | 162 ms |

- **GitHub CLI (`gh`, 7 non-empty runs)**: `321,763 B` (~80,443 tok) → `85,485 B` (~21,373 tok) = **73.4% cut** (-59,070 tokens).
- **HTTPS (`curl`, 6 non-empty runs)**: `1,858,720 B` (~464,681 tok) → `108,101 B` (~27,028 tok) = **94.2% cut** (-437,653 tokens).
- **Combined (13 non-empty runs)**: `2,180,483 B` (~545,121 tok) → `193,586 B` (~48,397 tok) = **91.1% cut** (~496,724 tokens saved).

Notes:
- Plain issue text (`asyncapi_issue_2351`) is left untouched so bug reports stay intact.
- Runs that dropped >1 KB on a >=4 KB payload or hit the 32 KB cap wrote the raw output to `/run/user/<uid>/tokrim/*.raw` (`0600`) and printed a one-line recovery path.
- `gh pr view 15307 -c` returned `0 B` upstream and `tkr` printed `1 B` (`\n`).
