# GitHub CLI (`gh`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `gh-pr` | `gh pr view 2356 -R asyncapi/generator -c` | 6,608 B (~1,652 tok) | 0 B *(exit 1)* | 5,204 B (**21%**) |
| `gh-pr` | `gh pr view 2356 -R asyncapi/generator --json title,body,comments` | 10,495 B (~2,624 tok) | 10,495 B (0%) | 8,694 B (**17%**) |
| `gh-issue` | `gh issue view 2351 -R asyncapi/generator` | 3,303 B (~826 tok) | 3,363 B (-1%) | 3,293 B (**0%**) |
| `gh-api` | `gh api repos/asyncapi/generator/pulls/2356` | 25,100 B (~6,275 tok) | 25,100 B (0%) | 6,164 B (**75%**) |
| `gh-api` | `gh api repos/BurntSushi/ripgrep` | 5,485 B (~1,372 tok) | 5,485 B (0%) | 1,634 B (**70%**) |
| `gh-diff` | `gh pr diff 2356 -R asyncapi/generator` | 958 B (~240 tok) | 700 B (26%) | 108 B (**88%**) |
| `gh-list` | `gh pr list -R asyncapi/generator --limit 10` | 1,257 B (~315 tok) | 815 B (35%) | 1,237 B (**1%**) |
| `gh-checks` | `gh pr checks 2356 -R asyncapi/generator` | 2,333 B (~584 tok) | 86 B (96%) | 29 B (**98%**) |
| `gh-rel` | `gh release view 14.1.0 -R BurntSushi/ripgrep` | 2,976 B (~744 tok) | 2,976 B (0%) | 2,952 B (**0%**) |
| `gh-ci` | `gh run view 48542850387 -R asyncapi/generator --log` | 233,466 B (~58,367 tok) | 233,466 B (0%) | 32,930 B (**85%**) |

---

## Totals

- **All 10 targets**: Raw 291,981 B (~72,996 tok) → `tkr` 62,245 B (~15,562 tok) (**78.7%**) | `rtk` 282,486 B (~70,622 tok) (3.3%)
- **Targets where both succeeded (9)**: Raw 285,373 B (~71,344 tok) → `tkr` 57,041 B (~14,261 tok) (**80.0%**) | `rtk` 282,486 B (~70,622 tok) (1.0%)

---

## Notes

- `rtk 1.3.0` injects `--json` internally on `gh pr view`, causing `gh pr view -c` to exit 1 (`specify only one of --comments or --json`) and emit `0 B` on `stdout`. `tkr` passes `-c` through and strips bot noise.
- `gh pr list` keeps every column (including branch names) and shortens RFC3339 timestamps to `YYYY-MM-DD`.
- `gh pr checks` summarizes passing and skipped checks into counts while preserving failing, pending, or cancelled rows with their Actions job URLs.
- `gh pr diff` replaces lockfile and generated-bundle hunks with one-line summaries while keeping source diffs intact.
