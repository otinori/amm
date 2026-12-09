---
id: SND
title: 共通入力欄と送信
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/public/send-helpers.js
  - src/apps/Amm/public/input-history.js
  - src/apps/Amm/public/dialogs-quick-stats.js
  - src/apps/Amm/src-tauri/src/commands_misc.rs   # filter_text_for_send / format settings
depends_on: [PM, HIS, RCL]
---

# 概要

画面下部の共通入力欄（`#prompt-input`）から、アクティブペイン、または全ペインへテキストを送る。送信前にコメント行・空行のフィルタを適用できる。

# 規則

- **SND-01** 送信先: Enter / Ctrl+Enter 等でアクティブペインへ。**Ctrl+Shift+Enter 相当で全生存ペインへ**（ブロードキャスト、**1 回の指示として記録**）。切替バーの長押し(0.6 秒)で特定ペインへ。
- **SND-02** 入力欄に選択範囲があれば選択範囲のみ、なければ全文を送る（`getSendText` / `consumeSendText`）。送信後、選択送信なら選択部分だけ、全文送信なら全体を消す（`CLEAR_INPUT_AFTER_TARGETED_SEND=false` により、ペイン指定送信では入力を残す）。
- **SND-03** `filter_text_for_send`: 書式設定に従い、(a) 連続する空行を畳む (b) コメント接頭辞（CSV、例 `#,//`）で始まる行を除く。`sendToPaneFiltered` が適用。
- **SND-04** `sendLineByLine` が有効なペインは、1 行ずつ **80ms 間隔**で書き込み、行末は `\r`。無効なときは全文を書き込み、末尾に `\r`。
- **SND-05** 送信直後に `add_to_history`（履歴保存）と `recordInstruction`（[RCL](context-recall.md)）を行う。
- **SND-06** 送信後に送信先ペインを前面化・アクティブ化・フォーカスする。
- **SND-07** ペインメニューの「改行を送る」は `\r` のみ、「前回プロンプトを再送」は `lastText` を再送（なければ ↑ キー + Enter を 300ms 間隔で送る）。
- **SND-08** 書式設定（空行を畳む・コメント接頭辞）は全般設定ダイアログで編集し `format-settings.json` に保存。
- **SND-09** 送信テキストは pty へそのまま書く。端末の貼り付けモード（bracketed paste）は xterm.js に委ねる。

# インターフェース

Tauri: `pty_write` `filter_text_for_send` `get_format_settings` `set_format_settings` `strip_ansi_text`。

# 既知の制約

- 全ペイン送信は、入力待ちでないペインにも即時書き込む（待機判定を考慮しない。待機を考慮するのは MCP `send_message` の inject 経路、[MCP](mcp-server.md)）。
