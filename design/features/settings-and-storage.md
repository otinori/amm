---
id: STO
title: 設定・永続データの一覧と場所
status: implemented
platforms: [windows, macos]
sources:
  - src/libs/amm-profile/src/lib.rs        # app_data_base_dir
  - src/apps/Amm/src-tauri/src/profile.rs
  - src/apps/Amm/src-tauri/src/lib.rs
depends_on: []
---

# データフォルダ

`app_data_base_dir()/amm/`。基準は Windows `%LOCALAPPDATA%` / macOS `~/Library/Application Support` / Linux `$XDG_DATA_HOME`（なければ `~/.local/share`）。

# ファイル一覧

| ファイル | 内容 | 所有機能 |
|---|---|---|
| `history.json` | 送信履歴（最大 500、旧キー `Entries` 互換） | [HIS](input-history.md) |
| `format-settings.json` | 空行を畳む・コメント接頭辞 | [SND](input-and-send.md) |
| `quick-prompts.json` | クイック送信 | [QP](quick-prompts.md) |
| `command-type-presets.json` | コマンドタイプのプリセット上書き | [PRF](profile-schema.md) |
| `editor-settings.json` | エディタ連携設定 | [EDT](editor-integration.md) |
| `mcp-servers.json` | グローバル MCP サーバー | [GW](mcp-gateway.md) |
| `trusted-profiles.json` | 信頼済み `.amm`（パス + `sha256:`） | [TRU](profile-trust-autostart.md) |
| `instruction-log.jsonl` / `goal-notes.json` | 指示ログ・目標メモ | [RCL](context-recall.md) |
| `webview-version.txt` | WebView のバージョン（変わったらキャッシュ削除） | [ARCH](../00-architecture.md) |
| `editor/prompt-*.md` | エディタ連携の一時ファイル | [EDT](editor-integration.md) |
| `tray-settings.json` | トレイ設定。**Windows は exe と同じフォルダ**、他はデータフォルダ | [TRAY](tray-notification.md) |

# アクティブ profiles ファイル

データフォルダではなく、[PRF-01](profile-schema.md) の解決順で決まる `.amm`（利用者が管理するファイル）。

# 規則

- **STO-01** 書き込みは原子的（一時ファイル → rename）を基本とする（プロファイル・ゲートウェイ設定・指示ログ）。履歴/設定の一部は単純書き込み（**未確認**）。
- **STO-02** 読み込み失敗（無い・壊れている）は既定値で続行し、アプリを止めない。
- **STO-03** WebView のバージョンが変わったら、キャッシュを削除してから起動する（古い JS/CSS の残存対策）。
- **STO-04** 全般設定ダイアログ（ツールバー）で扱う項目: 空行を畳む / コメント接頭辞 CSV / エディタ設定（Associated・Notepad・Custom）/ 送信後動作（Focus・Maximize・None）/ クイック送信一覧。
- **STO-05** 秘密情報の暗号化はしない（`mcp-servers.json` の env/headers は平文）。

# 環境変数

`AMM_MCP_PIPE_NAME`（Windows パイプ名）/ `AMM_MCP_SOCKET_PATH`（Unix ソケット）/ `LOCALAPPDATA` / `HOME` / `XDG_DATA_HOME`。
