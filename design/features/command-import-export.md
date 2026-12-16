---
id: IMP
title: プロファイル / MCP サーバー定義のインポート・エクスポート
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/profile.rs
  - src/apps/Amm/src-tauri/src/commands_profile.rs
  - src/apps/Amm/public/dialogs-import-export.js
depends_on: [PRF, TRU, GW]
---

# 概要

プロファイル一覧と MCP サーバー定義を、JSON ファイルとして書き出し・取り込みする。**取り込みは信頼できない入力**として扱い、危険な設定を無効化し、利用者が内容を確認してから反映する。

# 規則

- **IMP-01** エクスポート: 選択したプロファイル（または MCP サーバー）を JSON 保存。パスは保存ダイアログで選ぶ（`export_*_to_path`）。
- **IMP-02** インポートは 2 段階: `preview_import_*`（ファイル解析・無効化・衝突の洗い出し）→ 確認ダイアログ → `merge_*_into_list`（反映）。
- **IMP-03** 無効化（`neutralise`）: `autoStartCount=0`、`autoSendOnIdle.enabled=false`、MCP サーバー `autoStart=false`。取り込んだだけで自動実行されない。
- **IMP-04** 確認ダイアログは、取り込み内容（コマンド・引数・MCP の command/url/env 等）を**エスケープして**表示する（`quoteForReview`、制御文字・改行を可視化）。
- **IMP-05** 衝突ポリシー（Skip / Rename / Overwrite）: プロファイルは nickname（大文字小文字無視）、MCP は名前キーで判定。Rename は重複しない名前を自動採番。
- **IMP-06** MCP サーバー名の予約: 空・`/` を含む・`pane`・`amm` は拒否（ツール名 `{server}/{tool}` と衝突するため）。
- **IMP-07** 取り込み先はメモリ上の一覧。**保存はしない**（利用者がファイルメニューで保存）。

# インターフェース

Tauri: `export_profiles_list_to_path` `preview_import_profiles` `merge_profiles_into_list` `export_mcp_servers_to_path` `preview_import_mcp_servers` `merge_mcp_servers_list` `pick_*`（ファイル選択）。

# セキュリティ

インポートは任意コマンド実行につながるため、IMP-03/04 が防衛線。env に秘密値を含むエクスポートファイルの取り扱いは利用者責任（**暗号化・マスクはしない**）。

# テスト

`profile.rs` のインポート無効化・衝突・予約名のテスト。
