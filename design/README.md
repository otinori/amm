# amm 機能設計書

最終確認: 2026-12-09 / 対象: amm 1.2.1（`src/` の現行コードからリバース生成）

この `design/` は、**コードから起こした現状（as-is）の機能設計**です。仕様の希望ではなく、実装が実際にしていることを書いています。コードと食い違いを見つけたら、コードを正として本書を直してください。

## 1. 読み方（AI・人間共通）

- まず [`00-architecture.md`](00-architecture.md)（全体像・プロセス・イベント・データの置き場）を読む。
- 次に、触る機能の `features/<name>.md` を 1 つだけ読む。各ファイルは単独で読めるように作ってあり、他ファイルへの依存は `depends_on` に明記している。
- 1 機能 = 1 ファイル。機能の追加・変更時は、**該当ファイルだけ**更新する。

## 2. 各機能ファイルの書式

すべて同じ構成です。

```
---
id: <短い識別子>            # 規則 ID の接頭辞。例: PM
title: <機能名>
status: implemented | partial | experimental
platforms: [windows, macos, linux]   # 動作するもの
sources: [<ソースの相対パス>]        # 実装の入口
depends_on: [<他機能の id>]
---
# 概要            … 何をするか（2〜4 行）
# 責務 / 非責務    … 範囲の線引き
# 構成要素         … ファイル・型・関数の役割
# データ           … 構造と永続化先
# 規則             … 振る舞いの規則。1 行 1 規則、ID 付き（PM-01 …）
# インターフェース … Tauri コマンド / イベント / MCP / CLI
# セキュリティ     … 信頼境界・検証
# プラットフォーム差
# 既知の制約・未実装
# テスト           … 対応するテストの場所
```

規則 ID（例 `PM-07`）は、コミットメッセージ・テスト名・レビューコメントから参照できる固定の名前です。**欠番を詰めず、削除した規則は「廃止」と書いて残してください。**

## 3. 機能一覧

| id | ファイル | 内容 |
|---|---|---|
| ARCH | [00-architecture.md](00-architecture.md) | 全体構成・プロセス・イベント・データ配置・コマンド一覧 |
| UI | [features/ui-shell.md](features/ui-shell.md) | ツールバー・メニュー・オーバーレイ・終了フロー |
| PM | [features/pane-management.md](features/pane-management.md) | ペインの生成・配置・ズーム・状態表示・クローズ |
| PRF | [features/profile-schema.md](features/profile-schema.md) | `.amm` プロファイルのスキーマ・解決・保存・ホットリロード |
| TRU | [features/profile-trust-autostart.md](features/profile-trust-autostart.md) | 信頼確認と自動起動の承認ゲート |
| CMD | [features/command-management.md](features/command-management.md) | コマンド（プロファイル）管理・起動フロー・コマンドタイプ |
| IMP | [features/command-import-export.md](features/command-import-export.md) | プロファイル / MCP サーバー定義のインポート・エクスポート |
| SND | [features/input-and-send.md](features/input-and-send.md) | 共通入力欄・送信・ショートカット・フィルタ |
| HIS | [features/input-history.md](features/input-history.md) | 送信履歴（Ctrl+H） |
| QP | [features/quick-prompts.md](features/quick-prompts.md) | クイック送信の登録・実行 |
| WAIT | [features/wait-detection.md](features/wait-detection.md) | 入力待ち検出（正規表現 + 無音） |
| AUTO | [features/auto-send-idle.md](features/auto-send-idle.md) | 入力待ち時の自動送信 |
| APR | [features/approval-hub.md](features/approval-hub.md) | 許可要求の集約と回答 |
| HOOK | [features/hook-cli.md](features/hook-cli.md) | CLI フック登録（状態通知・承認転送） |
| MCP | [features/mcp-server.md](features/mcp-server.md) | MCP/JSON-RPC サーバー（組み込みツール） |
| CLI | [features/amm-mcp-cli.md](features/amm-mcp-cli.md) | `amm-mcp` の bridge / REPL / サブコマンド |
| REG | [features/mcp-cli-registration.md](features/mcp-cli-registration.md) | 各 CLI の設定ファイルへの MCP 登録 |
| GW | [features/mcp-gateway.md](features/mcp-gateway.md) | 外部 MCP サーバーの管理と集約 |
| EDT | [features/editor-integration.md](features/editor-integration.md) | 外部エディタ連携（保存でペインへ送信） |
| GIT | [features/git-integration.md](features/git-integration.md) | クローズ時の git commit / push ガード |
| TRAY | [features/tray-notification.md](features/tray-notification.md) | トレイ・通知・タスクバー点滅・システムメニュー |
| DROP | [features/file-drop.md](features/file-drop.md) | ファイルのドラッグ&ドロップ |
| PSM | [features/powershell-module.md](features/powershell-module.md) | PowerShell モジュール |
| RCL | [features/context-recall.md](features/context-recall.md) | 文脈の復元（指示ログ・要約・目標メモ） |
| LCH | [features/amm-launch.md](features/amm-launch.md) | 常駐ランチャー `amm-launch` |
| SEC | [features/ipc-security.md](features/ipc-security.md) | IPC の信頼境界・セキュリティ規則の総覧 |
| STO | [features/settings-and-storage.md](features/settings-and-storage.md) | 設定・永続データの一覧と場所 |
| PKG | [features/packaging-and-ci.md](features/packaging-and-ci.md) | ビルド・配布物・CI |

## 4. 更新ルール

1. コードを変えたら、同じ PR で該当ファイルの「規則」「既知の制約」を更新する。
2. 新機能は `features/` にファイルを追加し、上の表と `00-architecture.md` の対応表に 1 行足す。
3. 「既知の制約・未実装」は正直に書く。未実装を仕様のように書かない。
4. 実機で未確認の挙動は `（未確認）` と明記する。
