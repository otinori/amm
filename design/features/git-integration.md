---
id: GIT
title: クローズ時の git commit / push ガード
status: implemented
platforms: [windows, macos]
sources:
  - src/apps/Amm/src-tauri/src/git_helper.rs
  - src/apps/Amm/public/pane-lifecycle.js
  - src/apps/Amm/public/events-integration.js   # runGitGuardForAllPanes
depends_on: [PM]
---

# 概要

ペイン（またはアプリ）を閉じる際、作業ディレクトリが git リポジトリで**未コミットの変更**があれば、コミット／コミット＋プッシュ／キャンセルを選ばせる。AI エージェントの作業成果を置き去りにしないための安全弁。

# 規則

- **GIT-01** 対象: ペインの作業ディレクトリ（`get_pane_working_dir`）が git リポジトリ（`git_repo_root`）で、`git_status_short` に変更があるとき。
- **GIT-02** ダイアログの選択肢: **コミット** / **コミットしてプッシュ** / **そのまま閉じる** / **キャンセル**。キャンセルならクローズ中止。
- **GIT-03** コミットは `git add -A` + `git commit`（メッセージは利用者入力）。プッシュは `git push`。失敗時はエラーを表示してクローズを中止。
- **GIT-04** アプリ終了時は全ペインに対して順に実行（`runGitGuardForAllPanes`）。同じリポジトリを複数ペインが共有する場合の重複確認は**未確認**。
- **GIT-05** `git` 実行ファイルが無い場合は、ガードをスキップして閉じる。

# インターフェース

Tauri: `git_repo_root` `git_status_short` `git_commit` `git_push`。

# セキュリティ

git 呼び出しは固定引数で行い、利用者入力はコミットメッセージのみ（引数として渡す）。標準入力は閉じ、タイムアウトを持つ: rev-parse 3 秒 / status 5 秒 / add・commit 各 10 秒 / push 30 秒。作業ディレクトリが存在しなければ何もしない。
