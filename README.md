# amm

[![CI](https://github.com/otinori/amm/actions/workflows/ci.yml/badge.svg)](https://github.com/otinori/amm/actions/workflows/ci.yml)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

**複数の AI エージェント CLI を 1 つのウィンドウで並走させ、共通の入力欄から操作する** Windows ネイティブのアプリです。Claude Code / GitHub Copilot CLI / OpenAI Codex CLI / Gemini CLI などの対話型 CLI を、ペインとして並べて動かします。

> **状態**: v1.2.1。

## 何ができるか

- 単一ウィンドウ内の複数ペインで、複数の CLI を同時に動かす。
- 共通入力欄から、選択中のペインまたは全ペインへ一斉送信する（履歴・クイック送信付き）。
- 各ペインの「入力待ち」「許可待ち」を検出し、切替バー・トレイ・通知で知らせる。
- 各 CLI の許可要求を 1 か所に集約して、許可・拒否する（承認ハブ）。
- MCP サーバーを内蔵し、`amm-mcp` 経由で他の AI クライアントからペインを操作する。外部 MCP サーバーを束ねて公開するゲートウェイも持つ。
- PowerShell モジュール（`Amm.PowerShell`）で、スクリプトからペインの起動・送信・完了待ちを自動化する。
- ペインごとに外部エディタを紐付け、上書き保存でプロンプトを送信する。
- ペインを閉じるときに、未コミットの git 変更を確認する。
- `.amm` プロファイルで、起動コマンドや構成を保存・共有する。

## 配布物

| ファイル | 役割 |
|---|---|
| `amm`（`amm.exe`） | GUI 本体（Tauri v2 / Rust、WebView2 または WKWebView、xterm.js） |
| `amm-mcp`（`amm-mcp.exe`） | MCP stdio ブリッジ / CLI / REPL |
| `Amm.PowerShell` | PowerShell 連携モジュール |

## 対応環境

| OS | 状況 |
|---|---|
| Windows 10 / 11 | 正式対応（WebView2 ランタイムが必要。Edge 入りの環境では通常インストール済み） |
| macOS | 主要機能を Apple Silicon 実機で確認済み。`.dmg` 配布は未完了 |
| Linux | 未対応 |

## クイックスタート

### ビルドして起動する

Rust ツールチェインが必要です。

```cmd
cargo build -j 2 --manifest-path src\apps\Amm\src-tauri\Cargo.toml
artifacts\target\debug\amm.exe
```

### 配布物・インストーラを作る

```cmd
tools\publish-tauri.cmd            REM → artifacts/publish/tauri-windows/out/
tools\build-installer-tauri.cmd    REM → artifacts/packages/tauri-windows/ (NSIS + MSI)
```

macOS は `tools/publish-tauri-macos.sh` / `tools/build-installer-tauri-macos.sh` を使います。詳細は [`docs/build.md`](docs/build.md) を参照してください。

### 使い始める

1. `amm` を起動し、**コマンド** メニューから CLI を選んでペインを開く。
2. 画面下の共通入力欄に入力して送信する。
3. 他の AI クライアントから使う場合は、ツールバーの「CLI への MCP / フック登録」で `amm-mcp` を登録する。

操作の全体は [使い方ガイド](docs/manual/user-guide/usage.md) を参照してください。

## セキュリティ

amm は、利用者の指示で任意のコマンドを起動するツールです。外部から入手した `.amm` やインポートファイルは、内容を確認してから使ってください。

- 外部から開いた `.amm` の自動起動は、内容ハッシュによる承認が必要です。
- 取り込んだプロファイル / MCP サーバーは、自動起動を無効化した状態で取り込みます。
- 内蔵 MCP サーバーへの接続は、同一ユーザーのみに限定しています。

脆弱性の報告方法は [`SECURITY.md`](SECURITY.md) を参照してください。公開 Issue には書かないでください。

## リポジトリ構成

```
amm/
├── src/
│   ├── apps/Amm/                  GUI 本体 + amm-mcp（Rust / Tauri v2）
│   ├── libs/                      amm-profile / amm-recall / amm-launch
│   └── modules/Amm.PowerShell/    PowerShell モジュール
├── tools/                         配布物・インストーラ生成、ライセンス一覧の生成
├── design/                        機能設計書（コードから起こした現状仕様）
├── docs/                          ビルド手順・使い方ガイド
└── .github/                       CI / リリース / 依存更新 / CodeQL
```

## ドキュメント

| ドキュメント | 内容 |
|---|---|
| [`docs/manual/user-guide/usage.md`](docs/manual/user-guide/usage.md) | 使い方（メニュー・キー操作・`.amm` スキーマ・MCP 連携） |
| [`docs/build.md`](docs/build.md) | ビルド・テスト・配布物の作成 |
| [`design/README.md`](design/README.md) | 機能設計書の入口 |
| [`CHANGELOG.md`](CHANGELOG.md) | 変更履歴 |
| [`SECURITY.md`](SECURITY.md) | 脆弱性の報告 |
| [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) | 第三者ソフトウェアの帰属表示 |

## ライセンス

[Apache License 2.0](LICENSE)。第三者ソフトウェアのライセンスは [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) と [`NOTICE`](NOTICE) を参照してください。
