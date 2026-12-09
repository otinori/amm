---
id: AUTO
title: 入力待ち時の自動送信
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/public/pane-layout.js
  - src/apps/Amm/src-tauri/src/profile.rs   # AutoSendOnIdle
depends_on: [WAIT, SND]
---

# 概要

プロファイルの `autoSendOnIdle`（`enabled` / `prompt` / `delayMs`＝既定 3000）が有効なペインが入力待ちになったら、遅延後に決まった文言を自動送信する（例: 「続けて」）。

# 規則

- **AUTO-01** **Running → WaitingForInput の遷移でのみ**、かつ `hasAttention=false` のときタイマー開始（`enabled` かつ `prompt` 非空が条件）。`delayMs` 経過後、`attention` なし・まだ WaitingForInput・ペイン存続のときだけ `prompt` を送る。`delayMs<=0` なら即送信。
- **AUTO-02** 待機中は残り時間のカウントダウンを `⏱` 付きラベルで表示する。
- **AUTO-03** 出力再開（Running 遷移）・`attention` 発生・ペイン閉鎖で**キャンセル**する。承認要求中に勝手に送らないための仕様。
- **AUTO-04** 状態が WaitingForInput 以外に変わる、または attention が付くと、どの経路でもキャンセル（`setPaneState` 内）。ペインのアクティブ化そのものではキャンセルしないが、発火時に `pane.attention` を再確認する。
- **AUTO-05** 送信は通常の送信経路（[SND](input-and-send.md)）を通る。
- **AUTO-06** インポートされたプロファイルでは `enabled=false` に無効化される（[IMP](command-import-export.md)）。

# セキュリティ

自動送信は任意のテキストを CLI へ入力するため、信頼できない `.amm` では無効化される。
