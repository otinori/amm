---
id: EDT
title: 外部エディタ連携
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/editor_bridge.rs
  - src/apps/Amm/src-tauri/src/commands_misc.rs
  - src/apps/Amm/public/dialogs-general-settings.js
depends_on: [PM, SND, STO]
---

# 概要

長文プロンプトを外部エディタで書き、**保存するとそのペインへ送信**する。ペインごとに一時ファイルを作ってエディタで開き、保存を監視する。

# 規則

- **EDT-01** 一時ファイル: データフォルダ配下 `editor/prompt-<label>-<6桁hex>.md`。ペイン閉鎖時に削除（`editor_bridge_cleanup`）。
- **EDT-02** 監視: ペインごとのスレッドで **250ms** ごとに mtime を確認し、変化後に安定したら読み込む。
- **EDT-03** 内容ハッシュで**重複送信を抑止**（同一内容の保存では送らない）。
- **EDT-04** 送信前にフィルタ（コメント行・空行の除去。[SND-03](input-and-send.md)）。空になれば送らない。
- **EDT-05** 送信は `amm-editor-bridge-send` イベント（`paneId`, `text`, `postSendAction`）で画面側へ。後処理: **Focus**（amm を前面）/ **Maximize**（ペインを最大化）/ **None**。
- **EDT-06** エディタ設定: **Associated**（`.md` の関連付け）/ **Notepad** / **Custom**（実行ファイル指定）。`editor-settings.json`。
- **EDT-07** UI: タイトルバー 📝（開く）、📋（一時ファイルのパスをコピー）、Ctrl+E、ペインメニュー「エディタ連携」、Windows システムメニュー項目。

# インターフェース

Tauri: `get_editor_settings` `set_editor_settings` `editor_link_open` `editor_link_copy_path` `editor_bridge_cleanup` `pick_editor_exe_path`。

# セキュリティ

Custom エディタは利用者が指定した実行ファイルを起動する（利用者の明示設定）。一時ファイルはユーザーデータ領域に置く。
