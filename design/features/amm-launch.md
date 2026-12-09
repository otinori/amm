---
id: LCH
title: 常駐ランチャー amm-launch
status: experimental
platforms: [windows, macos]
sources:
  - src/libs/amm-launch/src/{proto,daemon,client,sock,watchdog}.rs
  - src/libs/amm-launch/src/platform_*.rs
  - src/libs/amm-profile/src/lib.rs
depends_on: [TRU, SEC]
---

# 概要

GUI なしで CLI を pty 上に常駐起動するデーモン。クライアントから `run` / `ls` / `stop` / `attach` できる。tmux 的に使う想定。**現状 GUI（amm）とは接続されていない**（独立した実験的機能）。

# コマンド

`amm-launch run <profile> [--profiles <path>] [--cwd <dir>]` / `ls` / `stop <id>` / `attach <id>` / `trust <path>` / `daemon`（デーモン本体）/ `shutdown`。

# プロトコル

- 制御: **1 行 1 JSON**。`Request` = `Run{profile, profiles_path, cwd?}` / `Ls` / `Stop{id}` / `Attach{id, rows, cols}` / `Shutdown`。`Response` = `{ok, error?, id?, items[{id, profile, pid, alive}]}`。
- Attach 後のストリーム: フレーム = 1 バイト種別 + u32 BE 長 + 本体。種別: `F_DATA`(0) / `F_RESIZE`(1, rows u16 + cols u16) / `F_DETACH`(2) / `F_EXIT`(3, デーモン→クライアント)。1 フレーム最大 **1 MiB**。

# 規則

- **LCH-01** 接続端点: Windows は名前付きパイプ `amm-launch-<USERNAME>`、Unix はソケット（`$XDG_RUNTIME_DIR` または tmp の uid 専用ディレクトリ、0700）。相手検証は [SEC](ipc-security.md) と同方針。
- **LCH-02** `run` は **信頼済み**の `.amm` のみ受け付ける。判定と読み込みは**同一読み取り**（`load_profiles_once`）。信頼リストは GUI と共有（[TRU](profile-trust-autostart.md)）。
- **LCH-03** 起動は `amm-profile` の `resolve_executable` / `effective_args`、作業ディレクトリは `--cwd` > プロファイル。存在しなければエラー。pty は 24×80 で開く。
- **LCH-04** 出力は **64 KiB のスクロールバック**を保持し、attach 時に再生してから購読に登録する（同一ロックで欠落・重複を防ぐ）。
- **LCH-05** **親死亡保護**: デーモンは watchdog 子プロセスへパイプを保持する。デーモンが異常終了するとパイプが閉じ、watchdog が登録済みの子プロセスグループを TERM → 猶予 → KILL で全終了する。逆に watchdog が消えたらデーモンも終了する。
- **LCH-06** `stop` は該当子プロセスのグループを終了する（`guard.terminate`）。終了済みなら `already exited`。
- **LCH-07** 制御行は最大 64 KiB。

# 既知の制約

- GUI とは未連携（ペインとして表示できない）。リモート端末を GUI に出す構想は `backlog` 側のメモ（本リポジトリには含まない）。
- Windows では Job Object、Unix ではプロセスグループで保護する（`platform_*`）。

# テスト

`proto.rs`（フレーム往復・上限・resize）、`amm-profile` のハッシュ・信頼リスト、各 `platform_*`。
