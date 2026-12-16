---
id: PKG
title: ビルド・配布物・CI
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/tauri.conf.json
  - src/apps/Amm/src-tauri/tauri.windows.conf.json
  - src/apps/Amm/src-tauri/tauri.macos.conf.json
  - src/apps/Amm/src-tauri/nsis/hooks.nsh
  - src/apps/Amm/src-tauri/wix/fragments/path-environment.wxs
  - tools/
  - .github/workflows/
depends_on: []
---

# 概要

ビルド手順の詳細は `docs/build.md`。ここでは配布物の構成と CI の役割だけを定める。

# 配布物

| OS | 成果物 |
|---|---|
| Windows | `amm_{version}_x64-setup.exe`（NSIS）、`amm_{version}_x64_en-US.msi`（WiX）、self-contained 一式（`publish-tauri.cmd`） |
| macOS | `.app`（`publish-tauri-macos.sh`）、インストーラ（`build-installer-tauri-macos.sh`）。**`.dmg` 配布は未完了** |

# 構成設定

- 識別子 `com.otinori.amm`、製品名 `amm`、バージョンは `Cargo.toml` と `tauri.conf.json` を**手動で同期**（現在 1.2.1）。
- 同梱リソース: `resources/*`（Windows では除外）、`Amm.PowerShell` モジュール、`profiles.amm`（macOS は `profiles.macos.amm` を `profiles.amm` として）、`usage.md`。
- ファイル関連付け: `.amm`（Editor ロール）。
- インストーラ: NSIS は perMachine、言語は English/Japanese。**NSIS フックと WiX フラグメントでインストール先を PATH に追加**（`amm-mcp` を CLI から使うため）。
- macOS は署名なし（`signingIdentity: "-"`、アドホック）。

# 規則

- **PKG-01** ビルドは `cargo build -j 2` 推奨（並列度が高いと環境によって強制終了される）。`artifacts/` に成果物を集約（gitignore）。
- **PKG-02** CI（`ci.yml`）: `windows-latest` で `cargo build --locked --all-targets` と `cargo test --locked --lib`、`src/libs/` 3 クレートの `cargo test --locked`。ワークフローには `concurrency` を必ず付ける。
- **PKG-03** `release.yml`: バージョン算出（ubuntu）→ Windows / macOS のリリースビルド。`pr-prerelease.yml`: PR 用のプレリリース成果物。
- **PKG-04** Unix 側のコードは CI（macOS ランナー）でのみビルドされる。ローカルでは Windows 版のみ検証。
- **PKG-05** 脆弱性対応: `SECURITY.md`（Private vulnerability reporting）。dependabot（cargo / github-actions、週次）と CodeQL（rust / javascript-typescript / actions、push・PR・週次）を設定済み。
- **PKG-06** ワークフローは `permissions: contents: read` を既定とし、リリース系ジョブ（下書きを参照する `compute-version` を含む）のみ `contents: write`。アクションはコミット SHA で固定し、`persist-credentials: false`。fork と Dependabot の PR はプレリリースをビルドしない。プレリリースは `src/**` か `tools/**` を変える PR のみ（手動実行ではオープンかつマージ可能な PR を指定し、そのマージ結果からビルドする）。
- **PKG-07** `THIRD-PARTY-NOTICES.md` は `tools/gen-third-party-notices.py` で生成する。
- **PKG-08** PR のプレリリースは両 OS を同じコミットからビルドし、4 種の成果物が揃ってから公開する。再ビルドではドラフトで成果物を入れ替え、同じ PR タグがビルド元コミットを指すことを確認してから公開する。PR タグは正式リリースのタグトリガーから除外する。

# 既知の制約

- `publish-tauri.cmd` / インストーラビルドは、新リポジトリでは**未実行**（要確認）。
