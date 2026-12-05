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
- **WHEN** ランチャーが正常終了する
- **THEN** 起動済みの子とその子孫プロセスがすべて終了する

#### Scenario: 親の強制終了・クラッシュでも子は残らない
- **WHEN** ランチャーが強制終了またはクラッシュする
- **THEN** Windows では Job Object により、macOS では監視役プロセスの `killpg` により、子とその子孫がすべて終了する

### Requirement: 信頼済みプロファイルのみ起動
ランチャーは `profiles.amm` が信頼済み(パスと内容ハッシュの組が信頼リストに一致)でない限り、いかなるプロファイルも起動してはならない (SHALL)。内容が変更された場合は再度の明示確認が必要で、信頼の付与は GUI の承認または内容表示つきの `amm-launch trust <path>` のみとする。

#### Scenario: 未信頼ファイル
- **WHEN** 信頼されていない `profiles.amm` で `run` を実行する
- **THEN** 起動せず、信頼付与の手順を示すエラーで終了する

#### Scenario: 内容変更後
- **WHEN** 信頼済みファイルの内容が変更された後に `run` を実行する
- **THEN** 起動せず、再確認を要求する

### Requirement: 管理ソケットの認可
ランチャーの管理 IPC は現在のユーザーのみが接続できなければならない (SHALL)。Windows は制限付き Security Attributes の Named Pipe、macOS は `0700` ディレクトリ内の `0600` Unix domain socket とし、接続元 UID が自身と一致しない接続は拒否する。ネットワーク(TCP)待受は行わない。

#### Scenario: 他ユーザーからの接続
- **WHEN** 別ユーザーがランチャーの IPC へ接続を試みる
- **THEN** 接続は拒否され、`run`/`stop` は実行されない

### Requirement: 子プロセスへの接続(attach)
`amm-launch attach <id>` は常駐ランチャーが保持する子の PTY へ現在の端末を接続し、入出力・ウィンドウサイズ変更・Ctrl+C を中継しなければならない (SHALL)。接続を切っても子プロセスは終了しない。

#### Scenario: 切断しても継続
- **WHEN** attach 中にデタッチする
- **THEN** 子は動作を継続し、再度 attach できる
