## 1. 設計確定
- [x] 1.1 要約方式: 規則ベースのみに決定
- [x] 1.2 ランチャー MVP: `run`/`ls`/`stop`/`attach` に決定

## 2. context-recall: 記録
- [x] 2.1 指示ログ(JSONL、pane/profile/ts 付き)モジュールを追加し、送信経路にフックする
- [x] 2.2 保持上限・削除コマンドを実装する
- [x] 2.3 安定キー(profile+slot)、単一ライタ+ロック、tmp+rename 切り詰め
- [x] 2.4 ユニットテスト(追記・切り詰め・ブロードキャスト)

## 3. context-recall: 表示
- [x] 3.1 ゴールメモの保存とタイトルバー表示(ツールチップ)。※GUI は Linux では実行不可。JS は構文確認、Rust は stub による型検査のみ
- [x] 3.2 規則ベース要約(キャッシュ付き、無効化: 新規指示/メモ/プロファイル変更)の生成と表示
- [x] 3.3 横断タイムラインビュー(絞り込み・ペインへフォーカス)

## 4. pane-launcher
- [x] 4.1 `amm-launch` bin を追加(Unix のみ。Windows は未実装でエラー終了)
- [x] 4.2 (Unix) 子プロセス起動と常駐管理(`run`/`ls`/`stop`)と `attach`(PTY 中継・リサイズ・Ctrl+C・デタッチ)
- [ ] 4.5 `profile.rs` の純粋ロジックを共有クレートへ切り出す(※ `src/libs/amm-profile` は新規作成済み・信頼ファイル形式は GUI と互換。ただし `profile.rs` 側を同クレートへ置換する作業は未実施=ロジックが一部重複)
- [x] 4.3 (Unix/Linux 検証済) 子孫ごとの終了。Windows Job Object は未実装
- [ ] 4.4 配布物(publish スクリプト・インストーラ)への同梱

## 5. セキュリティ
- [x] 5.1 ランチャーの信頼検証(`is_path_trusted` 再利用)と `amm-launch trust` を実装する
- [x] 5.2 (Unix) 管理 IPC の認可(0700 ディレクトリ+0600 UDS+peer UID 検証)。Windows の制限付き Named Pipe は未実装
- [x] 5.3 指示ログ・ゴールメモのファイル権限、保持上限(30日/2000件)、除外パターン、全削除コマンド
- [ ] 5.4 要約が外部送信しないことの担保(`amm-recall` はネットワーク/プロセス依存なしの純粋クレート。専用テストは未作成)
- [ ] 5.5 親終了で子も終了: watchdog 方式は Linux で検証済み(daemon を kill -9 → 子孫と watchdog が 3 秒以内に全消滅)。macOS 実機検証・Windows Job Object(KILL_ON_JOB_CLOSE)は未実施
- [ ] 5.6 セキュリティ観点のテスト(未信頼/改ざん/他ユーザー接続/除外パターン)

## 6. 検証・リリース
- [ ] 6.1a Windows 実機で動作確認(本セッションの Linux では src-tauri をビルド不可)
- [ ] 6.1b macOS 実機で動作確認(watchdog の強制終了検証を含む)
- [ ] 6.1c 受け入れ基準: 要約生成 1 秒以内、ログ上限 30日/2000件、親強制終了後 3 秒以内に子が全消滅
- [ ] 6.2 `input-history` / 既存ペイン機能の回帰確認
- [ ] 6.3 docs(`usage.md`、`docs/build.md`)と CHANGELOG を更新(CHANGELOG は更新済み、usage.md/build.md は未)
- [ ] 6.4 **最終工程: GitHub Actions CI/CD を 1 回だけ実行する**(main マージまたはリリースタグ時)。開発中は発火させない
