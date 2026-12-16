---
id: REG
title: 各 CLI の設定ファイルへの MCP 登録
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/mcp_cli.rs
  - src/apps/Amm/public/dialogs-cli-registration.js
depends_on: [MCP, HOOK]
---

# 概要

Claude Code / Codex / Copilot CLI / Antigravity が amm の MCP サーバー（`amm-mcp --bridge`）を使えるよう、各 CLI の設定へ登録・解除する。登録名は **`amm`**。

# 登録先

| 種別 | ファイル |
|---|---|
| claudeCode | `~/.claude.json` |
| codex | `~/.codex/config.toml` |
| copilotCli | `~/.copilot/mcp-config.json` |
| antigravity | `~/.antigravity/mcp-config.json` |

# 規則

- **REG-01** コマンドは `amm-mcp` の絶対パスと引数 `--bridge`。パス検証は [HOOK-01](hook-cli.md) と同じ。
- **REG-02** 登録は冪等。他のサーバー定義は保持する。解除は `amm` のみ除去する。
- **REG-03** `mcp_registered_command(kind)` で現状を取得し、ダイアログに表示する。`amm-mcp.exe` が見つからない場合は警告表示。
- **REG-04** 画面は「CLI への MCP / フック登録」ダイアログ 1 つで、MCP とフックを種別ごとに操作する。

# インターフェース

Tauri: `mcp_register` `mcp_unregister` `mcp_registered_command` `get_mcp_exe_path`（`hook_*` と対）。
