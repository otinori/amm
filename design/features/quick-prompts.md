---
id: QP
title: クイック送信
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/commands_misc.rs
  - src/apps/Amm/public/dialogs-quick-stats.js
  - src/apps/Amm/public/dialogs-general-settings.js
depends_on: [SND, STO]
---

# 概要

よく使う定型文を「ラベル + テキスト」で登録し、ペインのコンテキストメニューから 1 クリックで送る。

# 規則

- **QP-01** 保存先は `quick-prompts.json`（全体設定）。一覧の取得/保存は `get_quick_prompts` / `set_quick_prompts`、単発登録は `register_quick_prompt`。
- **QP-02** 登録ダイアログ（ターミナル選択範囲から）: ラベル（**最大 100 文字**）とテキスト。選択範囲があれば `quick_prompt_label_suggestion` がラベル候補を作り、`strip_ansi_text` が ANSI を除去する。
- **QP-03** 「直前のプロンプトを設定」（`pane.lastText`）と「クリップボードテキストを設定」の補助ボタン。テキスト空なら OK 不可。
- **QP-04** ペインのコンテキストメニューの「クイック送信」から選択して送信（[SND](input-and-send.md) の送信経路）。
- **QP-05** 全般設定ダイアログで一覧の編集・並び替え・削除ができる。

# インターフェース

Tauri: `get_quick_prompts` `set_quick_prompts` `register_quick_prompt` `quick_prompt_label_suggestion` `strip_ansi_text`。
