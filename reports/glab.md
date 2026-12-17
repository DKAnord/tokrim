# GitLab CLI (`glab`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `glab-mr` | `glab mr list -R gitlab-org/cli --per-page 10` | 1,337 B (~335 tok) | 926 B (30%) | 1,395 B (**-4%**) |
| `glab-issue` | `glab issue list -R gitlab-org/cli --per-page 10` | 2,207 B (~552 tok) | 0 B *(exit 1)* | 2,271 B (**-2%**) |
| `glab-rel` | `glab release list -R gitlab-org/cli` | 1,153 B (~289 tok) | 626 B (45%) | 1,274 B (**-10%**) |
| `glab-api` | `glab api 'projects/gitlab-org%2Fcli/merge_requests?per_page=5'` | 27,712 B (~6,928 tok) | 27,712 B (0%) | 22,113 B (**20%**) |

---

## Totals

- **All 4 targets**: Raw 32,409 B (~8,103 tok) → `tkr` 27,053 B (~6,764 tok) (**16.5%**) | `rtk` 29,264 B (~7,316 tok) (9.7%)
- **Targets where both succeeded (3)**: Raw 30,202 B (~7,551 tok) → `tkr` 24,782 B (~6,196 tok) (**17.9%**) | `rtk` 29,264 B (~7,316 tok) (3.1%)

---

## Notes

- Runs against public `gitlab-org/cli` (no auth required for public read/API calls).
- `glab api` and `-F json` use `JsonProfile::GitLab` to strip `avatar_url`, `gravatar_id`, `_links`, and zero `time_stats`, while compacting `description` and `body` Markdown.
