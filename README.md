# tokrim (`tkr`)

[![CI](https://github.com/devxdh/tokrim/actions/workflows/ci.yml/badge.svg)](https://github.com/devxdh/tokrim/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/devxdh/tokrim?include_prereleases)](https://github.com/devxdh/tokrim/releases)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20macOS%20%7C%20Windows-blue)](#install)
[![Rust](https://img.shields.io/badge/rust-edition%202024-orange)](https://www.rust-lang.org/)

**`tkr` strips noise from `gh`, `curl`, and `wget` output before your AI agent reads it.**

When an agent runs `gh pr view`, `gh run view --log`, `gh api`, or `curl`, most of the output is noise: base64 images, HTML badge tables, bot footers, CI timestamps, null JSON fields, and page navbars.

`tkr` is a small Rust binary that sits in front of `gh`, `curl`, and `wget`. It cleans output locally using fixed format rules while keeping code blocks, error lines, review comments, and exit codes intact.

---

## Real-World Results

Measured on live GitHub repos and web pages (see [REPORT.md](./REPORT.md) for the full dataset and [Raw vs `rtk 1.3.0` vs `tkr 0.4.0`](./REPORT.md#1-raw-vs-rtk-130-vs-tkr-040-issue-1)):

| Command                                                              |          Raw |      `tkr` |   Saved |
| :------------------------------------------------------------------- | -----------: | ---------: | ------: |
| `curl -sL https://en.wikipedia.org/wiki/Rust_(programming_language)` | ~271,202 tok | ~4,489 tok | **98%** |
| `curl -sL https://github.com/asyncapi/generator`                     |  ~94,986 tok | ~5,415 tok | **94%** |
| `curl -sL https://crates.io/api/v1/crates/serde_json`                |  ~72,401 tok | ~8,207 tok | **88%** |
| `gh run view 48542850387 -R asyncapi/generator --log`                |  ~58,367 tok | ~8,233 tok | **85%** |
| `gh api repos/BurntSushi/ripgrep`                                    |   ~1,371 tok |   ~415 tok | **69%** |
| `curl -sL https://docs.rs/memchr/latest/memchr/`                     |   ~6,609 tok | ~2,306 tok | **65%** |
| `gh api repos/asyncapi/generator/pulls/2356`                         |   ~6,685 tok | ~2,948 tok | **55%** |

_(Plain human prose—like a normal issue description—is left untouched so real details aren't lost.)_

---

## Install

**Linux & macOS** (verifies SHA-256 checksum, installs `tkr` to `~/.local/bin`):

```bash
curl -fsSL https://raw.githubusercontent.com/devxdh/tokrim/main/install.sh | bash
```

**Windows (PowerShell)** (verifies SHA-256 checksum, installs `tkr.exe` to `%LOCALAPPDATA%\tokrim\bin`):

```powershell
irm https://raw.githubusercontent.com/devxdh/tokrim/main/install.ps1 | iex
```

**From source**:

```bash
git clone https://github.com/devxdh/tokrim.git
cd tokrim
cargo build --release
cp target/release/tkr ~/.local/bin/tkr
```

---

## Usage

Prefix `gh` or `curl` commands with `tkr`:

```bash
tkr gh pr view 2356 -R asyncapi/generator -c
tkr gh run view 48542850387 -R asyncapi/generator --log
tkr gh api repos/BurntSushi/ripgrep
tkr curl -sL https://docs.rs/memchr/latest/memchr/
python3 fetch_docs.py | tkr pipe
```

### Using with AI Agents

Run `tkr init` to automatically add `tkr` rules to any installed AI coding agent on your machine (or pass `--all` / specific flags):

```bash
tkr init                          # auto-detects installed global agents in $HOME
tkr init --agy --hook --code-mode # also install PreToolUse hook + Code Mode rules
tkr init --project                # append rules to ./AGENTS.md (Groq CLI, Aider, Cline)
tkr doctor                        # verify gh/curl/wget and active agent configs
tkr init --dry-run                # preview changes without writing
tkr init --all                    # configure all supported global agents
```

Supported global agent configs:
- **Antigravity / Gemini CLI** (`--agy`): `~/.gemini/GEMINI.md`
- **Claude Code** (`--claude`): `~/.claude/CLAUDE.md`
- **OpenAI Codex CLI** (`--codex`): `~/.codex/AGENTS.md`
- **OpenCode** (`--opencode`): `~/.config/opencode/AGENTS.md`
- **Cursor** (`--cursor`): `~/.cursor/rules/tokrim.mdc`
- **Windsurf** (`--windsurf`): `~/.codeium/windsurf/memories/global_rules.md`

For tools that use project-level instructions (such as **Groq CLI**, **Aider**, or **Cline**), add these two lines to your project's `AGENTS.md`:

```markdown
- Prefix `gh` (`pr view`, `issue view`, `run view --log*`, `api`) and `curl` commands with `tkr` to trim noise before reading output.
- If `tkr` prints `[tkr: compacted ... | raw: /path/to/file.raw]` and you need something that was trimmed, inspect that `.raw` file locally with `grep` or `head` instead of re-running the command.
```

---

## How It Works

1. **Allowlist routing**: `tkr` only cleans known-noisy commands (`gh pr/issue/run/api` and `curl`/`wget` HTML or JSON). Commands like `gh auth`, `gh pr checkout`, `--jq`, `curl -o`, `> file` redirects, and binary files pass straight through.
2. **Format cleaners**:
   - **Markdown (`gh pr/issue`)**: Keeps fenced code blocks (` ``` ` / `~~~`) as-is. Strips HTML comments, `<svg>`, `<picture>`, base64 image URIs, and badge tables, and opens `<details><summary>` blocks so hidden review comments stay visible.
   - **CI logs (`gh run view --log*`)**: Strips ANSI colors, RFC3339 timestamps, and `##[group]` markers, groups repeated `<job>\t<step>\t` prefixes under one header per step, and collapses back-to-back duplicate lines.
   - **JSON (`gh api`, `--json`, search APIs)**: Drops `null`, empty strings/arrays/objects, and noisy GitHub `*_url` fields (keeping `html_url`, `diff_url`, `patch_url`, `clone_url`, `ssh_url`, and `git_url`), and cleans `"body"` Markdown inside GitHub JSON.
   - **HTML (`curl`, `wget`)**: Pulls `<main>` or `<article>` when present, drops `<script>`, `<style>`, `<nav>`, `<footer>`, `<aside>`, and `<svg>`, and turns headings, lists, links, and `<pre><code>` blocks into Markdown.
3. **Raw file backup**: When `tkr` trims >= 1 KB from a >= 4 KB payload or caps output over 32 KB, it saves the untouched raw output to a private file (`0600`) and prints its path:
   ```text
   [tkr: compacted 228.0KB -> 32.1KB (85% saved) | raw: /run/user/1000/tokrim/gh-1796908325-a1b2c3d4.raw]
   ```
   For long CI logs, `tkr` keeps `error`, `FAIL`, and `panic` lines from the middle of the log even when capped. `.raw` files older than 24 hours are deleted automatically.
4. **Streams and exit codes**: `stdin` and `stderr` pass straight through, exit codes and signals are preserved, and `tkr gh api ...` always prints valid JSON to `stdout` (any spill path goes to `stderr`).

---

## Configuration

| Variable                   | Default                   | Purpose                                                                       |
| :------------------------- | :------------------------ | :---------------------------------------------------------------------------- |
| `TOKRIM_BYPASS`            | unset                     | Set to `1` to skip compaction and pass raw output through.                    |
| `TOKRIM_MAX_BYTES`         | `32768`                   | Maximum output size before error-focused capping + raw spill triggers.        |
| `TOKRIM_SPILL_DIR`         | `$XDG_RUNTIME_DIR/tokrim` | Directory for `.raw` recovery files (falls back to `/tmp/tokrim-<uid>`).      |
| `TOKRIM_STRIP_BOT_FOOTERS` | unset                     | Set to `1` to strip repetitive bot promo lines (CodeRabbit, Dosu, SonarQube). |

---

## Known Limits

- **JavaScript SPAs**: `curl` only fetches the initial HTML. Pages that render only in client-side JS (`<div id="root"></div>`) come back empty without a browser or API endpoint.
- **Bot CAPTCHAs**: If a site returns a bot challenge (like DuckDuckGo HTML), `tkr` prints the challenge notice as-is; use a JSON search API instead.
- **Plain-text issues**: Bug reports written in plain prose come back with ~0% cut so details stay intact.

---
