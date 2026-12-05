## Why

複数ペインで CLI エージェントを並走させると、コンテキストスイッチ後に「どのペインで何を指示し、ゴールがどこへ向かっているか」を思い出せない。現状の `input-history` は全ペイン共通・ペイン情報なし・500件の文字列のみで、復元の手がかりにならない。

また amm は 1 つの GUI プロセスが全ペイン(ConPTY/portable-pty)を抱える。GUI を持たず、claude / codex を子プロセスとして起動・管理する別プロセスの常駐ランチャーも欲しい。設定は amm の既存プロファイル(`profiles.amm`)をそのまま使う。

## What Changes

- 新規 capability `context-recall`: ペインごとの指示履歴(時刻・ペイン・プロファイル付き)を記録し、(a) AI による自動要約(目的・現在地・次の一手)、(b) 手動ゴールメモ、(c) 全ペイン横断タイムライン を提供する。
- 新規 capability `pane-launcher`: GUI なしの常駐ランチャー(別プロセス)。既存 `SessionProfile` を読み、profile 名指定で claude / codex を子プロセス起動・一覧・停止する。Windows / macOS 対応。
- 既存 `input-history` は変更しない(別ストアとして加算的に追加)。
- 運用: GitHub Actions CI/CD は開発中に発火させず、最終工程で 1 回だけ実行する(main マージまたはリリースタグ)。

## Capabilities

### New Capabilities
- `context-recall`: 指示履歴の構造化記録、自動要約、ゴールメモ、横断タイムライン
- `pane-launcher`: プロファイル駆動の GUI なし常駐ランチャー

### Modified Capabilities
(なし)

## Impact

- `src/apps/Amm/src-tauri/src/input_history.rs` 隣に新モジュール(指示ログ)。送信経路(`commands_misc::add_to_history` 呼び出し元)にフック。
- `profile.rs` の `SessionProfile` / `resolve_profiles_path` / `effective_args` を共有(ランチャーが再利用)。必要なら共有クレート化(`src/libs/`)。
- 新バイナリ(ランチャー)追加に伴う `tauri.conf.json` / publish スクリプトの配布物更新。
- 自動要約は LLM 呼び出しを伴う。方式は design.md の未決事項。
