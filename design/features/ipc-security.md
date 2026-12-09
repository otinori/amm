---
id: SEC
title: IPC の信頼境界・セキュリティ規則の総覧
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/mcp.rs
  - src/apps/Amm/src-tauri/src/profile.rs
  - src/apps/Amm/src-tauri/src/hook_cli.rs
  - src/modules/Amm.PowerShell/Amm.PowerShell.psm1
  - src/libs/amm-profile/src/lib.rs
depends_on: []
---

# 概要

amm は**任意のコマンドを起動する道具**なので、「誰の指示で実行されるか」を境界で確認する。本書は各機能に散らばる規則を一覧にしたもの。個別の詳細は各機能ファイルが正。脆弱性報告は `SECURITY.md`。

# 信頼境界

| 入力 | 信頼 | 対策 |
|---|---|---|
| 利用者の GUI 操作 | 信頼 | — |
| 同一ユーザーのパイプ/ソケット接続 | 信頼（同ユーザー権限と同等） | 相手検証（SEC-01〜03） |
| 他ユーザー / 他プロセスの接続 | 不信 | 拒否 |
| 外部由来の `.amm` / インポートファイル | 不信 | SEC-04〜06 |
| ドロップされたファイル名 | 不信 | SEC-07 |
| CLI/フック設定の書き換え | 要注意 | SEC-08 |

# 規則

- **SEC-01** Windows 名前付きパイプ: 作成側はサーバートークンの SID で相手を確認し、クライアント側は SQOS（Identification）で偽サーバーによる権限奪取を防ぐ。PowerShell クライアントは接続前にパイプの所有者 SID を検証する（[PSM-02](powershell-module.md)）。
- **SEC-02** Unix ソケット: 専用ディレクトリ `<tmp>/amm-mcp-<uid>/`（0700）とソケット、`SO_PEERCRED` で相手の uid を検証する。
- **SEC-03** エンドポイント作成に失敗したらダイアログで通知し、**MCP を無効化して起動**（フェイルクローズ）。`AMM_NOTIFY_ID` も渡さない。
- **SEC-04** 未信頼 `.amm` の自動起動は、**パス + 内容ハッシュ（SHA-256）**による承認が必要（[TRU](profile-trust-autostart.md)）。判定と使用は同一バイト列。
- **SEC-05** インポートは無効化（自動起動・自動送信・MCP 自動起動）し、エスケープ表示で確認させる（[IMP](command-import-export.md)）。
- **SEC-06** 予約名・衝突・名前検証（MCP サーバー名）。
- **SEC-07** ドロップパスは対象シェルに合わせて引用、危険文字は拒否（[DROP](file-drop.md)）。
- **SEC-08** フック/MCP 登録コマンドは amm の絶対パスのみ、cmd メタ文字を拒否（[HOOK-01](hook-cli.md)）。
- **SEC-09** 実行ファイル解決は**絶対パスのみ**の PATH 検索。Windows は System32 を先頭にし、cmd 起動時は `NoDefaultCurrentDirectoryInExePath=1`。chcp ラッパーは System32 の絶対パスで呼ぶ。
- **SEC-10** WebView の CSP は `default-src 'self'` / `script-src 'self'`、インライン実行不可。Tauri の権限は `capabilities/default.json` の最小セット（core / window close・destroy・hide / notification / dialog）。
- **SEC-11** ローカルデータ（指示ログ等）は所有者のみの権限で作成。`amm-recall` はネットワーク/プロセス API を持たない（テストで強制）。

# 意図的に対象外

- 手動のコマンドメニュー起動と MCP `pane/open`、承認オーバーレイの「許可」以外の経路は、同一ユーザーの明示操作として**ゲートしない**。
- ペイン内で動く CLI 自体のサンドボックス化はしない。

# CI のセキュリティ検査

dependabot・CodeQL・SHA 固定・最小権限は [PKG-05〜06](packaging-and-ci.md) を参照。
