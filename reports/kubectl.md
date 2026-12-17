# Kubernetes (`kubectl`) Benchmark Report

**Generated:** 2026-12-17  
**Environment:** Linux (x86_64), `tkr 0.6.0`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `k8s-table` | `kubectl get pods -A` | 1,170 B (~293 tok) | 199 B (82%) | 736 B (**37%**) |
| `k8s-json` | `kubectl get pods -A -o json` | 115,851 B (~28,963 tok) | 115,851 B (0%) | 18,399 B (**84%**) |
| `k8s-logs` | `kubectl -n kube-system logs -l k8s-app=kube-dns --tail=100` | 0 B (~0 tok) | 339 B (0%) | 53 B (**0%**) |
| `k8s-events` | `kubectl events -A` | 8,427 B (~2,107 tok) | 8,427 B (0%) | 6,324 B (**24%**) |
| `k8s-meta` | `kubectl api-resources` | 7,554 B (~1,889 tok) | 7,554 B (0%) | 4,337 B (**42%**) |

---

## Totals

- **All 5 targets**: Raw 133,002 B (~33,251 tok) → `tkr` 29,849 B (~7,463 tok) (**77.6%**) | `rtk` 132,370 B (~33,093 tok) (0.5%)

---

## Notes

- Skipped automatically when no Kubernetes cluster is reachable.
- `-o json` uses `JsonProfile::Kubernetes` to strip `managedFields`, `last-applied-configuration`, `uid`, `resourceVersion`, and empty fields while keeping `stdout` valid JSON.
- Space-padded tables (`get`, `events`, `top`) collapse multi-space padding into ` | ` while keeping single spaces inside cells.
