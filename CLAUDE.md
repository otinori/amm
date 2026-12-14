# CLAUDE.md

## 目的

amm は、複数の対話型 AI CLI（Claude Code / Copilot CLI / Codex / Gemini など）を 1 ウィンドウのペインで並走させるデスクトップアプリ。対象は Windows 10/11 と macOS（Apple Silicon）。公開リポジトリ。

## 技術スタック

Rust / Tauri v2、WebView2（Windows）・WKWebView（macOS）、xterm.js（同梱、CDN 不使用）、portable-pty。フロントエンドは素の JavaScript。

## コマンド

```sh
cargo build -j 2 --manifest-path src/apps/Amm/src-tauri/Cargo.toml
cargo test  -j 2 --manifest-path src/apps/Amm/src-tauri/Cargo.toml
```

- 配布物: `tools\build-installer-tauri.cmd`（Windows）、`tools/build-installer-tauri-macos.sh`（macOS）。出力は `artifacts/`。
- CI（Windows）: `cargo build --locked --all-targets` と `cargo test --locked --lib`、`src/libs/` の各クレートの `cargo test --locked`。
- 詳細は `docs/build.md`。

## 構成

| パス | 内容 |
|---|---|
| `src/apps/Amm/src-tauri/` | GUI 本体と内蔵 MCP サーバ。`src/bin/amm-mcp/` は CLI ブリッジ |
| `src/apps/Amm/public/` | フロントエンド。JS の読み込み順は `index.html` の記載順を保つ |
| `src/libs/` | `amm-profile`・`amm-recall`（アプリが利用）、`amm-launch`（単独） |
| `src/modules/Amm.PowerShell/` | PowerShell モジュール |
| `design/` | 機能ごとの設計書。入口は `design/README.md` |

## ワークフロー

- `main` は保護されている。`claude/<task>` ブランチから PR を出す。マージはユーザーが行う（`--admin` 不可）。
- コミットは `design:` / `impl:` / `test:` / `retro:` で始める。作者は noreply アドレス。
- 機能を変えたら、対応する `design/features/*.md` も更新する。
- 版の更新: アプリの `Cargo.toml`・`tauri.conf.json`・`Cargo.lock` を揃え、`CHANGELOG.md` に追記する。
- リリース: 版を上げて `main` にマージすると下書きが作られる。公開は人が判断する。
- 依存を変えたら `python tools/gen-third-party-notices.py` を実行する。

## 注意事項・ハマりどころ

- 公開リポジトリ。キー・トークン・個人情報・ローカルの絶対パスをコミットしない。サンプル設定ファイルも対象。
- `src/libs/` の各クレートは独自の `Cargo.lock` を持つ。`amm-profile` の依存を変えたら、アプリと `amm-launch` の lock も更新する。
- CI は Windows のみ。`amm-launch` の Unix 側は CI で確認されない。
- `tauri` と `windows` クレートは版を合わせる（ずれると `HWND` の型不一致でコンパイルできない）。
- `tools/*.sh` は実行権限（100755）と LF を保つ。失うと macOS のリリースが失敗する。
- `src/` か `tools/` を変える PR は、公開プレリリース `v<版>-prN` を自動で作る。
- 下書きリリースは GitHub のスマホアプリから公開できない。
- Unix 側のコードは手元の Windows ではビルドできない。macOS ランナーで確認する。

## 応答スタイル

- 日本語。前置きなしで結論から。短文と箇条書きを優先。
- 些細な選択はデフォルトで進める。判断に必要な前提が欠けるときだけ質問する。
- 外部に出る操作（push、公開、削除）は、実行前に影響を示して確認する。
