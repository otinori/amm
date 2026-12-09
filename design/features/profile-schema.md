---
id: PRF
title: プロファイル（.amm）のスキーマ・解決・保存
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/profile.rs
  - src/apps/Amm/src-tauri/src/commands_profile.rs
  - src/libs/amm-profile/src/lib.rs
depends_on: [STO]
---

# 概要

`.amm` は **JSON のプロファイルファイル**。ペインで起動するコマンド（セッションプロファイル）の一覧と、ファイル固有の MCP サーバー定義を持つ。アプリは常に 1 つの「アクティブ profiles ファイル」を扱い、編集はメモリ上の一覧に対して行い、保存操作で書き戻す。

# ファイル形式

```json
{ "profiles": [ <SessionProfile>... ], "mcpServers": [ <McpServerConfig>... ] }
```
- 旧形式のキー（履歴ファイルの `Entries` など）は別系統。profiles 自体は camelCase。
- 不正な JSON のときは既定の 1 プロファイルで起動を続ける。

# データモデル

## SessionProfile（camelCase）
| フィールド | 型 / 既定 | 意味 |
|---|---|---|
| name | string | 識別名（nickname の既定にもなる） |
| commandType | enum | Cmd / PowerShell / ClaudeCode / Codex / CopilotCli / AntigravityCli（macOS は Zsh 等） |
| executable | string | 実行ファイル（環境変数展開あり） |
| args | string[] | 引数 |
| resumeOnStart | bool | true で再開引数を付加（ClaudeCode/CopilotCli: `--resume`、Codex: `resume`） |
| outputEncoding | string | `SHIFT_JIS` 等。既定 UTF-8 |
| autoChcp | bool | Windows の cmd 系で chcp 65001 を自動実行 |
| waitPatterns | string[] | 入力待ち判定の追加正規表現。既定 `[>]\s*$` |
| workingDirectory | string? | 作業ディレクトリ |
| ctrlCCopyOnSelection | bool | 選択中の Ctrl+C をコピーにする |
| initialCommands | string[] | 起動直後に送る行 |
| sessionLog | string? | セッションログの出力先 |
| theme | string? | 端末テーマ |
| closeOnExit | bool | 終了時に閉じる（**自動クローズ未実装**。[PM](pane-management.md)） |
| autoStartCount | int | 起動時に自動で開くペイン数 |
| closeProhibited | bool | 閉じるを禁止（Shift で回避） |
| windowGeometry | [{index,x,y,w,h,name,maximized,workingDirectory}] | インスタンス番号ごとの位置・名前・作業ディレクトリ |
| nickname | string? | MCP 送信先名 |
| sendLineByLine | bool | 複数行を 1 行ずつ送信 |
| selectWorkingDirOnStart | bool | 起動時に作業ディレクトリを毎回選ぶ |
| promptNewNameOnCommandAdd | bool | コマンド追加時に新しい名前を尋ねる |
| autoSendOnIdle | {enabled, prompt, delayMs=3000} | [AUTO](auto-send-idle.md) |
| fontSize | int? | フォントサイズ |
| titleBarColor | string? | タイトルバー色 |
| （その他） | flatten | 未知のキーは保持（往復で失わない） |

## McpServerConfig
`name` / `type`（`stdio` \| `http`）/ `command` / `args` / `env` / `autoStart`（既定 true）/ `maxRestarts`（既定 3）/ `url` / `headers` / `skipTlsVerify`。詳細は [GW](mcp-gateway.md)。

## コマンドタイプのプリセット
CommandType ごとに既定の実行ファイル・引数・再開引数・タイトルバー色・待機パターンを持つ。利用者は上書き可能で、`command-type-presets.json`（アプリ全体設定）に保存する。`reset_command_type_presets` で既定に戻す。実行ファイル名からのタイプ推定（command type inference）もある。

# 規則

- **PRF-01** profiles ファイルの解決順: 明示引数 → macOS はバンドル `Resources/profiles.amm` → 実行ファイルと同じフォルダの `profiles.amm` → カレントディレクトリ（**システム保護領域でなければ**）、それ以外は「ドキュメント」。
- **PRF-02** 起動時に読んだ**バイト列のハッシュ**を保持し、信頼判定に使う（[TRU](profile-trust-autostart.md)）。
- **PRF-03** 保存は原子的: 一時ファイル → fsync → rename。保存後はディスクの mtime を既知値として記録する（自身の書き込みでホットリロードしない）。
- **PRF-04** ホットリロード: 300ms ごとに mtime を監視し、**2 回連続で変化を確認**（デバウンス）したら再読込。`.amm` が外部で書き換えられた場合も、メモリ上の未保存編集とは区別する。
- **PRF-05** `has_unsaved_profile_changes` は、メモリ上の一覧とディスク上の内容の差分有無を返す。終了時の確認に使う（[UI](ui-shell.md)）。
- **PRF-06** `commit_profiles` はコマンド管理ダイアログ OK 時に一覧を丸ごと置換する。`update_profile_settings` は 1 プロファイルの個別設定だけを更新する。`add_profile` は名前重複時に拒否する。
- **PRF-07** 「開く…」はアクティブ profiles ファイルを切り替える。信頼判定を通し、承認済みでなければ自動起動は保留される。
- **PRF-08** `capture_window_geometry` は現在のペインの位置・サイズを `windowGeometry` に書き込む（明示操作のみ）。
- **PRF-09** 実行ファイル解決（`resolve_executable_path`）は、環境変数展開 → パス区切りを含まなければ `safe_search_path`（**絶対パスのディレクトリのみ**、Windows は System32 を先頭、`PATHEXT` 考慮）。

# インターフェース

Tauri: `list_profiles` `add_profile` `commit_profiles` `update_profile_settings` `save_profiles_now` `save_profiles_as` `open_profiles_file` `capture_window_geometry` `has_unsaved_profile_changes` `get_active_profiles_path` `get_command_type_presets` `set_command_type_presets` `reset_command_type_presets` `get_platform`。

# セキュリティ

- `.amm` は**外部から来うる信頼できない入力**。自動起動と initialCommands の実行は信頼ゲートの後（[TRU](profile-trust-autostart.md)）。
- 実行ファイルの PATH 検索は絶対パスのみ。cmd 起動時は `NoDefaultCurrentDirectoryInExePath=1`。

# プラットフォーム差

- 保存先・既定パスは OS ごと（PRF-01）。macOS では `profiles.macos.amm` がバンドル内で `profiles.amm` として配置される。
- コマンドタイプの選択肢は OS ごとに異なる。

# 既知の制約

- `sessionLog` `theme` はプロファイルに保持されるが、利用箇所は限定的（**未確認**）。

# テスト

`profile.rs` 内ユニットテスト（解決・引数・chcp・ジオメトリ・インポート無効化）、`amm-profile` のハッシュ・信頼リスト。
