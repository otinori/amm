#!/usr/bin/env python3
"""Regenerate THIRD-PARTY-NOTICES.md from Cargo.lock (Windows + macOS targets).

Usage: python tools/gen-third-party-notices.py
Requires `cargo` on PATH. Run whenever dependencies change and commit the result.
"""
import collections
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "src" / "apps" / "Amm" / "src-tauri" / "Cargo.toml"
TARGETS = ["x86_64-pc-windows-msvc", "aarch64-apple-darwin"]
OWN = {"amm", "amm-profile", "amm-recall", "amm-launch"}

HEADER = """# Third-Party Notices

本製品（amm）は以下の第三者ソフトウェアを含みます。各ライセンスの全文は、各プロジェクトのリポジトリ
（クレートは crates.io の各ページ）で確認できます。

このファイルの Rust 依存の節は `tools/gen-third-party-notices.py` で生成しています（手編集しないでください）。

## 同梱するフロントエンド部品

| 名称 | ライセンス | 配置 |
|---|---|---|
| xterm.js | MIT（Copyright (c) 2017-2024 The xterm.js authors） | `src/apps/Amm/public/xterm.js`, `xterm.css` |
| xterm-addon-fit | MIT（同上） | `src/apps/Amm/public/addon-fit.js` |
| xterm-addon-unicode11 | MIT（同上） | `src/apps/Amm/public/addon-unicode11.js` |

https://github.com/xtermjs/xterm.js

## ランタイム

- **Microsoft Edge WebView2**（Windows）: システムにインストールされたランタイムを利用します。同梱・再配布はしません。Microsoft Software License Terms に従います。https://developer.microsoft.com/microsoft-edge/webview2/
- **WKWebView**（macOS）: OS 標準のコンポーネントを利用します。

## Rust 依存クレート

Windows（x86_64-pc-windows-msvc）と macOS（aarch64-apple-darwin）向けビルドで使うクレートの一覧です。
いずれも許諾はパーミッシブです。MPL-2.0 のクレートは、そのクレートのソースファイルを改変した場合にのみ、
当該ファイルの公開義務があります（本プロジェクトは改変していません）。
`A OR B` 形式のものは、どちらかを選択できます（本プロジェクトは配布時にいずれか一方の条件で利用します）。
"""


def main() -> int:
    pk = {}
    for t in TARGETS:
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked", "-q",
             "--manifest-path", str(MANIFEST), "--filter-platform", t],
            check=True, capture_output=True, encoding="utf-8",
        ).stdout
        for p in json.loads(out)["packages"]:
            if p["name"] in OWN:
                continue
            pk[(p["name"], p["version"])] = p.get("license") or "UNKNOWN (要確認)"
    groups = collections.defaultdict(list)
    for (n, v), lic in pk.items():
        groups[lic].append(f"{n} {v}")
    lines = [HEADER]
    for lic in sorted(groups, key=lambda k: (-len(groups[k]), k)):
        lines.append(f"### {lic}（{len(groups[lic])}）\n")
        lines.append(", ".join(sorted(groups[lic])) + "\n")
    text = "\n".join(lines)
    (ROOT / "THIRD-PARTY-NOTICES.md").write_text(text, encoding="utf-8", newline="\n")
    unknown = [k for k, v in pk.items() if v.startswith("UNKNOWN")]
    print(f"{len(pk)} crates, {len(groups)} licence groups, unknown={unknown}")
    return 1 if unknown else 0


if __name__ == "__main__":
    sys.exit(main())
