---
id: UI
title: ツールバー・メニュー・オーバーレイ・終了フロー
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/public/index.html
  - src/apps/Amm/public/style.css
  - src/apps/Amm/public/events-integration.js
  - src/apps/Amm/public/dialogs-quick-stats.js
  - src/apps/Amm/public/dialogs-general-settings.js
depends_on: [PM, CMD, APR, GIT, PRF]
---

# 概要

メインウィンドウの骨格（ツールバー / ペイン領域 `#desk` / 切替バー / 共通入力欄 / ステータス行）と、モーダル基盤、オーバーレイ、アプリ終了時の確認フローを定める。

# 画面構成

1. ツールバー: **ファイル**（開く... / 上書き保存 / 名前を付けて保存...）、**コマンド**、並べ直し（`btn-tile`）、設定・MCP・CLI 登録等のメニュー、各行の表示切替トグル。
2. `#desk`: ペイン領域（絶対配置、[PM](pane-management.md)）。
3. 切替バー `#quick-switch-bar`: ペインボタン（[PM-17](pane-management.md)）。
4. 共通入力欄 `#input-row`（[SND](input-and-send.md)）、履歴ドロップダウン。
5. ステータス行 `#status-line`。
6. オーバーレイ: 承認（[APR](approval-hub.md)）、確認（attention）。

切替バー・入力欄・ステータス行は、トグルボタンで表示/非表示にできる。

# 共通部品

- `openModal` / `closeModal` / `addModalField` / `addModalActions`: モーダル基盤。Esc で閉じる。
- `confirmDialog`: 確認ダイアログ（Promise）。
- `showCtxMenu`: コンテキストメニュー。

# 規則

- **UI-01** 終了要求（`onCloseRequested`）の手順: (1) 実行中セッションがあれば確認 (2) 全ペインの git ガード（[GIT](git-integration.md)）(3) 未保存のプロファイル変更があれば **キャンセル / 保存せず終了 / 保存して終了** を選ばせる。どこかで中止されたら終了しない。
- **UI-02** 起動時の初期化: `get_platform` と コマンドタイププリセットを取得 → `topUpAutoStartPanes({interactive:false})` → 先頭ペインをアクティブ化 → タイル配置。
- **UI-03** ウィンドウのフォーカス状態を保持し、通知の出し分けに使う（[TRAY-03](tray-notification.md)）。
- **UI-04** ウィンドウ幅の最小は 400×300、既定 1400×900。
- **UI-05** 言語は日本語固定（国際化の仕組みはない）。
- **UI-06** ペインのコンテキストメニュー・タイトルバー操作は [PM](pane-management.md)。

# 既知の制約

- フロントエンドの自動テストはない。変更時は実機での目視確認が必要。
