# Git CLI (`git`) Benchmark Report

**Generated:** 2026-12-18  
**Environment:** Linux (x86_64), `tkr 0.7.2`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `git-status` | `git status` | 747 B (~187 tok) | 307 B (58%) | 482 B (**35%**) |
| `git-log` | `git log -n 20` | 4,610 B (~1,153 tok) | 2,057 B (55%) | 2,234 B (**51%**) |
| `git-log-p` | `git log -n 5 -p` | 157,921 B (~39,481 tok) | 157,921 B (0%) | 11,120 B (**92%**) |
| `git-show` | `git show HEAD` | 12,013 B (~3,004 tok) | 11,594 B (3%) | 12,013 B (**0%**) |
| `git-diff` | `git diff HEAD~3..HEAD` | 134,968 B (~33,742 tok) | 38,864 B (71%) | 11,120 B (**91%**) |
| `git-branch` | `git branch -a` | 369 B (~93 tok) | 202 B (45%) | 347 B (**5%**) |

---

## Totals

- **All 6 targets**: Raw 310,628 B (~77,657 tok) → `tkr` 37,316 B (~9,329 tok) (**88.0%**) | `rtk` 210,945 B (~52,737 tok) (32.1%)

---

## Notes

- `git status` strips interactive `(use "git ...")` hint lines while preserving branch state and every modified/untracked file.
- `git log` condenses default multi-line commit stanzas into `<sha10> | <YYYY-MM-DD> | <author> | <subject>` while passing `--oneline` and `--format` through untouched.
- `git diff` and `git show` route to `DiffTransformer`, omitting large lockfile/generated hunks while preserving all source diffs and tiny lockfile-only commits.
