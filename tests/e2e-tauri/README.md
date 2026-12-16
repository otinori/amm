# Windows GUI 回帰テスト

デバッグビルドの amm を起動し、旧検証手順と同じく Playwright で WebView2 のメイン画面に接続します。Windows 10/11 の対話デスクトップ、WebView2 Runtime、Node.js 22 以降が必要です。amm は単一インスタンスで動くため、実行前に既存の amm を終了してください。

リポジトリのルートから実行します。

```powershell
cargo build --locked -j 2 --manifest-path src/apps/Amm/src-tauri/Cargo.toml --bin amm
npm --prefix tests/e2e-tauri ci
npm --prefix tests/e2e-tauri test
```

既定の実行ファイルは `artifacts/target/debug/amm.exe` です。ビルド先が異なる場合は `AMM_E2E_EXE` に絶対パスを指定できます。テストは一時ディレクトリに専用の `.amm` と WebView データを作り、テストで起動したプロセスを終了して後片付けします。

- 自動起動では、未承認・拒否時にペインが起動しないこと、承認後に設定数の不足分だけ起動すること、自動起動数を書き換えると再承認が必要になることを確認します。
- 再描画では、旧バージョンの保存レイアウトから ad-hoc ペインが復元されないことを確認し、ペイン追加、ズーム解除を伴う並び順リセット、フォントサイズ変更を試します。前後で共通入力欄から `cmd.exe` にコマンドを送り、ConPTY が返した計算結果を xterm の表示から確認します。
- MCP ゲートウェイでは、起動時に承認した stdio フィクスチャが起動・集約され、`tools/list` と `tools/call` が名前付きパイプ経由で通ることを確認します。
- 設定ダイアログでは、コマンドの作業コピー、エクスポートの選択とインポートのプレビュー、MCP サーバー設定の保存、CLI 登録画面、全般設定の保存とキャンセルを確認します。ファイルピッカーの操作と実際の CLI への登録は含みません。
