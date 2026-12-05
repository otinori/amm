## ADDED Requirements

### Requirement: プロファイル駆動の子プロセス起動
`amm-launch run <profile>` は amm の `profiles.amm` から指定名の `SessionProfile` を解決し、`executable` / `effective_args` / `working_directory` / 環境設定を用いて claude / codex 等の CLI を単一の親プロセスの子として起動しなければならない (SHALL)。ランチャーは `profiles.amm` を読み取り専用で扱う。Windows と macOS の双方で動作する。

#### Scenario: プロファイル名で起動
- **WHEN** `amm-launch run claude-main` を実行する
- **THEN** 該当プロファイルの設定で CLI が子プロセスとして起動し、識別子が返る

#### Scenario: 未定義プロファイル
- **WHEN** 存在しない名前を指定する
- **THEN** 起動せず、候補一覧つきのエラーで終了する

### Requirement: 子プロセスの管理
ランチャーは常駐して複数の子プロセスを保持し、`ls` で一覧、`stop <id>` で停止できなければならない (SHALL)。停止・ランチャー終了時は子孫プロセスを含めて終了する(Windows: Job Object、macOS: プロセスグループ)。

#### Scenario: 親終了で子も終了
- **WHEN** ランチャーを終了する
- **THEN** 起動済みの子とその子孫プロセスがすべて終了する
