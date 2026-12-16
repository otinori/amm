---
id: HOOK
title: CLI フック登録（状態通知・承認転送）
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/hook_cli.rs
  - src/apps/Amm/src-tauri/src/bin/amm-mcp/
  - src/apps/Amm/public/dialogs-cli-registration.js   # openCliRegistrationDialog
depends_on: [MCP, APR, WAIT]
---

# 概要

各 CLI の設定ファイルへ、amm へ状態を知らせる**フック**を登録・解除する。これにより「応答完了＝idle」「許可待ち＝attention」を正確に検出できる（出力解析より確実）。

# 登録先（種別 → ファイル）

| 種別 | 設定ファイル | 内容 |
|---|---|---|
| claudeCode | `~/.claude/settings.json` | `Stop` / `Notification` → `amm-mcp notify`、`PermissionRequest` → `amm-mcp approve` |
| codex | `~/.codex/config.toml` | `notify = [...]` 行と TUI 通知設定（`# added by amm` の印を付ける） |
| copilotCli | `~/.copilot/hooks/amm-hooks.json` | 同等のフック |
| antigravity | `~/.antigravity/hooks/amm-hooks.json` | 同等のフック |

# 規則

- **HOOK-01** 登録コマンドは `amm-mcp.exe` の**絶対パス**（`get_mcp_exe_path`）。パスは検証され、cmd のメタ文字（`& | < > ^ %` 等）を含む場合は登録を拒否する。
- **HOOK-02** 登録は冪等。既存の同種エントリは置換、他のフックは保持する。解除は amm が付けた印のあるものだけを除去する。
- **HOOK-03** `hook_registered_command(kind)` で現在の登録内容を取得し、ダイアログに「未登録 / 登録済み（コマンド）」を表示する。
- **HOOK-04** `amm-mcp notify` のペイロード対応: `Stop` / `Notification` / `agent-turn-complete` 等を **idle / attention** に写像（`--state` / `--source` で明示指定も可）。`AMM_NOTIFY_ID` が必須。
- **HOOK-05** 設定ファイルが存在しない場合は新規作成する。JSON/TOML が壊れている場合は**上書きせず**エラーを返す（**未確認**：失敗時の細部）。

# インターフェース

Tauri: `hook_register` `hook_unregister` `hook_registered_command`（`mcp_*` と対）。画面: メニュー → 「CLI への MCP / フック登録」。

# セキュリティ

フックはユーザー権限のコマンド実行設定を書き換える機能。実行ファイルパスは amm 自身のものに限定し、メタ文字を拒否する（HOOK-01）。

# テスト

`hook_cli.rs` のユニットテスト（登録/解除/検証）。
