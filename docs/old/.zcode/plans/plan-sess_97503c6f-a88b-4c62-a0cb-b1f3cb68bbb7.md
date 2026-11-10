# Install REA and connect it to this agent (ZCode)

## Context

REA ("Reverse Engineer Anything", npm `rea-agents` v6.7.0, [morluto/rea](https://github.com/morluto/rea), MIT, provenance-attested) is a CLI + local MCP server for reverse-engineering binaries/Electron/JS apps. It officially supports **ZCode** as a client (since 6.5.0): setup registers the `rea` MCP server in `~/.agents/mcp.json` (ZCode's user-scope MCP fallback — currently absent on this machine, so a clean slate with no risk of clobbering) and installs the bundled `reverse-engineer-anything` skill into `~/.agents/skills/`. User chose **global install** so the registration is durable and `rea update`/`rea uninstall` work.

All writes go to user home config — **the war3rs repo is untouched**. Other agent clients (codex/claude/cursor) are left alone (`--client zcode` scope only).

## Steps

1. **Pre-flight** (run from `~`, outside the repo per REA docs):
   - `node -v` → expect v22.20.0 (satisfies engines `^22.19.0`).
   - Registry is `registry.npmmirror.com`; if 6.7.0 is missing there, retry with `--registry https://registry.npmjs.org` for this install only.

2. **Install**: `npm install --global rea-agents` → `rea` command on PATH (`D:\nvm\nodejs`). If the optional `frida` native dep fails/hangs, retry with `--ignore-scripts` (matches REA's own updater behavior; frida only powers dynamic instrumentation, not MCP).

3. **Preview plan** (REA's own approval gate): `rea setup --client zcode --dry-run --json` — read-only, shows the exact paths/changes. I'll show you this output before applying.

4. **Apply**: `rea setup --client zcode --yes --skill --json` (shell here is non-TTY so setup can't prompt; `--yes` + explicit client scope is the documented non-interactive pattern. No `--install-hopper` — Hopper doesn't exist on Windows; no Ghidra configured since none is installed). Expected writes:
   - `C:\Users\Administrator\.agents\mcp.json` — `mcpServers.rea` entry: `command` = absolute `node.exe`, `args` = [absolute `...\node_modules\rea-agents\scripts\rea.mjs`, `"mcp"`]
   - `C:\Users\Administrator\.agents\skills\reverse-engineer-anything\` — bundled skill
   - Atomic writes with backup/verification per REA's setup transaction

5. **Verify**:
   - `rea --version` → 6.7.0
   - `rea doctor --client zcode --json` and `rea doctor --skill --json` → `scope_checks` healthy
   - Inspect `~/.agents/mcp.json` against ZCode's strict MCP schema (string `command`, array `args`, no `${...}` templates)
   - Smoke-test the exact registered command line by piping an MCP `initialize` request to it and checking for a JSON-RPC response
   - If `doctor`'s node check fails (docs mention ≥22.23.4 on main): contingency `nvm install <latest 22.x>` + `npm install --global rea-agents` rerun + re-verify
   - Final step is yours: **restart this ZCode session/app** so the `rea` MCP server + skill load (I can't restart the client from here)

## Rollback

`rea uninstall` removes only REA-owned registration and skill files, preserving unrelated skills/servers; or manually remove the `rea` entry from `~/.agents/mcp.json` + the skill directory.