#!/usr/bin/env python3
"""Deterministic benchmark runner and Markdown report generator for tokrim (tkr).

Reads targets from scripts/bench/targets.json, runs raw / rtk / tkr commands,
saves raw JSON results, and renders per-tool reports plus root REPORT.md.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import math
import os
import platform
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BENCH_DIR = Path(__file__).resolve().parent
TARGETS_PATH = BENCH_DIR / "targets.json"
TOOL_TEMPLATE_PATH = BENCH_DIR / "template.md"
ROOT_TEMPLATE_PATH = BENCH_DIR / "root_template.md"
DEFAULT_CACHE_PATH = Path("/tmp/tkr_bench_results.json")


def est_tokens(byte_count: int) -> int:
    return math.ceil(byte_count / 4) if byte_count > 0 else 0


def fmt_bytes_tok(byte_count: int) -> str:
    return f"{byte_count:,} B (~{est_tokens(byte_count):,} tok)"


def pct_cut(raw_b: int, new_b: int) -> int:
    if raw_b <= 0:
        return 0
    return int((raw_b - new_b) * 100 / raw_b)


def pct_cut_float(raw_b: int, new_b: int) -> str:
    if raw_b <= 0:
        return "0.0%"
    return f"{(raw_b - new_b) * 100.0 / raw_b:.1f}%"


def cmd_str(cmd: list[str]) -> str:
    return " ".join(shlex.quote(part) if " " in part or "(" in part or "?" in part else part for part in cmd)


def resolve_tkr(explicit: str | None) -> str:
    if explicit:
        return explicit
    rel = ROOT / "target" / "release" / "tkr"
    if rel.is_file() and os.access(rel, os.X_OK):
        return str(rel)
    found = shutil.which("tkr")
    if found:
        return found
    raise SystemExit("error: tkr binary not found (build target/release/tkr or pass --tkr)")


def get_version(bin_path: str) -> str:
    res = subprocess.run([bin_path, "--version"], capture_output=True, text=True, check=False)
    out = (res.stdout or res.stderr).strip()
    return out.splitlines()[0] if out else bin_path


def run_capture(cmd: list[str]) -> tuple[int, int]:
    """Runs cmd and returns (exit_code, stdout_byte_len)."""
    res = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=False)
    return res.returncode, len(res.stdout)


def check_tool_ready(tool_cfg: dict) -> tuple[bool, str]:
    req_bin = tool_cfg.get("requires_bin")
    if req_bin and not shutil.which(req_bin):
        return False, f"binary `{req_bin}` not found in PATH"
    preflight = tool_cfg.get("preflight")
    if preflight:
        res = subprocess.run(preflight, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
        if res.returncode != 0:
            return False, f"preflight failed (`{' '.join(preflight)}`)"
    return True, "ok"


def render_tool_report(tool_result: dict, template: str, env_line: str, date_str: str) -> str:
    rows = []
    for t in tool_result["targets"]:
        raw_b = t["raw_bytes"]
        tkr_b = t["tkr_bytes"]
        tkr_cell = f"{tkr_b:,} B (**{pct_cut(raw_b, tkr_b)}%**)"

        if t["rtk_bytes"] is None:
            rtk_cell = "—"
        elif t["rtk_exit"] != 0 and t["rtk_bytes"] == 0:
            rtk_cell = f"0 B *(exit {t['rtk_exit']})*"
        else:
            rtk_b = t["rtk_bytes"]
            rtk_cell = f"{rtk_b:,} B ({pct_cut(raw_b, rtk_b)}%)"

        rows.append(
            f"| `{t['category']}` | `{t['cmd_display']}` | {fmt_bytes_tok(raw_b)} | {rtk_cell} | {tkr_cell} |"
        )

    totals = compute_totals(tool_result["targets"])
    total_lines = [
        f"- **All {totals['count']} targets**: Raw {fmt_bytes_tok(totals['raw'])} → `tkr` {fmt_bytes_tok(totals['tkr'])} (**{pct_cut_float(totals['raw'], totals['tkr'])}**)"
    ]
    if totals["has_rtk"]:
        total_lines[0] += f" | `rtk` {fmt_bytes_tok(totals['rtk'])} ({pct_cut_float(totals['raw'], totals['rtk'])})"
    if totals["ok_count"] != totals["count"]:
        total_lines.append(
            f"- **Targets where both succeeded ({totals['ok_count']})**: Raw {fmt_bytes_tok(totals['ok_raw'])} → `tkr` {fmt_bytes_tok(totals['ok_tkr'])} (**{pct_cut_float(totals['ok_raw'], totals['ok_tkr'])}**) | `rtk` {fmt_bytes_tok(totals['ok_rtk'])} ({pct_cut_float(totals['ok_raw'], totals['ok_rtk'])})"
        )

    notes_md = "\n".join(f"- {n}" for n in tool_result.get("notes", [])) or "- None."

    return (
        template.replace("{{TITLE}}", tool_result["title"])
        .replace("{{DATE}}", date_str)
        .replace("{{ENV}}", env_line)
        .replace("{{TABLE_ROWS}}", "\n".join(rows))
        .replace("{{TOTALS}}", "\n".join(total_lines))
        .replace("{{NOTES}}", notes_md)
    )


def compute_totals(targets: list[dict]) -> dict:
    raw = sum(t["raw_bytes"] for t in targets)
    tkr = sum(t["tkr_bytes"] for t in targets)
    has_rtk = any(t["rtk_bytes"] is not None for t in targets)
    rtk = sum(t["rtk_bytes"] or 0 for t in targets)

    both_ok = [t for t in targets if t["rtk_bytes"] is not None and not (t["rtk_exit"] != 0 and t["rtk_bytes"] == 0)]
    return {
        "count": len(targets),
        "raw": raw,
        "tkr": tkr,
        "rtk": rtk,
        "has_rtk": has_rtk,
        "ok_count": len(both_ok),
        "ok_raw": sum(t["raw_bytes"] for t in both_ok),
        "ok_tkr": sum(t["tkr_bytes"] for t in both_ok),
        "ok_rtk": sum(t["rtk_bytes"] or 0 for t in both_ok),
    }


def render_root_report(all_results: list[dict], template: str, env_line: str, date_str: str) -> str:
    summary_rows = []
    report_links = []
    all_targets = []

    for res in all_results:
        targets = res["targets"]
        all_targets.extend(targets)
        tot = compute_totals(targets)
        rtk_col = (
            f"{tot['rtk']:,} B ({pct_cut_float(tot['raw'], tot['rtk'])})"
            if tot["has_rtk"]
            else "—"
        )
        tkr_col = f"{tot['tkr']:,} B (**{pct_cut_float(tot['raw'], tot['tkr'])}**)"
        rel_path = res["report_path"]
        summary_rows.append(
            f"| `{res['id']}` | {tot['count']} | {fmt_bytes_tok(tot['raw'])} | {rtk_col} | {tkr_col} | [`{rel_path}`](./{rel_path}) |"
        )
        report_links.append(f"- [{res['title']}](./{rel_path}) — {tot['count']} targets, **{pct_cut_float(tot['raw'], tot['tkr'])}** saved")

    overall = compute_totals(all_targets)
    overall_lines = [
        f"**Combined ({overall['count']} targets):** Raw {fmt_bytes_tok(overall['raw'])} → `tkr` {fmt_bytes_tok(overall['tkr'])} (**{pct_cut_float(overall['raw'], overall['tkr'])}**)"
    ]
    if overall["has_rtk"]:
        overall_lines[0] += f" | `rtk` {fmt_bytes_tok(overall['rtk'])} ({pct_cut_float(overall['raw'], overall['rtk'])})"
    if overall["ok_count"] != overall["count"] and overall["ok_count"] > 0:
        overall_lines.append(
            f"\n**Where both `rtk` and `tkr` succeeded ({overall['ok_count']} targets):** Raw {fmt_bytes_tok(overall['ok_raw'])} → `tkr` {fmt_bytes_tok(overall['ok_tkr'])} (**{pct_cut_float(overall['ok_raw'], overall['ok_tkr'])}**) | `rtk` {fmt_bytes_tok(overall['ok_rtk'])} ({pct_cut_float(overall['ok_raw'], overall['ok_rtk'])})"
        )

    return (
        template.replace("{{DATE}}", date_str)
        .replace("{{ENV}}", env_line)
        .replace("{{SUMMARY_ROWS}}", "\n".join(summary_rows))
        .replace("{{OVERALL_TOTAL}}", "\n".join(overall_lines))
        .replace("{{REPORT_LINKS}}", "\n".join(report_links))
    )


def main() -> int:
    parser = argparse.ArgumentParser(description="Run tokrim benchmarks and generate Markdown reports.")
    parser.add_argument("--tool", action="append", help="Tool id to run (repeatable, e.g. --tool gh)")
    parser.add_argument("--tkr", help="Path to tkr binary")
    parser.add_argument("--rtk", help="Path to rtk binary (optional)")
    parser.add_argument("--cache", default=str(DEFAULT_CACHE_PATH), help="JSON results cache path")
    parser.add_argument("--from-cache", action="store_true", help="Re-render Markdown from cached JSON without running commands")
    args = parser.parse_args()

    cache_path = Path(args.cache)
    config = json.loads(TARGETS_PATH.read_text(encoding="utf-8"))
    tool_template = TOOL_TEMPLATE_PATH.read_text(encoding="utf-8")
    root_template = ROOT_TEMPLATE_PATH.read_text(encoding="utf-8")

    if args.from_cache:
        payload = json.loads(cache_path.read_text(encoding="utf-8"))
        env_line = payload["env"]
        date_str = payload["date"]
        results = payload["results"]
    else:
        tkr_bin = resolve_tkr(args.tkr)
        rtk_bin = args.rtk or shutil.which("rtk")
        tkr_ver = get_version(tkr_bin)
        rtk_ver = get_version(rtk_bin) if rtk_bin else "not installed"
        env_line = f"{platform.system()} ({platform.machine()}), `{tkr_ver}`, `{rtk_ver}`"
        date_str = dt.date.today().isoformat()

        existing_by_id: dict[str, dict] = {}
        if cache_path.exists():
            try:
                existing_by_id = {r["id"]: r for r in json.loads(cache_path.read_text(encoding="utf-8")).get("results", [])}
            except Exception:
                existing_by_id = {}

        selected = set(args.tool or [])
        results = []

        for tool_cfg in config["tools"]:
            tid = tool_cfg["id"]
            if selected and tid not in selected:
                if tid in existing_by_id:
                    results.append(existing_by_id[tid])
                continue

            ready, reason = check_tool_ready(tool_cfg)
            if not ready:
                print(f"[skip] {tid}: {reason}", file=sys.stderr)
                if tid in existing_by_id:
                    results.append(existing_by_id[tid])
                continue

            print(f"[bench] {tid} ({len(tool_cfg['targets'])} targets)...", file=sys.stderr)
            measured = []
            for t in tool_cfg["targets"]:
                cmd = t["cmd"]
                _, raw_b = run_capture(cmd)
                _, tkr_b = run_capture([tkr_bin, *cmd])
                if rtk_bin:
                    rtk_exit, rtk_b = run_capture([rtk_bin, *cmd])
                else:
                    rtk_exit, rtk_b = 0, None
                print(
                    f"  {t['name']:<24} raw={raw_b:>8,} B  rtk={str(rtk_b) if rtk_b is not None else '-':>8}  tkr={tkr_b:>8,} B ({pct_cut(raw_b, tkr_b)}%)",
                    file=sys.stderr,
                )
                measured.append(
                    {
                        "category": t["category"],
                        "name": t["name"],
                        "cmd_display": cmd_str(cmd),
                        "raw_bytes": raw_b,
                        "rtk_bytes": rtk_b,
                        "rtk_exit": rtk_exit,
                        "tkr_bytes": tkr_b,
                    }
                )
            results.append(
                {
                    "id": tid,
                    "title": tool_cfg["title"],
                    "report_path": tool_cfg["report_path"],
                    "notes": tool_cfg.get("notes", []),
                    "targets": measured,
                }
            )

        cache_path.write_text(
            json.dumps({"date": date_str, "env": env_line, "results": results}, indent=2),
            encoding="utf-8",
        )

    for res in results:
        out_path = ROOT / res["report_path"]
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(render_tool_report(res, tool_template, env_line, date_str), encoding="utf-8")
        print(f"[wrote] {res['report_path']}")

    if not args.tool:
        (ROOT / "REPORT.md").write_text(render_root_report(results, root_template, env_line, date_str), encoding="utf-8")
        print("[wrote] REPORT.md")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
