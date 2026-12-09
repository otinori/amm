---
id: WAIT
title: 入力待ち検出
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/wait_detector.rs
  - src/apps/Amm/src-tauri/src/pty.rs
  - src/apps/Amm/public/pane-layout.js
depends_on: [PM]
---

# 概要

各ペインが「実行中」か「入力待ち」かを判定し、切替バー・トレイ・通知・自動送信・MCP（`pane/wait_state`・`send_message`）に反映する。

# 状態

`Unknown`（起動直後）/ `Running` / `WaitingForInput` / `Stopped`。加えて直交するフラグ **`has_attention`**（人間の対応が必要）。

# 規則

- **WAIT-01** 出力行を検出器へ供給し、**直近 50 行**を保持する。
- **WAIT-02** 判定は 2 系統: (a) 組み込み正規表現 + プロファイルの `waitPatterns`（既定 `[>]\s*$`）に最終行が一致 (b) **無音 4000ms**。どちらかで WaitingForInput。新しい出力が来れば Running に戻る。
- **WAIT-03** 無音監視スレッドがペインごとに動き、状態変化時に `amm-pane-wait-state` を発火する。
- **WAIT-04** `force_state`（idle / attention / busy）は、フックの `amm/notify`、OSC 9 通知、承認要求から呼ばれ、出力ベースの判定を上書きする。`attention` は `has_attention=true`、ペインがアクティブ化されると解除される。
- **WAIT-05** `pane/wait_state`（MCP）は、目標状態に達するまでサーバー側で待機する。既定タイムアウト **300000ms**。ペインが閉じる/切断されると待機は解放される。
- **WAIT-06** 画面側: 切替バーの記号（`▶` `●` `?` `■`）、`attention` は `⚠` と強調表示。入力待ち遷移時に通知デデュープ（**5 秒**）を行いトレイ/通知へ（[TRAY](tray-notification.md)）。

# インターフェース

イベント `amm-pane-wait-state`、Tauri `notify_pane_state`、MCP `pane/wait_state`・`amm/notify`。

# 既知の制約

- 正規表現ベースの推定であり、CLI のプロンプト表示形式によっては誤判定する（無音判定で補う）。

# テスト

`wait_detector.rs` のユニットテスト。
