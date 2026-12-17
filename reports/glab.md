# GitLab CLI (`glab`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `glab-mr` | `glab mr list -R gitlab-org/cli --per-page 10` | 1,337 B (~335 tok) | 926 B (30%) | 1,315 B (**1%**) |
| `glab-issue` | `glab issue list -R gitlab-org/cli --per-page 10` | 2,201 B (~551 tok) | 0 B *(exit 1)* | 2,205 B (**0%**) |
| `glab-rel` | `glab release list -R gitlab-org/cli` | 1,153 B (~289 tok) | 626 B (45%) | 764 B (**33%**) |
| `glab-api` | `glab api projects/gitlab-org%2Fcli` | 970 B (~243 tok) | 970 B (0%) | 745 B (**23%**) |
| `glab-api` | `glab api 'projects/gitlab-org%2Fcli/merge_requests?per_page=5'` | 27,712 B (~6,928 tok) | 27,712 B (0%) | 21,583 B (**22%**) |
| `glab-api` | `glab api 'projects/gitlab-org%2Fcli/issues?per_page=5'` | 22,038 B (~5,510 tok) | 22,038 B (0%) | 16,618 B (**24%**) |
| `glab-api` | `glab api 'projects/gitlab-org%2Fcli/pipelines?per_page=10'` | 3,396 B (~849 tok) | 3,396 B (0%) | 3,276 B (**3%**) |

---

## Totals

- **All 7 targets**: Raw 58,807 B (~14,702 tok) → `tkr` 46,506 B (~11,627 tok) (**20.9%**) | `rtk` 55,668 B (~13,917 tok) (5.3%)
- **Targets where both succeeded (6)**: Raw 56,606 B (~14,152 tok) → `tkr` 44,301 B (~11,076 tok) (**21.7%**) | `rtk` 55,668 B (~13,917 tok) (1.7%)

---

## Notes

- Runs against public `gitlab-org/cli` (no auth required for public read/API calls).
- `glab mr/issue/release list` deduplicates repeated `Name == Tag` / `!id` prefixes and trims `about ` age prefixes.
- `glab api` and `-F json` use `JsonProfile::GitLab` to strip `avatar_url`, `gravatar_id`, `_links`, zero `time_stats`, zero `task_completion_status`, and default false flags while compacting `description` and `body` Markdown.
