---
id: RCL
title: 文脈の復元（指示ログ・要約・目標メモ）
status: implemented
platforms: [windows, macos]
sources:
  - src/libs/amm-recall/src/{log,summary,goal,timeline,util}.rs
  - src/apps/Amm/src-tauri/src/recall_cmds.rs
  - src/apps/Amm/public/dialogs-recall.js
depends_on: [SND, STO]
---

# 概要

「どのペインで何を指示したか」を記録し、ペイン別に **目的 / 現在地 / 次の一手**を 3 行で要約して見せる。CLI を再起動して文脈が切れたときの復帰支援。**外部送信はしない**（ルールベース要約、LLM もネットワークも使わない）。

# データ

- 指示ログ `instruction-log.jsonl`（追記型 JSONL）: `{ts, profile, slot, nickname?, targets[], text}`。キーは **(profile, slot)**（ペイン ID は再起動で変わるため使わない）。ブロードキャストは **1 エントリ + 複数 targets**。
- 目標メモ `goal-notes.json`: (profile, slot) ごとの自由記述。
- 要約キャッシュ: メモリのみ。

# 規則

- **RCL-01** 記録は送信ごとに `recall_record`。空文字は記録しない。`ts=0` は現在時刻で補う。
- **RCL-02** 保持上限: **2000 件 / 30 日**（`LogConfig` 既定）。追記のたびに剪定し、一時ファイル + rename で書き換える。除外パターン（正規表現）に合う指示は記録しない。
- **RCL-03** 要約（`summarize`）: 直近 **20 件**の窓。**目的**＝目標メモがあればそれ、なければ窓の最初の指示 / **現在地**＝最新の指示 / **次の一手**＝「次・続き・あと・TODO・next・then・after・?・して・ください」等を含む最新の指示（なければ `—`）。各 120 文字で省略。
- **RCL-04** 要約キャッシュは (profile, slot) 単位で、新しい指示・目標メモ変更・プロファイル変更で無効化される。
- **RCL-05** 画面: **Ctrl+Shift+L** の「文脈の復元」ダイアログ（ペイン別の 3 行要約 + 直近 200 件のタイムライン）。目標メモの設定、全消去ができる。ペインのタイトルに目標のツールチップを表示。
- **RCL-06** 起動番号（slot）は、プロファイルごとに画面側で採番（`nextRecallSlot`）。プロファイル未指定は `(ad-hoc)`。
- **RCL-07** ログファイルは所有者のみ読み書き可の権限で作る（`open_private` / `write_private_atomic`）。

# セキュリティ・プライバシー

- 指示テキストは**平文でローカルに保存**される。秘密を含みうるので、除外パターンで抑止できる。
- `amm-recall` クレートはネットワーク・プロセス起動 API を使わないことをテストで強制する（依存は `serde` / `serde_json` / `regex` のみ）。

# インターフェース

Tauri: `recall_record` `recall_timeline` `recall_groups` `recall_set_goal` `recall_clear_all`。

# テスト

`amm-recall`: 各モジュールのユニットテスト、`tests/no_external_send.rs`（依存・API の制限）。
