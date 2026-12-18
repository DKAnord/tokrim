# Git CLI (`git`) Benchmark Report

**Generated:** 2026-12-18  
**Environment:** Linux (x86_64), `tkr 0.9.0`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `git-status` | `git status` | 492 B (~123 tok) | 93 B (81%) | 219 B (**55%**) |
| `git-log` | `git log -n 20` | 4,576 B (~1,144 tok) | 2,027 B (55%) | 2,200 B (**51%**) |
| `git-log-p` | `git log -n 5 -p` | 97,659 B (~24,415 tok) | 97,659 B (0%) | 20,642 B (**78%**) |
| `git-show` | `git show HEAD` | 41,536 B (~10,384 tok) | 31,434 B (24%) | 20,642 B (**50%**) |
| `git-diff` | `git diff HEAD~3..HEAD` | 77,914 B (~19,479 tok) | 37,143 B (52%) | 20,642 B (**73%**) |
| `git-branch` | `git branch -a` | 403 B (~101 tok) | 202 B (49%) | 379 B (**5%**) |

---

## Totals

- **All 6 targets**: Raw 222,580 B (~55,645 tok) → `tkr` 64,724 B (~16,181 tok) (**70.9%**) | `rtk` 168,558 B (~42,140 tok) (24.3%)

---

## Notes

- `git status` strips interactive `(use "git ...")` hint lines while preserving branch state and every modified/untracked file.
- `git log` condenses default multi-line commit stanzas into `<sha10> | <YYYY-MM-DD> | <author> | <subject>` while passing `--oneline` and `--format` through untouched.
- `git diff` and `git show` route to `DiffTransformer`, omitting large lockfile/generated hunks while preserving all source diffs and tiny lockfile-only commits.
