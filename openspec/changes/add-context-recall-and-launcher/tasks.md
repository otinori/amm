## 1. 設計確定
- [ ] 1.1 要約 LLM 方式(API キー / claude CLI -p / 規則ベース)を決定する
- [ ] 1.2 ランチャーの MVP 範囲(`run`/`ls`/`stop`、`attach` の要否)を決定する

## 2. context-recall: 記録
- [ ] 2.1 指示ログ(JSONL、pane/profile/ts 付き)モジュールを追加し、送信経路にフックする
- [ ] 2.2 保持上限・削除コマンドを実装する
- [ ] 2.3 ユニットテスト(追記・切り詰め・ブロードキャスト)

## 3. context-recall: 表示
- [ ] 3.1 ゴールメモの保存とタイトルバー表示
- [ ] 3.2 自動要約(キャッシュ付き)の生成と表示
- [ ] 3.3 横断タイムラインビュー(絞り込み・ペインへフォーカス)

## 4. pane-launcher
- [ ] 4.1 `amm-launch` bin を追加(`profile.rs` 再利用、プロファイル解決)
- [ ] 4.2 子プロセス起動と常駐管理(`run`/`ls`/`stop`)
- [ ] 4.3 子孫ごとの終了(詳細は 5.5)
- [ ] 4.4 配布物(publish スクリプト・インストーラ)への同梱

## 5. セキュリティ
- [ ] 5.1 ランチャーの信頼検証(`is_path_trusted` 再利用)と `amm-launch trust` を実装する
- [ ] 5.2 管理 IPC の認可(Windows: 制限付き Named Pipe / macOS: 0700+0600 UDS + peer UID 検証)
- [ ] 5.3 指示ログ・ゴールメモのファイル権限、保持上限(30日/2000件)、除外パターン、全削除コマンド
- [ ] 5.4 LLM 要約のオプトイン、送信前プレビュー、既定は規則ベース要約
- [ ] 5.5 親終了で子も終了: Windows Job Object(KILL_ON_JOB_CLOSE)、macOS watchdog+killpg(強制終了時の実機検証含む)
- [ ] 5.6 セキュリティ観点のテスト(未信頼/改ざん/他ユーザー接続/除外パターン)

## 6. 検証・リリース
- [ ] 6.1 Windows / macOS 実機で動作確認(本セッションの Linux では src-tauri をビルド不可)
- [ ] 6.2 `input-history` / 既存ペイン機能の回帰確認
- [ ] 6.3 docs(`usage.md`、`docs/build.md`)と CHANGELOG を更新
- [ ] 6.4 **最終工程: GitHub Actions CI/CD を 1 回だけ実行する**(main マージまたはリリースタグ時)。開発中は発火させない
