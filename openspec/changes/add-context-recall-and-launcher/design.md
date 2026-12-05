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

### 0. 追加の設計判断(レビュー D3〜D5, N1〜N2)
- 共有コード: `profile.rs` の純粋ロジック(プロファイル解決・信頼検証・effective_args)を共有クレート `src/libs/amm-profile` に切り出し、`windows` クレート依存を持ち込まない(別 bin に Win32 依存を伝播させず、Linux でも cargo check 可能にする)。
- 安定キー: ログ/ゴールメモは `pane_id`(再起動で変わる)ではなく `profile_name` + `slot`(同一プロファイルの起動連番)で紐付ける。
- ログ書き込み: 追記は単一ライタ+ファイルロック、切り詰めは tmp+rename で原子的に行う。
- ブロードキャストは 1 送信 = 1 イベント(宛先ペインは配列)。

### 1. 指示ログは `input-history` と別ストア(`instruction-log.jsonl`)
フィールド: `ts`, `pane_id`, `profile_name`, `nickname`, `text`。追記専用 JSONL(破損耐性・横断検索が容易)。保持は件数/日数上限で切り詰め。`input-history`(重複排除済み補完用)とは目的が違うため統合しない。

### 2. 要約は「ペイン単位の要求時生成 + キャッシュ」
トリガーは UI の「要約」ボタン/ペイン再フォーカス時。入力は直近 N 件の指示(出力ログは `session_log` 有効時のみ任意で併用)。出力は 3 項目(目的・現在地・次の一手)。結果は `ts` 付きでキャッシュし、新規指示が無ければ再生成しない(API 消費抑制)。
決定: 要約は外部送信なしの規則ベースのみ(LLM 要約は本 change のスコープ外)。直近指示の先頭・頻出語・最新指示から「目的(最初の指示)・現在地(最新指示)・次の一手(未完了と思われる直近指示)」を機械的に抽出する。キャッシュ無効化条件: 新規指示、ゴールメモ変更、プロファイル変更のいずれか。

### 3. ゴールメモはペイン/プロファイル単位の手動テキスト
`goal-notes.json` に pane 単位で保存し、ペインのタイトルバー表示+一覧ビューで閲覧・編集。ペイン終了後も profile 単位の最終メモとして残す。

### 4. 横断タイムラインは専用ビュー
全ペインの指示ログを時刻降順で表示。ペイン/プロファイルで絞り込み、要約とゴールメモを同じ行に併記。クリックで該当ペインにフォーカス。

### 5. ランチャーは別バイナリ `amm-launch`(GUI なし)
- `amm-launch attach <id>`: 常駐デーモンが保持する子の PTY へ端末を接続し入出力・リサイズ・Ctrl+C を中継する(切断しても子は継続)。
- `amm-launch run <profile> [--cwd <dir>]`: プロファイルを `profiles.amm` から解決し、`resolve_executable_path` + `effective_args` で子プロセス起動。
- `amm-launch ls` / `stop <id>`: 常駐デーモン(Named Pipe / Unix domain socket)経由で管理。
- 親(ランチャー)が単一プロセスで複数の子 CLI を保持。子の stdio は PTY(portable-pty)で、`attach` で端末に接続できる。
- Windows は Job Object、macOS はプロセスグループ(`killpg`)で子孫ごと終了。
- プロファイル解決ロジックは重複を避けるため `profile.rs` を共有クレートへ切り出すか、`amm-mcp` 同様に同一クレートの別 bin とする(後者が最小変更、推奨)。

### 6. セキュリティ方針(レビュー S1〜S4 反映)
- **S1 信頼確認**: ランチャーは `profiles.amm` を `is_path_trusted`(パス+内容ハッシュ)で検証し、未信頼・内容変更後は起動を拒否する。信頼付与は GUI の承認か `amm-launch trust <path>`(内容を表示して明示確認)のみ。デフォルトの exe 隣接ファイルは既存 amm と同じ扱い。
- **S2 管理ソケット認可**: Windows は既存 `amm-mcp` と同等の制限付き Security Attributes の Named Pipe。macOS は `0700` ディレクトリ内に `0600` の Unix domain socket を作り、接続時に peer UID(`getpeereid`)が自身と一致することを検証する。TCP は使わない。
- **S3 指示ログの機密対策**: 保存ファイルは `0600`(Windows はユーザー専用 ACL)。既定の保持は 30 日/2000 件。ログ記録の ON/OFF 設定、除外パターン(正規表現。一致した指示は記録しない)、全削除コマンドを用意する。
- **S4 要約の外部送信**: 要約は規則ベースのみで外部プロセス・ネットワークへ一切送信しない(LLM 要約はスコープ外。将来追加する場合は別 change でオプトイン+送信前プレビューを必須とする)。

### 7. 親終了時は子も必ず終了させる(方針決定)
常駐してもランチャーが落ちたら子は残さない。正常終了・強制終了・クラッシュのすべてで子孫ごと終了させる。
- Windows: 子を Job Object(`KILL_ON_JOB_CLOSE`)に入れる。親が強制終了されても OS が子孫を終了する。
- macOS: 親の強制終了では `killpg` が実行されないため、(a) 子を専用プロセスグループで起動、(b) 小さな監視役(watchdog)プロセスが親 PID の終了を `kqueue(NOTE_EXIT)` で検知して `killpg(SIGTERM→SIGKILL)` する。正常終了時は親が直接 `killpg` する。

### 8. CI 運用
開発中は GitHub Actions を発火させない(`claude/<task>` を main へ PR/マージするとき、またはリリースタグ時の 1 回のみ)。ローカルでの検証は `cargo test -j 2` 等で行う。

## Risks / Trade-offs

- 指示ログには機密テキストが含まれうる → ローカル保存のみ、要約 LLM に送る範囲を設定で制御、ログ削除コマンドを用意。
- 要約の品質/コスト → キャッシュと手動トリガーで抑制。
- ランチャーと GUI が同じ `profiles.amm` を同時書き換えするリスク → ランチャーは読み取り専用。
- macOS の watchdog 自体が先に死んだ場合 → 親が watchdog の死活も監視し、双方向で検知する。
- 本セッションは Linux 上のため `src-tauri` のビルド検証不可 → 実機(Windows/macOS)確認を最終工程に置く。

## Open Questions

(なし。要約=規則ベースのみ、ランチャー MVP=`run`/`ls`/`stop`/`attach` に決定済み)
