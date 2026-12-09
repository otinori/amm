---
id: TRU
title: 信頼確認と自動起動の承認ゲート
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/profile.rs
  - src/apps/Amm/src-tauri/src/commands_profile.rs
  - src/apps/Amm/src-tauri/src/commands_misc.rs   # launch_profile_pane
  - src/libs/amm-profile/src/lib.rs
depends_on: [PRF, SEC]
---

# 概要

外部から渡された `.amm` を開いただけで、任意のコマンドが勝手に実行されるのを防ぐ。**内容ハッシュで承認済みかを判定**し、未承認なら起動前にコマンド一覧を利用者へ見せて同意を得る。

# 責務 / 非責務

- 責務: 信頼リストの管理、起動時の確認、自動起動（`autoStartCount`）の承認ゲート。
- 非責務: 手動の「コマンドメニューから起動」と MCP `pane/open` は、利用者または同一ユーザーの明示操作のためゲートしない。

# データ

`trusted-profiles.json`: `[{ "path": "<絶対パス>", "content_hash": "sha256:<hex>" }]`。旧 16 桁 FNV 形式は不一致になるので 1 回だけ再確認される。GUI と `amm-launch` は同じファイルを共有する。

# 規則

- **TRU-01** 信頼判定は「パス + 内容ハッシュ」が一致するかで行う。パスだけ・ハッシュだけでは信頼しない。内容が変われば再確認。
- **TRU-02** 判定に使うのは、起動時に読んだ**同じバイト列**のハッシュ（読み直した別内容を信頼しない）。承認の記録は `mark_trusted_if_hash`（期待ハッシュと現在のディスクが一致する場合のみ）。
- **TRU-03** 起動時、未承認ならフロントへ `check_pending_untrusted_autostart` の結果（パス・コマンド一覧・フィンガープリント・ディスクハッシュ）を渡し、確認ダイアログで表示する。表示文字列はエスケープされる（`display_escaped`）。
- **TRU-04** 承認（`confirm_untrusted_autostart`）すると信頼リストへ追記され、保留が解除される。拒否時は自動起動を行わない（アプリ自体は起動する）。
- **TRU-05** ペイン単位の承認ゲート `PaneAutostartGate`: 自動起動で開くペインの「コマンド行・フィンガープリント」を `pane_autostart_lines` で作り、`launch_profile_pane(auto_start=true)` は**未承認ならエラー**で拒否する。承認は `approve_pane_autostart`。
- **TRU-06** `topUpAutoStartPanes({interactive})`: 起動直後は `interactive:false`（確認なしで、承認済みのものだけ）。「並び順をリセット」では `interactive:true`（必要なら承認ダイアログを出す）。
- **TRU-07** インポートされたプロファイルは無効化される（`autoStartCount=0`、`autoSendOnIdle.enabled=false`、MCP `autoStart=false`）。詳細は [IMP](command-import-export.md)。
- **TRU-08** `amm-launch trust` で GUI と同じ信頼リストに追加できる。信頼されていない `.amm` を `amm-launch run` は拒否する（[LCH](amm-launch.md)）。

# インターフェース

`check_pending_untrusted_autostart` `confirm_untrusted_autostart` `pane_autostart_status` `approve_pane_autostart` `launch_profile_pane`。

# セキュリティ

- 差し替え対策: 判定と使用を同一読み取りで行う（TOCTOU 回避）。
- 確認ダイアログは、実行されるコマンド（実行ファイル・引数・作業ディレクトリ・初期コマンド）をそのまま見せる。

# 既知の制約

- 手動起動と MCP `pane/open` はゲート対象外（意図した設計。同一ユーザーのパイプ越しの操作は、すでに同ユーザー権限で任意実行できるため）。

# テスト

`amm-profile`（ハッシュ・信頼リスト・`mark_trusted_if_hash`）、`profile.rs`（`pane_autostart_*`）。
