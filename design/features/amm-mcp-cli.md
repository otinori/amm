---
id: CLI
title: amm-mcp（bridge / REPL / サブコマンド）
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/bin/amm-mcp/
depends_on: [MCP, APR, HOOK]
---

# 概要

`amm-mcp` は GUI の IPC サーバーへの薄いクライアント。MCP クライアント（各 CLI）には **stdio ブリッジ**として見え、人間には CLI / REPL として使える。

# モード

| 起動 | 動作 |
|---|---|
| 引数なし | 標準入力が TTY なら REPL、そうでなければ bridge |
| `repl` | 対話モード |
| `--bridge` | stdio ⇔ パイプ/ソケットの中継（MCP クライアント用） |
| `send <nick> \| --all \| --broadcast` | メッセージ送信。本文は標準入力 |
| `list` | 参加者一覧 |
| `notify` | 状態通知。`--state idle\|attention\|busy`、`--source`。`AMM_NOTIFY_ID` 必須 |
| `approve` | 標準入力のフック JSON を `amm/approval` へ。CLI 種別に合わせた応答を標準出力へ |

共通オプション: `--pipe-name`、`--connect-timeout`。

# 終了コード

`0` 成功 / `1` 一般エラー / `2` GUI 未起動（接続不可）/ `3` / `4`（引数・応答エラー等。詳細はソース）。

# 規則

- **CLI-01** `notify` のペイロード写像: `Stop` / `agent-turn-complete` → idle、`Notification` → attention。
- **CLI-02** `approve` は `AMM_NOTIFY_ID` が無ければ失敗終了。応答形式は Claude と Copilot で異なる（[APR-06](approval-hub.md)）。
- **CLI-03** bridge は 1 行ずつ中継し、GUI 側の切断で終了する。
- **CLI-04** 接続前に相手（パイプ/ソケット）の所有者を検証する（[SEC](ipc-security.md)）。

# 配布

インストーラが `amm-mcp` の置き場を **PATH に追加**する（NSIS フック / WiX フラグメント。[PKG](packaging-and-ci.md)）。
