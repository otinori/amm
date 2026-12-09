---
id: TRAY
title: トレイ・通知・タスクバー点滅・システムメニュー
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/native_ui.rs
  - src/apps/Amm/src-tauri/src/lib.rs
  - src/apps/Amm/public/pane-layout.js
  - src/apps/Amm/public/events-integration.js
depends_on: [WAIT, PM, STO]
---

# 概要

ウィンドウが背面でも、入力待ち・許可待ちに気付けるようにする。トレイアイコン、OS 通知、タスクバー点滅（Windows）/ Dock バウンス（macOS）を提供する。

# 規則

- **TRAY-01** トレイメニュー: 表示 / 終了 / **入力待ちセッション**サブメニュー（クリックで該当ペインへ移動）/ バルーン通知の ON-OFF。左クリックで復帰、**ダブルクリックで最大化**（`tray-jump-pane-maximize`）。
- **TRAY-02** ツールチップは入力待ちセッション数と先頭の名前を表示（`set_tray_tooltip`、`update_tray_sessions`）。
- **TRAY-03** 入力待ち遷移時の通知（`show_attention_notification`）は、**ウィンドウが非フォーカス**のときのみ。同一ペインの通知は **5 秒デデュープ**。バルーン通知は設定で無効化可。
- **TRAY-04** Windows: タスクバー点滅（`flash_window`）。macOS: Dock バウンスと AppleScript による前面化。
- **TRAY-05** トレイ設定（バルーン ON/OFF）は `tray-settings.json`。**Windows は exe と同じフォルダ、その他はデータフォルダ**（ポータブル運用のため）。
- **TRAY-06** ウィンドウの ✕ は Rust 側で横取りしない（`on_window_event` はドロップ処理のみ）。画面側の `onCloseRequested` による終了確認（[UI-01](ui-shell.md)）に従って終了する。トレイへの格納は「表示 / 終了」メニューによる。
- **TRAY-07** Windows のシステムメニュー（タイトルバー左アイコン）に項目を追加: 名前変更 / エディタ連携 / パスをコピー / フォントサイズ（20/16/13/11/9）/ 設定。選択は `amm-system-menu-clicked` で画面へ。
- **TRAY-08** OS 通知は `tauri-plugin-notification`。

# インターフェース

Tauri: `flash_window` `set_tray_tooltip` `update_tray_sessions` `show_attention_notification`。イベント: `tray-jump-pane` `tray-jump-pane-maximize` `amm-system-menu-clicked`。

# プラットフォーム差

システムメニュー（Windows のみ）、タスクバー点滅（Windows）、Dock バウンス（macOS）。
