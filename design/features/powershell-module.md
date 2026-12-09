---
id: PSM
title: PowerShell モジュール（Amm.PowerShell）
status: implemented
platforms: [windows]
sources:
  - src/modules/Amm.PowerShell/Amm.PowerShell.psm1
  - src/modules/Amm.PowerShell/Amm.PowerShell.psd1
depends_on: [MCP, SEC]
---

# 概要

PowerShell から amm を操作するスクリプトモジュール（コンパイル不要）。名前付きパイプに直接接続し、JSON-RPC を話す。インストーラが `Amm.PowerShell` をリソースとして同梱する。

# エクスポートされるコマンド

| コマンド | 内容 |
|---|---|
| `Connect-Amm` | 接続確認（失敗時 `AmmNotRunning`）。`-PipeName` `-ConnectTimeoutMs`（既定 5000） |
| `Disconnect-Amm` | 何もしない（各コマンドが接続を個別管理） |
| `Open-AmmWindow` | `-Command`（+`-Args`）または `-ProfileName` でペインを開く。`-Title` `-WorkingDirectory`。`amm.openPane` を呼び、`Amm.Session`（`SessionId`, `Title`）を返す |
| `Close-AmmWindow` | `-SessionId`（パイプライン可）で閉じる。`-Force`。`SupportsShouldProcess` |
| `Send-AmmMessage` | `-Nickname`（別名 `Title`）`-Message` `-Mode first\|all`。`send_message` を呼ぶ。配信数/キュー数は Verbose に出す |
| `Get-AmmSession` | 参加者一覧を `Amm.Session` として返す |
| `Wait-AmmIdle` | `-SessionId` または `-Nickname`、`-TargetState`（既定 idle）、`-TimeoutMs`（既定 300000）。サーバー側待機（応答待ちの読み取りタイムアウトは無効） |

# 規則

- **PSM-01** 既定パイプ名は `amm-mcp-<USERNAME>`（環境変数 `AMM_MCP_PIPE_NAME` で上書き）。
- **PSM-02** 接続前に**パイプの所有者が現在のユーザーか検証**する（`Assert-AmmPipeOwnedByCurrentUser`、SID 照合）。他ユーザーのパイプには送らない。
- **PSM-03** 通信は 1 リクエスト 1 接続。`initialize` 等のハンドシェイクを済ませてからツールを呼ぶ。
- **PSM-04** エラーは `Write-Error`（接続系は `ConnectionError`）または `ThrowTerminatingError`（`OpenAmmWindowFailed` 等）。
- **PSM-05** ニックネーム解決（`Resolve-AmmNicknameSessionId`）は `list_participants` を使う。見つからなければ例外。

# 既知の制約

- Windows 専用（名前付きパイプ前提。macOS の Unix ソケットには未対応）。
- （修正済み）`Open-AmmWindow -WorkingDirectory` は `workingDirectory` キーで送る（以前は `working_directory` で、サーバーに無視されていた）。
