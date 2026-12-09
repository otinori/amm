---
id: MCP
title: MCP / JSON-RPC サーバー（組み込み）
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/mcp.rs
depends_on: [PM, WAIT, GW, APR, SEC]
---

# 概要

GUI プロセス内で、名前付きパイプ（Windows）/ Unix ソケット（macOS）上の **JSON-RPC 2.0（MCP `2024-11-05`）サーバー**を動かす。`amm-mcp`・PowerShell・フックなどの外部プロセスが、ペインの操作・メッセージ送信・状態通知を行う。

# 基本

- サーバー名 `amm-operator`、バージョン `0.3.0`。
- 1 行 = 1 メッセージ（改行区切り）。**1 MiB** を超える行は拒否。
- JSON-RPC エラー: `-32700`（解析）/ `-32600` / `-32601`（メソッドなし）/ `-32602`（引数）/ `-32603`（内部）。

# 組み込みツール

| ツール | 内容 |
|---|---|
| `send_message` | `recipient`（nickname）と `message`、`mode`（`first`＝最初の 1 件 / `all`＝同名全て）。**入力待ちのペインは即時 inject**（`amm-inject-message` を発火）、そうでなければ**キューへ**。応答に `delivered_count` / `queued_count` |
| `list_participants` | 参加者（nickname, profile, instance, state, is_waiting, session_id） |
| `peek_queue` | nickname ごとのキュー内容を参照（nickname 指定で絞り込み） |
| `pane/open` | ペインを開く（`command` または `profile_name`、`args`、`title`、`workingDirectory`）。応答に `session_id` |
| `pane/close` | ペインを閉じる（`session_id`、`force`） |
| `pane/wait_state` | 指定状態（既定 idle）までサーバー側で待つ。`timeout_ms` 既定 **300000** |
| `{server}/{tool}` | ゲートウェイ経由の外部 MCP ツール（[GW](mcp-gateway.md)） |

# 独自メソッド（非 MCP）

`amm/notify`（状態通知。idle/attention/busy）、`amm/approval`（[APR](approval-hub.md)）、`amm.openPane` / `amm.closePane` / `amm.waitState`（PowerShell 用の直接呼び出し）。

# 規則

- **MCP-01** キューは nickname ごとに最大 **100 件**。超過時は古い順に破棄。キューは `peek_queue` で参照できる。キューに入ったメッセージは、そのペインが**入力待ちに遷移した（attention なし）とき、または `amm/notify` で idle になったときに、1 回の遷移につき 1 件ずつ**古い順に `amm-inject-message` で配信される（`deliver_queued` / `dequeue_for_session`、nickname は大文字小文字無視）。同名の複数ペインは同じキューを共有し、先に idle になったペインが受け取る。
- **MCP-02** 参加者は、ペイン生成時に登録、閉鎖時に削除。nickname が重複する場合は `instance` 番号で区別（[PM-08](pane-management.md)）。
- **MCP-03** `tools/list` は組み込み + ゲートウェイツールを返す。ゲートウェイのツール名は `{server}/{tool}`。
- **MCP-04** 接続ごとに tokio タスク。切断時に、その接続が持つ待機（`wait_state`・承認）を解放する。
- **MCP-05** エンドポイント作成に失敗した場合は、**ダイアログで通知してフェイルクローズ**（MCP 機能なしで起動し、`AMM_NOTIFY_ID` もペインへ渡さない）。
- **MCP-06** パイプ名 / ソケットパスは環境変数で上書き可（`AMM_MCP_PIPE_NAME` / `AMM_MCP_SOCKET_PATH`）。

# セキュリティ

[SEC](ipc-security.md)：Windows はサーバー側トークン SID と SQOS による相手検証、Unix は SO_PEERCRED と 0700 ディレクトリ。同一ユーザー以外は接続不可。

# 既知の制約

- `pane/open` は承認ゲートを通さない（同一ユーザーの明示呼び出しという前提）。

# テスト

`mcp.rs` のユニットテスト（プロトコル、`resolve_targets_tests`、`unix_socket_tests`）。
