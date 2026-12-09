---
id: DROP
title: ファイルのドラッグ&ドロップ
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/public/events-integration.js
  - src/apps/Amm/src-tauri/src/lib.rs
  - src/apps/Amm/src-tauri/src/commands_misc.rs   # read_text_file
depends_on: [PM, SND, SEC]
---

# 概要

ウィンドウへファイルをドロップすると、ドロップ位置のペインへ**パスを挿入**する。すべてテキストファイルなら、**内容を挿入**する選択もできる。

# 規則

- **DROP-01** ドロップは Tauri のウィンドウイベントで受け、`amm-files-dropped`（`paths`, `allText`, `cssX`, `cssY`）を画面へ送る。座標から対象ペインを決める（ペイン外ならアクティブペイン）。
- **DROP-02** パスの挿入は、対象ペインのシェル種別（cmd / PowerShell / POSIX）に合わせて**引用**する。**危険な文字を含むパスは拒否**する（コマンド注入防止）。
- **DROP-03** 全ファイルがテキストなら、「パス挿入」か「内容挿入」を選ぶ。内容は `read_text_file` で読み、**1 MB 超は確認ダイアログ**を出す。
- **DROP-04** 挿入のみで**実行（Enter）はしない**。利用者が確認して送る。

# セキュリティ

ファイル名経由のコマンド注入を防ぐため、引用規則とメタ文字拒否を必須とする（[SEC](ipc-security.md)）。

# テスト

引用・拒否の判定はユニットテストあり（`commands_misc.rs` / フロント側 JS は自動テストなし）。
