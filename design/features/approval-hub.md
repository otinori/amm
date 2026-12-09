---
id: APR
title: 許可要求の集約と回答
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/approval.rs
  - src/apps/Amm/src-tauri/src/mcp.rs          # amm/approval
  - src/apps/Amm/src-tauri/src/hook_cli.rs
  - src/apps/Amm/public/events-integration.js  # approval overlay
depends_on: [MCP, HOOK, WAIT]
---

# 概要

各 CLI の「ツール実行の許可」要求を、フック経由で amm に集約し、画面上のオーバーレイで **許可 / 拒否 / 該当ペインへ移動** を選べるようにする。複数ペインの許可待ちを 1 か所で捌ける。

# 流れ

1. CLI のフック（Claude `PermissionRequest` 等）が `amm-mcp approve` を起動し、標準入力にフック JSON を渡す。
2. `amm-mcp` が `AMM_NOTIFY_ID` を付けて GUI へ `amm/approval` を送る。
3. `ApprovalBroker` が要求を登録し、`amm-approval-requested` を発火。ペインは `attention` になる。
4. 利用者がオーバーレイで回答 → `resolve_approval` → `amm-mcp` が CLI 形式の応答を標準出力に返す。

# 規則

- **APR-01** 待機の既定タイムアウトは **45 秒**。超過時は「利用者に確認を委ねる」応答（CLI 自身のダイアログへフォールバック）を返す。
- **APR-02** 次の場合、要求は**自動で解放**される: 接続切断 / ペインを閉じた / ペインをアクティブ化した（`release_approval_on_activate`）。解放時は CLI 自身の確認に戻す。
- **APR-03** オーバーレイは先頭の要求を表示（`⚠ (1/N 件)`、ツール名、入力内容）。**誤タップ防止に表示後 500ms は「許可」「移動」ボタンを無効**にする。
- **APR-04** 「ペインへ移動」は該当ペインを前面化・アクティブ化し、保留を解放する。
- **APR-05** 承認オーバーレイ以外に、`attention` ペインがある場合の「確認が必要」バナー（件数・先頭ペイン名、確認ボタンでそのペインへ）がある。承認対象ペインは重複表示しない。
- **APR-06** 応答形式は CLI ごとに異なる（Claude: `hookSpecificOutput` 形式 / Copilot: 別形式）。`amm-mcp approve` が整形する。
- **APR-07** `AMM_NOTIFY_ID` が未設定なら `approve` は失敗終了する（どのペインか不明なため）。

# インターフェース

Tauri: `list_approvals` `resolve_approval` `release_approval_on_activate`。イベント: `amm-approval-requested`。MCP: `amm/approval`。CLI: `amm-mcp approve`。

# セキュリティ

要求を出せるのは同一ユーザーのパイプ接続のみ（[SEC](ipc-security.md)）。応答「許可」は利用者の明示クリックのみ（自動許可はしない）。

# 既知の制約

- 許可内容の自動ポリシー（常に許可等）はない。
