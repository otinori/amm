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
- [x] 4.1 `amm-launch` bin(Unix/Windows)。Windows は windows-gnu ターゲットでコンパイル確認のみ
- [x] 4.2 子プロセス起動と常駐管理(`run`/`ls`/`stop`)と `attach`(PTY 中継・リサイズ・Ctrl+C・デタッチ)。Unix は Linux で動作確認、Windows は未実行
- [x] 4.5 信頼確認ロジックを共有クレート `src/libs/amm-profile` へ切り出し、GUI の `profile.rs` はそれへ委譲(GUI と `amm-launch` が同一の trusted-profiles.json を使う)
- [x] 4.3 子孫ごとの終了(Unix: killpg / Windows: ネストした Job Object)。Linux で検証済み、Windows は未実行
- [x] 4.4 配布物への同梱: `tools/publish-tauri.cmd` / `publish-tauri-macos.sh` が `amm-launch` をビルドし、flat out と `src-tauri/resources`(bundle.resources 経由でインストーラへ)へ配置。※インストーラ内の実際の同梱は実機未確認

## 5. セキュリティ
- [x] 5.1 ランチャーの信頼検証(`is_path_trusted` 再利用)と `amm-launch trust` を実装する
- [x] 5.2 管理 IPC の認可(Unix: 0700 ディレクトリ+0600 UDS+peer UID 検証 / Windows: 現在ユーザー限定 DACL+リモート拒否+FIRST_PIPE_INSTANCE。Windows は未実行)
- [x] 5.3 指示ログ・ゴールメモのファイル権限、保持上限(30日/2000件)、除外パターン、全削除コマンド
- [x] 5.4 要約が外部送信しないことの担保(`amm-recall/tests/no_external_send.rs` が依存クレートとネットワーク/プロセス API の使用を検査)
- [x] 5.5 親終了で子も終了: Unix は watchdog(自動テスト `tests/lifecycle.rs`: daemon を SIGKILL → 3 秒以内に子孫全消滅)、Windows は Job Object(KILL_ON_JOB_CLOSE)。macOS/Windows 実機検証は 6.1a/6.1b
- [x] 5.6 セキュリティテスト(未信頼・改ざん・除外パターン・ファイル権限・ソケット権限・symlink 拒否・同一ユーザー判定は自動テスト済み。他ユーザーからの実接続は単一ユーザー環境では試験不可)

## 6. 検証・リリース
- [ ] 6.1a Windows 実機で動作確認(本セッションの Linux では src-tauri をビルド不可)
- [ ] 6.1b macOS 実機で動作確認(watchdog の強制終了検証を含む)
- [x] 6.1c 受け入れ基準(Linux): 要約 1 秒以内(テスト済み)、ログ上限 30日/2000件(テスト済み)、親 SIGKILL 後 3 秒以内に子孫全消滅(テスト済み)
- [ ] 6.2 `input-history` / 既存ペイン機能の回帰確認
- [x] 6.3 docs(`usage.md` §12/§13、`docs/build.md`)と CHANGELOG を更新
- [ ] 6.4 **最終工程: GitHub Actions CI/CD を 1 回だけ実行する**(main マージまたはリリースタグ時)。開発中は発火させない
