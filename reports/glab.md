# GitLab CLI (`glab`) Benchmark Report

**Generated:** 2026-12-18  
**Environment:** Linux (x86_64), `tkr 0.7.2`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `glab-mr` | `glab mr list -R gitlab-org/cli --per-page 10` | 1,416 B (~354 tok) | 875 B (38%) | 1,394 B (**1%**) |
| `glab-issue` | `glab issue list -R gitlab-org/cli --per-page 10` | 2,275 B (~569 tok) | 0 B *(exit 1)* | 2,275 B (**0%**) |
| `glab-rel` | `glab release list -R gitlab-org/cli` | 1,155 B (~289 tok) | 628 B (45%) | 766 B (**33%**) |
| `glab-api` | `glab api projects/gitlab-org%2Fcli` | 970 B (~243 tok) | 970 B (0%) | 745 B (**23%**) |
| `glab-api` | `glab api 'projects/gitlab-org%2Fcli/merge_requests?per_page=5'` | 28,651 B (~7,163 tok) | 28,651 B (0%) | 8,996 B (**68%**) |
| `glab-api` | `glab api 'projects/gitlab-org%2Fcli/issues?per_page=5'` | 23,815 B (~5,954 tok) | 23,815 B (0%) | 17,760 B (**25%**) |
| `glab-api` | `glab api 'projects/gitlab-org%2Fcli/pipelines?per_page=10'` | 3,437 B (~860 tok) | 3,437 B (0%) | 3,317 B (**3%**) |

---

## Totals

- **All 7 targets**: Raw 61,719 B (~15,430 tok) → `tkr` 35,253 B (~8,814 tok) (**42.9%**) | `rtk` 58,376 B (~14,594 tok) (5.4%)
- **Targets where both succeeded (6)**: Raw 59,444 B (~14,861 tok) → `tkr` 32,978 B (~8,245 tok) (**44.5%**) | `rtk` 58,376 B (~14,594 tok) (1.8%)

---

## Notes

- Runs against public `gitlab-org/cli` (no auth required for public read/API calls).
- `glab mr/issue/release list` deduplicates repeated `Name == Tag` / `!id` prefixes and trims `about ` age prefixes.
- `glab api` and `-F json` use `JsonProfile::GitLab` to strip `avatar_url`, `gravatar_id`, `_links`, zero `time_stats`, zero `task_completion_status`, and default false flags while compacting `description` and `body` Markdown.
