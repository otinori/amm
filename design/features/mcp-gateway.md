---
id: GW
title: 外部 MCP サーバーの管理と集約（ゲートウェイ）
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/gateway.rs
  - src/apps/Amm/src-tauri/src/mcp.rs
  - src/apps/Amm/public/dialogs-mcp-gateway.js
depends_on: [MCP, PRF, IMP]
---

# 概要

amm が外部の MCP サーバー（stdio 子プロセス / HTTP）を管理し、そのツールを `{server}/{tool}` として amm の MCP から公開する。各 CLI は `amm` だけを登録すれば、集約された全ツールを使える。

# 設定の出所

- **グローバル**: `mcp-servers.json`（アプリ全体）。
- **ファイル固有**: `.amm` の `mcpServers`。
- 両者はマージされ、**並びはグローバルが先、ファイル固有が後**（テスト `build_manager_puts_global_entries_before_file_entries`）。同名の解決規則は未確認。

# 規則

- **GW-01** **stdio**: `ManagedMcpProcess` が子プロセスを起動・監督する。異常終了時は `maxRestarts`（既定 3）まで **1 秒後**に再起動。ハンドシェイクは **10 秒**でタイムアウト。状態は Stopped / Starting / Running / Error。
- **GW-02** 子プロセスは親と運命を共にする: Windows は Job Object（KILL_ON_JOB_CLOSE）、Unix はプロセスグループ。
- **GW-03** **http**: `ManagedMcpHttpServer` が `Mcp-Session-Id` を保持し、SSE フレームを解析。`skipTlsVerify` で証明書検証を省略可（既定 off）。接続断はリクエスト時に**再接続**。`headers` を付与可。
- **GW-04** `autoStart=true` のサーバーは起動時に自動起動。ただし**インポート直後は false**（[IMP](command-import-export.md)）。自動起動対象は承認ダイアログに列挙される（`auto_start_entries`）。
- **GW-05** 予約名（空・`/` を含む・`pane`・`amm`）は不可（ツール名衝突）。
- **GW-06** ゲートウェイ設定ダイアログで、グローバル/ファイル固有の編集・保存、状態表示（`gateway_server_infos`）ができる。保存は原子的書き込み。
- **GW-07** `tools/call` の `{server}/{tool}` は、該当サーバーへ中継して結果をそのまま返す。

# インターフェース

Tauri: `gateway_server_infos` `list_global_mcp_servers` `list_file_mcp_servers` `save_global_mcp_servers` `save_file_mcp_servers`。MCP: `tools/list` / `tools/call`。

# セキュリティ

- stdio サーバーの `command` / `env` は任意コマンド実行。自動起動は承認ゲートの対象（GW-04）。
- HTTPS は Mozilla のルート証明書で検証する。`skipTlsVerify` は利用者が明示したサーバーにだけ適用する。
