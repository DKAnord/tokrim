# Pytest (`pytest`) Benchmark Report

**Generated:** 2026-12-19  
**Environment:** Linux (x86_64), `tkr 0.9.1`, `rtk 1.3.0`  
**Token estimate:** `~4 bytes/token` (`ceil(bytes / 4)`). Every run is piped (`| cat`) to match how AI agents capture `stdout`.

---

## Results

| Category | Command | Raw (Est. Tok) | `rtk` (Cut) | `tkr` (Cut) |
| :--- | :--- | ---: | ---: | ---: |
| `pytest-pass` | `pytest -v /tmp/pytest-sample/test_pass.py` | 3,736 B (~934 tok) | 164 B (95%) | 53 B (**98%**) |
| `pytest-pass` | `pytest /tmp/pytest-sample/test_pass.py` | 860 B (~215 tok) | 164 B (80%) | 53 B (**93%**) |
| `pytest-fail` | `pytest -v /tmp/pytest-sample/test_fail.py` | 2,367 B (~592 tok) | 757 B (68%) | 1,380 B (**41%**) |
| `pytest-fail` | `pytest --tb=short /tmp/pytest-sample/test_fail.py` | 1,801 B (~451 tok) | 757 B (57%) | 1,072 B (**40%**) |

---

## Totals

- **All 4 targets**: Raw 8,764 B (~2,191 tok) → `tkr` 2,558 B (~640 tok) (**70.8%**) | `rtk` 1,842 B (~461 tok) (79.0%)

---

## Notes

- Runs against `/tmp/pytest-sample` when present (or any `pytest` suite on `PATH`).
- Passing runs collapse session banners, progress dots, verbose `PASSED`/`SKIPPED`/`XFAIL` lines, and warning spam into a single summary line.
- Failing runs preserve 100% of `ERRORS`, `FAILURES`, source context, `E` assertion diffs, and `Captured stdout/stderr call` so agents never need to re-run `pytest`.
