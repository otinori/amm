---
id: HIS
title: 送信履歴
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/input_history.rs
  - src/apps/Amm/src-tauri/src/commands_misc.rs
  - src/apps/Amm/public/input-history.js
depends_on: [SND, STO]
---

# 概要

共通入力欄から送ったテキストを履歴として保存し、ドロップダウンで呼び戻す。

# 規則

- **HIS-01** `history.json` に最大 **500 件**保存。超過は古い順に削除。旧形式のキー `Entries` も読める（互換）。
- **HIS-02** 空白のみは追加しない。**同一内容は全履歴から除去して末尾へ移す**（重複しない・最新が先頭に来る）。上限は `history.json` の `max_entries`（既定 500、最小 1）。
- **HIS-03** `Ctrl+H` で履歴ドロップダウン（直近 20 件、改行は `↵` 表示、80 文字で省略、全文は title）。クリックで入力欄へ挿入。
- **HIS-04（キー割当の詳細は `input-history.js` を正とする）** キー操作: `Ctrl+S` 履歴へ保存 / `Ctrl+Shift+S`（別動作）/ `Ctrl+1〜9` ペイン切替 / `Ctrl+E` エディタ連携 / **Esc 2 回で入力欄クリア**。
- **HIS-05** ドロップダウンは外側クリックで閉じる。↑↓ でハイライト移動。

# インターフェース

Tauri: `add_to_history(text)` `get_recent_history(n)`。

# データ

`history.json`（[STO](settings-and-storage.md)）。
