---
id: ARCH
title: 全体アーキテクチャ
status: implemented
platforms: [windows, macos]
sources: [src/apps/Amm/src-tauri/src/lib.rs, src/apps/Amm/src-tauri/tauri.conf.json, src/apps/Amm/public/index.html]
depends_on: []
---

# 概要

amm は、Claude Code / Codex / Copilot CLI / Gemini 系などの対話型 CLI を **単一ウィンドウ内の複数ペイン**で並走させ、共通入力欄・MCP・フックで制御する、デスクトップアプリです。Windows が正式対応、macOS は主要機能を実機確認済み、Linux は未対応です。

# 配布物と実行ファイル

| 実行ファイル | 実体 | 役割 |
|---|---|---|
| `amm`（`amm.exe`） | `src/apps/Amm/src-tauri`（Rust, Tauri v2 + WebView2/WKWebView + xterm.js） | GUI 本体。pty 管理・MCP サーバー・ゲートウェイを内蔵 |
| `amm-mcp`（`amm-mcp.exe`） | 同クレートの `src/bin/amm-mcp/` | MCP stdio ブリッジ / CLI / REPL / フック用コマンド。GUI の IPC サーバーへの薄いクライアント |
| `amm-launch` | `src/libs/amm-launch` | GUI なしの常駐ランチャー。GUI とは未接続（[LCH](features/amm-launch.md)） |
| `Amm.PowerShell` | `src/modules/Amm.PowerShell` | PowerShell スクリプトモジュール（コンパイル不要） |
| ライブラリ | `src/libs/amm-profile`、`amm-recall` | 信頼リスト・ランチャー用プロファイル / 文脈の復元の純ロジック |

# プロセスとスレッド

```
┌───────────────────────── amm (1 プロセス) ─────────────────────────┐
│ WebView（フロントエンド: public/*.js, xterm.js）                     │
│    ▲ invoke（Tauri コマンド）   ▲ listen（イベント）                 │
│ Rust バックエンド                                                   │
│  ├ pty.rs        ペインごとに pty + 読み取りスレッド + 無音監視スレッド │
│  ├ mcp.rs        IPC サーバー（tokio タスク / 接続ごと）              │
│  ├ gateway.rs    外部 MCP サーバーの子プロセス / HTTP 接続            │
│  ├ commands_*.rs Tauri コマンド                                      │
│  ├ commands_profile.rs  プロファイルのホットリロード監視スレッド(300ms) │
│  └ editor_bridge.rs     エディタ連携ファイル監視スレッド(250ms/ペイン)  │
└─────────────────────────────────────────────────────────────────────┘
        ▲ 名前付きパイプ(Windows) / Unix ソケット(macOS)
   amm-mcp / Amm.PowerShell / CLI フック（別プロセス）
```

# 起動シーケンス（`lib.rs::run`）

1. macOS のみ: ログインシェルから `PATH` を取り込む（`fix_macos_path_env`、`-lc`。`-ilc` は不具合のため使わない）。
2. 引数解析: 位置引数は profiles ファイルのパス 1 つだけ。`--` 始まりはエラー終了。
3. `resolve_profiles_path` → `load_profiles_with_hash`（**読んだバイト列のハッシュ**を同時に得る）。JSON が不正なら既定の 1 プロファイルで続行。
4. `GatewayManager` を構築（グローバル `mcp-servers.json` + ファイル内 `mcpServers`）。
5. Tauri ビルダーで状態を登録: `PtyState` / `McpState` / `GatewayManager` / `ProfilesState` / `ApprovalBroker` / `PendingUntrustedAutostart` / `PaneAutostartGate` / `InputHistory` / `RecallState` / `TrayState` / `EditorBridgeState`。プラグイン: single-instance / notification / dialog。
6. `setup`: WebView キャッシュのバージョン検査 → MCP サーバー起動 → ホットリロード監視 → **信頼判定**（[TRU](features/profile-trust-autostart.md)）→ トレイ → （Windows）システムメニュー → ドロップハンドラ。
7. フロント起動後、`topUpAutoStartPanes({interactive:false})` で自動起動ペインを補充（未承認なら保留）。

二重起動は禁止（single-instance）。2 つ目の起動は既存ウィンドウを前面化する。

# フロントエンド構成

`public/index.html` が classic script を **この順で**読み込む（同一グローバルスコープ。順序を変えない）。

| ファイル | 責務 |
|---|---|
| `pane-layout.js` | ペイン配列・タイル配置・ズーム・状態表示・トレイ連動・自動送信タイマー・切替バー |
| `pane-lifecycle.js` | `createPane` / `closePane` / git ガード |
| `send-helpers.js` | 送信テキスト取得・行ごと送信・送信先解決 |
| `dialogs-quick-stats.js` | モーダル基盤・コンテキストメニュー・クイック送信登録・ペインメニュー |
| `command-arguments.js` | コマンド引数の表示・入力変換 |
| `dialogs-import-export.js` | プロファイルと MCP サーバー定義のインポート・エクスポート |
| `dialogs-mcp-gateway.js` | MCP サーバーの追加・編集・状態表示 |
| `dialogs-cli-registration.js` | CLI への MCP とフックの登録 |
| `dialogs-command-editor.js` | コマンドの追加・編集とプリセットの適用 |
| `dialogs-command-manager.js` | コマンド一覧・コマンドタイプの管理とペイン固有の設定 |
| `dialogs-general-settings.js` | 送信書式・クイック送信・エディタ連携の全般設定 |
| `dialogs-recall.js` | 文脈の復元ダイアログ・指示の記録 |
| `input-history.js` | 共通入力欄のキー処理・履歴ドロップダウン |
| `events-integration.js` | バックエンドイベントの受信・ドロップ・メニュー・承認オーバーレイ・終了フロー・起動処理 |

CSP は `default-src 'self'`、インラインスクリプト不可（`tauri.conf.json`）。

# バックエンド ⇔ フロントエンドのイベント

| イベント | 発火元 | 主な内容 | 受信側の動作 |
|---|---|---|---|
| `pty-data` | pty 読み取りスレッド | `{paneId, data}` | xterm へ書き込み |
| `pty-exit` | 同 | `{paneId}` | 状態を Stopped に |
| `amm-pane-wait-state` | 状態変化時 | `{paneId, state, hasAttention}` | 表示更新・通知・自動送信（[WAIT](features/wait-detection.md)） |
| `amm-pane-opened` | `mcp::open_pane` | ペイン設定一式 | ペイン UI を生成（[PM](features/pane-management.md)） |
| `amm-pane-close-requested` | `pane/close` | `{paneId, force}` | `closePane` |
| `amm-inject-message` | `send_message` | `{sessionId, message}` | 入力待ちペインへ送信 |
| `amm-approval-requested` | `amm/approval` | `{token}` | 承認オーバーレイ更新（[APR](features/approval-hub.md)） |
| `tray-jump-pane` / `tray-jump-pane-maximize` | トレイ操作 | `{paneId}` | ペインへ移動（/最大化） |
| `amm-editor-bridge-send` | エディタ監視 | `{paneId, text, postSendAction}` | 送信と後処理（[EDT](features/editor-integration.md)） |
| `amm-system-menu-clicked` | Windows システムメニュー | アクション名 | `runSystemMenuAction` |
| `amm-files-dropped` | ウィンドウのドロップ | `{paths, allText, cssX, cssY}` | [DROP](features/file-drop.md) |

# Tauri コマンドの機能別対応表

| 機能 | コマンド |
|---|---|
| ペイン / pty | `pty_spawn` `pty_write` `pty_resize` `pty_close` `get_pane_working_dir` `notify_pane_state` `rename_pane_nickname` `launch_profile_pane` |
| プロファイル | `list_profiles` `add_profile` `commit_profiles` `update_profile_settings` `save_profiles_now` `save_profiles_as` `open_profiles_file` `capture_window_geometry` `has_unsaved_profile_changes` `get_active_profiles_path` `get_command_type_presets` `set_command_type_presets` `reset_command_type_presets` `get_platform` |
| 信頼 / 承認ゲート | `check_pending_untrusted_autostart` `confirm_untrusted_autostart` `pane_autostart_status` `approve_pane_autostart` |
| インポート/エクスポート | `export_profiles_list_to_path` `preview_import_profiles` `merge_profiles_into_list` `export_mcp_servers_to_path` `preview_import_mcp_servers` `merge_mcp_servers_list` `pick_*` |
| 送信 / 書式 | `filter_text_for_send` `get_format_settings` `set_format_settings` `strip_ansi_text` |
| 履歴 / クイック送信 | `add_to_history` `get_recent_history` `get_quick_prompts` `set_quick_prompts` `register_quick_prompt` `quick_prompt_label_suggestion` |
| 承認 | `list_approvals` `resolve_approval` `release_approval_on_activate` |
| MCP / ゲートウェイ | `gateway_server_infos` `list_global_mcp_servers` `list_file_mcp_servers` `save_global_mcp_servers` `save_file_mcp_servers` `get_mcp_exe_path` `mcp_*` `hook_*` |
| エディタ | `get_editor_settings` `set_editor_settings` `editor_link_open` `editor_link_copy_path` `editor_bridge_cleanup` `pick_editor_exe_path` |
| git | `git_repo_root` `git_status_short` `git_commit` `git_push` |
| トレイ / 通知 | `flash_window` `set_tray_tooltip` `update_tray_sessions` `show_attention_notification` `read_text_file` |
| 文脈の復元 | `recall_record` `recall_timeline` `recall_groups` `recall_set_goal` `recall_clear_all` |

# IPC（外部プロセスとの接続）

| 用途 | Windows | macOS |
|---|---|---|
| MCP / 承認 / 通知 | 名前付きパイプ `\\.\pipe\amm-mcp-<USERNAME>`（`AMM_MCP_PIPE_NAME` で上書き） | Unix ソケット `<tmp>/amm-mcp-<uid>/mcp.sock`（`AMM_MCP_SOCKET_PATH` で上書き） |
| ランチャー | `\\.\pipe\amm-launch-<USERNAME>` | `$XDG_RUNTIME_DIR` または `<tmp>` の `amm-launch-<uid>/sock` |

プロトコルは **改行区切りの JSON-RPC 2.0**（MCP `2024-11-05`）。詳細は [MCP](features/mcp-server.md)、信頼境界は [SEC](features/ipc-security.md)。

# 実行時環境変数（amm がペインへ渡すもの）

| 変数 | 値 | 用途 |
|---|---|---|
| `AMM_NOTIFY_ID` | ペイン ID（pty 起動時に設定。**MCP エンドポイント作成失敗時は設定しない**） | フックが `amm/notify` / `amm/approval` で自ペインを識別 |
| `TERM` | `xterm-256color`（macOS/Unix で未設定のときのみ） | 端末種別 |
| `NoDefaultCurrentDirectoryInExePath` | `1`（Windows で cmd 経由起動のときのみ） | カレントディレクトリ内の実行ファイルを拾わない |

# 横断する設計方針

- **信頼しない入力**: 外部から来る `.amm`、インポートファイル、ドロップされたパス、IPC の相手は、すべて検証してから使う（[SEC](features/ipc-security.md)）。
- **読んだバイト列で判断する**: 信頼判定と使用を同じ読み取り結果で行う（差し替え対策）。
- **永続化は原子的に**: 一時ファイル + rename（プロファイル・ゲートウェイ設定・指示ログ）。
- **子プロセスは親と運命を共にする**: Windows は Job Object（KILL_ON_JOB_CLOSE）、Unix はプロセスグループ、`amm-launch` は watchdog。
- **プラットフォーム差は `cfg` で分離**し、保存先は `app_data_base_dir()` に集約。

# 既知の制約

- Linux は GUI を含め未対応。
- 一部のソースコメントに旧 .NET 版との対応関係（「ポート」「parity」）の記述が残る。実装は Rust のみ。
