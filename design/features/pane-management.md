---
id: PM
title: ペイン管理
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/pty.rs
  - src/apps/Amm/src-tauri/src/mcp.rs        # open_pane / close_pane
  - src/apps/Amm/src-tauri/src/commands_misc.rs  # launch_profile_pane / rename_pane_nickname
  - src/apps/Amm/public/pane-layout.js
  - src/apps/Amm/public/pane-lifecycle.js
  - src/apps/Amm/public/events-integration.js   # 起動時のペイン補充
depends_on: [PRF, WAIT, MCP, TRU]
---

# 概要

1 つのウィンドウ内に、CLI を動かすペイン（xterm.js + pty）を複数並べる。ペインの生成・タイル配置・ズーム・状態表示・切替・クローズを担う。MDI（子ウィンドウ）ではなく、`#desk` 内の絶対配置の `div` として管理する。

# 責務 / 非責務

- 責務: pty の起動・入出力・リサイズ・終了、ペイン UI の生成と配置、状態（Running/WaitingForInput/…）の表示、ペイン一覧（切替バー）。
- 非責務: 入力待ちの判定ロジック（[WAIT](wait-detection.md)）、プロファイルの意味づけ（[PRF](profile-schema.md)）、送信（[SND](input-and-send.md)）。

# 構成要素

| 要素 | 場所 | 役割 |
|---|---|---|
| `PtyState` / `PtyEntry` | `pty.rs` | ペイン ID → {master, writer, detector, working_dir, profile_name, job_handle} |
| `spawn_pty_for_pane_with_patterns` | `pty.rs` | pty を開き CLI を起動。読み取りスレッドと無音監視スレッドを立てる |
| `open_pane` | `mcp.rs` | プロファイル解決 → pty 起動 → 参加者登録 → `amm-pane-opened` 発火 |
| `launch_profile_pane` | `commands_misc.rs` | GUI からの起動。自動起動の場合は承認ゲートを通す（[TRU](profile-trust-autostart.md)） |
| `createPane` | `pane-lifecycle.js` | ペイン DOM・xterm・各種ハンドラを作る |
| `layoutTiles` | `pane-layout.js` | 生存ペインのタイル配置 |
| `closePane` | `pane-lifecycle.js` | クローズ確認 → git ガード → 後始末 |

# データ

- 画面側ペイン: `{displayId, el, term, fitAddon, paneId, label, state, attention, nickname, profileName, slot, autoSendOnIdle, sendLineByLine, lastText, lastSelectionText, waitingSince, …}`。`panes`（配列。並び順＝タイル順・Ctrl+数字の番号）と `panesById`（Map）で保持。
- バックエンド側: `PtyEntry`（上表）。ペイン ID は UUID v4（画面側とバックエンドで共通）。

# 規則

## 生成・起動
- **PM-01** ペイン ID は UUID v4。`amm-pane-opened` で画面へ通知され、画面側は `existingPaneId` でその ID を採用する。
- **PM-02** 起動コマンドは、プロファイル指定ならプロファイルの `executable` を `resolve_executable_path`（環境変数展開 → 区切り文字なしなら**絶対パスのみ**の PATH 検索）で解決する。コマンド直接指定も同様に解決する。引数は MCP から渡されたもの、なければ `effective_args`（`resumeOnStart` なら再開引数を付加）。
- **PM-03** 作業ディレクトリの優先順位: MCP/GUI 引数 `workingDirectory` > `windowGeometry[同プロファイル生存数+1]` の値 > プロファイルの `workingDirectory`。空・未指定ならプロセスのカレントディレクトリ。環境変数（`%VAR%`）は展開する。
- **PM-04** pty の初期サイズは 100 桁 × 30 行。画面側が `fit` 後に `pty_resize` で実サイズを通知する。
- **PM-05** 出力は 4096 バイトずつ読み、プロファイルの `outputEncoding`（`SHIFT_JIS` または UTF-8。既定 UTF-8）でデコードして `pty-data` で送る。
- **PM-06** `AMM_NOTIFY_ID` はペイン ID を設定する（MCP エンドポイント作成失敗時は設定しない）。
- **PM-07** Windows で `autoChcp` かつ起動対象が cmd 系のとき、`<System32>\cmd.exe /d /s /c "<chcp.com> 65001 > nul && <元のコマンド>"` で包む。各トークンは検証付きで引用し、メタ文字を含むものは拒否する。`.cmd`/`.bat` 起動時と併せ、`NoDefaultCurrentDirectoryInExePath=1` を設定する。
- **PM-08** 同じプロファイルの起動番号（instance）は「生存している同名 nickname 参加者数 + 1」。名前変更時は再採番する。
- **PM-09** ペインのタイトル（label）は、`title` 引数 > `windowGeometry` の `name` > nickname > プロファイル名 > コマンド名 > `pane` の順。
- **PM-10** タイトルバー色は、プロファイルの `titleBarColor` > コマンドタイプの既定色（ClaudeCode `#5a3a2d` / Codex `#2d4a3a` / CopilotCli `#3a2d5a` / AntigravityCli `#2d3a5a`）。

- **PM-23** 起動時に自動生成するペインは、使用中の `.amm` の各プロファイルの `autoStartCount` に従う。承認済みの内容だけを対象とし、同じプロファイルの生存ペインが設定数に足りない分だけ起動する。前回の生存ペイン数やブラウザーの `localStorage` を使った ad-hoc ペインの復元は行わない。外部 `.amm` の承認は [TRU](profile-trust-autostart.md) に従う。
- **PM-24** ペイン登録前の PTY 出力をペイン ID ごとに一時保持し、xterm の入力ハンドラを設定した後で受信順に渡す。Windows では、この順序により ConPTY の起動時のカーソル位置問い合わせに応答できる。

## 配置・操作
- **PM-11** タイル配置: 生存ペイン数 n に対し `rows = max(1, floor(√n))`、`cols = ceil(n / rows)`。最終行はその行のペイン数で均等割り、端数は最後のセルが吸収する。停止中（Stopped）のペインは配置対象外。
- **PM-12** ズーム: 1 度に最大 1 ペイン。ズーム中は他の生存ペインを `display:none`、ズーム対象を全面に配置する。
- **PM-13** ペインはタイトルバーのドラッグ（4px 以上）で別ペインに重ねると**順序入れ替え**（ドッキング表示）。位置は保存されない。
- **PM-14** 「並び順をリセット」は、ズーム解除・`displayId` 順に並べ直し・タイル再配置・未起動の自動起動プロファイル補充（[TRU](profile-trust-autostart.md) の承認が必要）を行う。
- **PM-15** ウィンドウリサイズは 150ms デバウンスで再タイル。全ペインの `fit` → `term.refresh` → `pty_resize` を行う（リサイズ後の黒画面対策）。
- **PM-16** アクティブペインは青枠（`1px solid #7aa2ff`）。切替時に `attention` を解除し、保留中の承認を解放する（[APR](approval-hub.md)）。
- **PM-17** 切替バーはペインごとに `番号: [⚠] 状態記号 ラベル`。状態記号は Running `▶` / WaitingForInput `●` / Unknown `?` / Stopped `■`。クリックで切替、右クリックでペインメニュー、**0.6 秒長押しで共通入力欄の内容をそのペインへ送信**。
- **PM-18** ステータス行は `送信先: <アクティブのラベル> — 生存ペイン数: <n>`。

## クローズ
- **PM-19** ✕ ボタンのクローズ手順: (1) `closeProhibited` のプロファイルは Shift 押下なしなら拒否 (2) 停止中でなければ確認ダイアログ (3) git ガード（[GIT](git-integration.md)）(4) エディタ連携ファイルの削除 (5) `pty_close`（Job Object ごと終了）(6) 画面から除去・再タイル。`force`（MCP `pane/close`）は (1)〜(3) を飛ばす。
- **PM-20** `pty_close` は `PtyState::remove` でエントリを破棄し、Windows ではペインの Job Object ハンドルを閉じる（KILL_ON_JOB_CLOSE により子孫プロセスごと終了）。
- **PM-21** CLI が終了すると読み取りスレッドが EOF を検知し、検出器を Stopped にして `amm-pane-wait-state(Stopped)` と `pty-exit` を発火する。`closeOnExit` の自動クローズは**実装されていない**（既知の制約参照）。

## 名前（nickname）
- **PM-22** ペイン名の変更（✎）は、nickname を持つペインでは MCP の参加者名も変更する（`rename_pane_nickname`）。変更後、同名参加者数に基づいて instance を再採番する。

# インターフェース

- Tauri: `pty_spawn` `pty_write` `pty_resize` `pty_close` `get_pane_working_dir` `launch_profile_pane` `rename_pane_nickname`（詳細は [ARCH](../00-architecture.md)）。
- MCP: `pane/open` `pane/close`（[MCP](mcp-server.md)）。PowerShell: `Open-AmmWindow` / `Close-AmmWindow`。
- ペイン内のコンテキストメニュー（ターミナル右クリック）: 改行送信 / プロンプト再送信 / クイック送信 / クイック送信に登録 / コピー / 貼り付け / プロンプト送信 / エディタ連携 / すべて選択 / 画面クリア。タイトルバー ⋮ は「コマンド設定...」。
- タイトルバーのアイコン: ✎ 名前変更 / A フォントサイズ（9・11・13・16・20）/ 📝 エディタ連携 / 📋 エディタ連携ファイルのパスをコピー / ⛶ ズーム / ✕ 閉じる。
- ターミナルの OSC 9 通知を受けると、本文に `approval|permission` を含めば attention、そうでなければ idle としてペイン状態を強制設定する（`notify_pane_state`）。

# セキュリティ

- 実行ファイル解決は**絶対パスの PATH 要素のみ**を検索する（相対・カレント由来は無視）。Windows では System32 を先頭に検索する。
- 自動起動の起動は承認ゲートを通る（[TRU](profile-trust-autostart.md)）。手動起動（コマンドメニュー）と MCP `pane/open` は、利用者または現ユーザーの明示操作のためゲート対象外。

# プラットフォーム差

- Windows: ConPTY（`portable-pty`）。Job Object でプロセスツリーごと終了。`autoChcp` 有効。
- macOS/Unix: pty。`portable-pty` が子をセッションリーダーにするため、プロセスグループで管理。`TERM=xterm-256color` を補う。`autoChcp` は無効。

# 既知の制約・未実装

- `closeOnExit`（終了時に自動でペインを閉じる）の自動クローズ処理は実装されていない。フィールドは保存・復元される。
- `closePane` の `force=false` は、実行中セッションの確認ダイアログの非同期ブリッジ（MCP 経由）を持たない。
- ペイン位置・サイズの記憶は `windowGeometry`（[PRF](profile-schema.md)）経由の明示保存のみで、通常の並べ替えは永続化されない。
- 同名プロファイルがあるとき、起動は名前の大文字小文字無視・先頭一致の最初の 1 件で解決される。

# テスト

- `pty.rs`: Unix のプロセスグループ検証（`unix_process_group_tests`）。
- `profile.rs`: 解決・引数・chcp ラッパー（`build_chcp_wrapped_command_*`、メタ文字インジェクション検証を含む）。
- `mcp.rs`: `resolve_targets_tests`。
- Windows GUI の回帰テストは、プロファイルの自動起動とペインの再描画を実アプリで確認する。 [実行手順](../../tests/e2e-tauri/README.md)
