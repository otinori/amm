---
id: CMD
title: コマンド（プロファイル）管理と起動フロー
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/public/dialogs-command-editor.js
  - src/apps/Amm/public/dialogs-command-manager.js   # openCommandManagerDialog 他
  - src/apps/Amm/public/events-integration.js    # 起動メニュー
  - src/apps/Amm/src-tauri/src/commands_profile.rs
depends_on: [PRF, TRU, PM]
---

# 概要

「コマンド」＝プロファイル。ツールバーの **コマンド** メニューから起動し、**コマンドを管理** ダイアログで追加・編集・削除・並べ替えを行う。「コマンド」タブ（アクティブ `.amm` の内容）と「コマンドタイプ」タブ（アプリ全体のプリセット）を 1 つのダイアログにまとめ、OK 1 回で両方を確定する。

# 規則

- **CMD-01** コマンドメニュー: プロファイル一覧（クリックで 1 ペイン起動）、「コマンドを管理...」、「コマンドタイプ...」相当の入口、インポート/エクスポート。
- **CMD-02** 管理ダイアログは **working copy**（ディープコピー）を編集し、OK で `commit_profiles` と `set_command_type_presets` をまとめて確定する。キャンセルは破棄。
- **CMD-03** 編集項目: [PRF](profile-schema.md) の主要フィールド全般（名前・タイプ・実行ファイル・引数・再開・文字コード・作業ディレクトリ・自動起動数・自動送信・フォント・色・閉じる禁止・nickname 等）。
- **CMD-04** コマンドタイプのタブ: タイプごとの既定実行ファイル・引数・再開引数・色・待機パターンを編集。「既定に戻す」で `reset_command_type_presets`。
- **CMD-05** テンプレート: タイプ選択で既定値を流し込める。実行ファイル名からタイプを推定する。
- **CMD-06** 起動時に作業ディレクトリを選ぶ設定（`selectWorkingDirOnStart`）なら、ディレクトリ選択ダイアログを出し、`workingDirectory` 引数として渡す。
- **CMD-07** コマンド追加時に新しい名前を尋ねる設定（`promptNewNameOnCommandAdd`）。
- **CMD-08** 保存ファイルの操作は **ファイルメニュー**（開く... / 上書き保存 / 名前を付けて保存...）。未保存の変更は終了時に確認される（[UI](ui-shell.md)）。
- **CMD-09** 手動起動は承認ゲートを通さない（[TRU](profile-trust-autostart.md)）。自動起動は通す。

# インターフェース

Tauri: [PRF](profile-schema.md) と同じ。画面: `openCommandManagerDialog` / `renderCommandManagerDialog`。

# 既知の制約

- ダイアログ編集中に別の外部変更（ホットリロード）が入った場合の競合表示はない（OK 時に working copy で置換）。
