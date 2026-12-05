## Context

調査結果(2026-12-05):
- `input_history.rs`: 全ペイン共通の `VecDeque<String>`、完全重複排除、500件、`history.json`。ペイン/時刻/プロファイル情報なし。
- `SessionProfile`(`profile.rs`): executable/args/command_type/working_directory/nickname/initial_commands 等を持つ。`resolve_profiles_path` / `load_profiles` / `effective_args` / `resolve_executable_path` が再利用可能。
- `pty.rs`: `portable-pty` でペイン生成。`PtyEntry` は profile_name を保持。Job Object による kill-on-close は Windows のみ。
- `amm-mcp` は GUI 内蔵 Named Pipe サーバへの薄いブリッジ(別バイナリ前例あり)。

## Goals / Non-Goals

**Goals:** ペイン単位の指示履歴と要約・ゴールメモ・横断タイムライン。GUI なしランチャーが既存プロファイルで claude/codex を起動。Windows+macOS。
**Non-Goals:** `input-history` の置換、ランチャーからの完全な GUI 機能(分割レイアウト等)、Linux 対応、ACP/A2A(別 change)。

## Decisions

### 1. 指示ログは `input-history` と別ストア(`instruction-log.jsonl`)
フィールド: `ts`, `pane_id`, `profile_name`, `nickname`, `text`。追記専用 JSONL(破損耐性・横断検索が容易)。保持は件数/日数上限で切り詰め。`input-history`(重複排除済み補完用)とは目的が違うため統合しない。

### 2. 要約は「ペイン単位の要求時生成 + キャッシュ」
トリガーは UI の「要約」ボタン/ペイン再フォーカス時。入力は直近 N 件の指示(出力ログは `session_log` 有効時のみ任意で併用)。出力は 3 項目(目的・現在地・次の一手)。結果は `ts` 付きでキャッシュし、新規指示が無ければ再生成しない(API 消費抑制)。
未決: 要約に使う LLM(a: ユーザー設定の Anthropic API キー / b: 既存の claude CLI を `-p` で 1 発呼ぶ / c: ローカル規則ベースの簡易要約のみ)。推奨は b(追加の認証設定が不要)。

### 3. ゴールメモはペイン/プロファイル単位の手動テキスト
`goal-notes.json` に pane 単位で保存し、ペインのタイトルバー表示+一覧ビューで閲覧・編集。ペイン終了後も profile 単位の最終メモとして残す。

### 4. 横断タイムラインは専用ビュー
全ペインの指示ログを時刻降順で表示。ペイン/プロファイルで絞り込み、要約とゴールメモを同じ行に併記。クリックで該当ペインにフォーカス。

### 5. ランチャーは別バイナリ `amm-launch`(GUI なし)
- `amm-launch run <profile> [--cwd <dir>]`: プロファイルを `profiles.amm` から解決し、`resolve_executable_path` + `effective_args` で子プロセス起動。
- `amm-launch ls` / `stop <id>`: 常駐デーモン(Named Pipe / Unix domain socket)経由で管理。
- 親(ランチャー)が単一プロセスで複数の子 CLI を保持。子の stdio は PTY(portable-pty)で、`attach` で端末に接続できる。
- Windows は Job Object、macOS はプロセスグループ(`killpg`)で子孫ごと終了。
- プロファイル解決ロジックは重複を避けるため `profile.rs` を共有クレートへ切り出すか、`amm-mcp` 同様に同一クレートの別 bin とする(後者が最小変更、推奨)。

### 6. CI 運用
開発中は GitHub Actions を発火させない(`claude/<task>` を main へ PR/マージするとき、またはリリースタグ時の 1 回のみ)。ローカルでの検証は `cargo test -j 2` 等で行う。

## Risks / Trade-offs

- 指示ログには機密テキストが含まれうる → ローカル保存のみ、要約 LLM に送る範囲を設定で制御、ログ削除コマンドを用意。
- 要約の品質/コスト → キャッシュと手動トリガーで抑制。
- ランチャーと GUI が同じ `profiles.amm` を同時書き換えするリスク → ランチャーは読み取り専用。
- 本セッションは Linux 上のため `src-tauri` のビルド検証不可 → 実機(Windows/macOS)確認を最終工程に置く。

## Open Questions

1. 要約 LLM 方式(上記 2 の a/b/c)
2. `attach` の端末 UI をどこまで作るか(MVP は `run`/`ls`/`stop` のみで可)
