# Kubernetes (`kubectl`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `k8s-table` | `kubectl get pods -A` | 1,070 B (~268 tok) | 10 B (99%) | 706 B (**34%**) |
| `k8s-wide` | `kubectl get pods -A -o wide` | 1,759 B (~440 tok) | 1,759 B (0%) | 1,293 B (**26%**) |
| `k8s-all` | `kubectl get all -A` | 2,407 B (~602 tok) | 2,407 B (0%) | 1,655 B (**31%**) |
| `k8s-json` | `kubectl get pods -A -o json` | 118,228 B (~29,557 tok) | 118,228 B (0%) | 18,917 B (**83%**) |
| `k8s-json` | `kubectl get deployments -A -o json` | 17,943 B (~4,486 tok) | 17,943 B (0%) | 5,477 B (**69%**) |
| `k8s-desc` | `kubectl describe node` | 5,042 B (~1,261 tok) | 5,042 B (0%) | 3,943 B (**21%**) |
| `k8s-events` | `kubectl events -A` | 11,776 B (~2,944 tok) | 11,776 B (0%) | 8,529 B (**27%**) |
| `k8s-meta` | `kubectl api-resources` | 7,554 B (~1,889 tok) | 7,554 B (0%) | 4,337 B (**42%**) |

---

## Totals

- **All 8 targets**: Raw 165,779 B (~41,445 tok) → `tkr` 44,857 B (~11,215 tok) (**72.9%**) | `rtk` 164,719 B (~41,180 tok) (0.6%)

---

## Notes

- Skipped automatically when no Kubernetes cluster is reachable.
- `-o json` uses `JsonProfile::Kubernetes` to strip `managedFields`, `last-applied-configuration`, `uid`, `resourceVersion`, and empty fields while keeping `stdout` valid JSON.
- `describe` collapses `Key:   Value` padding, omits `<none>`/`<unset>` leaf fields and `last-applied-configuration`, and compacts `Conditions:`/`Events:` tables.
- Space-padded tables (`get`, `events`, `top`, `api-resources`) collapse multi-space padding into ` | ` while keeping single spaces inside cells.
