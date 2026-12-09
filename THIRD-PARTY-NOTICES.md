# Third-Party Notices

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

### MIT OR Apache-2.0（167）

anyhow 1.0.103, base64 0.21.7, base64 0.22.1, bitflags 2.13.1, block-buffer 0.10.4, camino 1.2.4, cargo-platform 0.1.9, cc 1.3.0, cfg-if 1.0.4, chacha20 0.10.1, chrono 0.4.45, cookie 0.18.3, core-foundation 0.10.1, core-foundation-sys 0.8.7, core-graphics 0.25.0, core-graphics-types 0.2.0, cpufeatures 0.2.17, cpufeatures 0.3.0, crc32fast 1.5.0, crossbeam-channel 0.5.16, crossbeam-utils 0.8.22, crypto-common 0.1.7, deranged 0.5.8, digest 0.10.7, dirs 6.0.0, dirs 7.0.0, dirs-sys 0.5.0, displaydoc 0.2.6, dtoa 1.0.11, dyn-clone 1.0.20, embed_plist 1.2.2, erased-serde 0.4.10, errno 0.3.14, fdeflate 0.3.7, find-msvc-tools 0.1.9, flate2 1.1.9, form_urlencoded 1.2.2, futures-channel 0.3.33, futures-core 0.3.33, futures-io 0.3.33, futures-macro 0.3.33, futures-sink 0.3.33, futures-task 0.3.33, futures-util 0.3.33, getrandom 0.2.17, getrandom 0.3.4, getrandom 0.4.3, glob 0.3.3, hashbrown 0.12.3, hashbrown 0.17.1, heck 0.5.0, hex 0.4.3, html5ever 0.39.0, http 1.4.2, httparse 1.10.1, iana-time-zone 0.1.65, idna 1.1.0, ipnet 2.12.0, itoa 1.0.18, jsonptr 0.6.3, jsonptr 0.7.1, keyboard-types 0.7.0, lazy_static 1.5.0, libc 0.2.186, lock_api 0.4.14, log 0.4.33, markup5ever 0.39.0, mime 0.3.17, notify-rust 4.18.0, num-conv 0.2.2, num-traits 0.2.19, num_threads 0.1.7, once_cell 1.21.4, parking_lot 0.12.5, parking_lot_core 0.9.12, percent-encoding 2.3.2, png 0.17.16, png 0.18.1, powerfmt 0.2.0, ppv-lite86 0.2.21, proc-macro2 1.0.106, quinn 0.11.11, quinn-proto 0.11.16, quinn-udp 0.5.15, quote 1.0.46, rand 0.10.2, rand 0.9.5, rand_chacha 0.9.0, rand_core 0.10.1, rand_core 0.9.5, rand_pcg 0.10.2, ref-cast 1.0.25, ref-cast-impl 1.0.25, regex 1.13.1, regex-automata 0.4.16, regex-syntax 0.8.11, reqwest 0.12.28, rustc_version 0.4.1, rustls-pki-types 1.15.1, scopeguard 1.2.0, semver 1.0.28, serde 1.0.228, serde-untagged 0.1.9, serde_core 1.0.228, serde_derive 1.0.228, serde_derive_internals 0.29.1, serde_json 1.0.150, serde_repr 0.1.20, serde_spanned 1.1.1, serde_with 3.21.0, serde_with_macros 3.21.0, serialize-to-javascript 0.1.2, serialize-to-javascript-impl 0.1.2, servo_arc 0.4.3, sha2 0.10.9, shlex 2.0.1, signal-hook-registry 1.4.8, smallvec 1.15.2, socket2 0.6.5, softbuffer 0.4.8, stable_deref_trait 1.2.1, string_cache 0.9.0, string_cache_codegen 0.6.1, swift-rs 1.0.9, syn 2.0.119, tauri-winrt-notification 0.7.3, tendril 0.5.1, thiserror 1.0.69, thiserror 2.0.18, thiserror-impl 1.0.69, thiserror-impl 2.0.18, time 0.3.53, time-core 0.1.9, time-macros 0.2.31, tokio-rustls 0.26.4, toml 1.1.3+spec-1.1.0, toml_datetime 1.1.1+spec-1.1.0, toml_parser 1.1.2+spec-1.1.0, toml_writer 1.1.2+spec-1.1.0, tray-icon 0.24.1, typeid 1.0.3, typenum 1.20.1, unicode-segmentation 1.13.3, url 2.5.8, web-time 1.1.0, web_atoms 0.2.5, windows 0.61.3, windows-collections 0.2.0, windows-core 0.61.2, windows-future 0.2.1, windows-implement 0.60.2, windows-interface 0.59.3, windows-link 0.1.3, windows-link 0.2.1, windows-numerics 0.2.0, windows-result 0.3.4, windows-strings 0.4.2, windows-sys 0.52.0, windows-sys 0.59.0, windows-sys 0.60.2, windows-sys 0.61.2, windows-targets 0.52.6, windows-targets 0.53.5, windows-threading 0.1.0, windows-version 0.1.7, windows_x86_64_msvc 0.52.6, windows_x86_64_msvc 0.53.1

### MIT（68）

block2 0.6.2, bytes 1.12.1, cargo_metadata 0.19.2, cfb 0.14.0, cfg_aliases 0.1.1, cfg_aliases 0.2.2, darling 0.23.0, darling_core 0.23.0, darling_macro 0.23.0, derive_more 2.1.1, derive_more-impl 2.1.1, dom_query 0.28.0, embed-resource 3.0.11, fern 0.7.1, filedescriptor 0.8.3, generic-array 0.14.7, http-body 1.1.0, http-body-util 0.1.4, hyper 1.10.1, hyper-util 0.1.20, ico 0.5.0, infer 0.22.0, mio 1.2.2, new_debug_unreachable 1.0.6, nix 0.28.0, objc2 0.6.4, objc2-encode 4.1.0, objc2-foundation 0.3.2, phf 0.13.1, phf_codegen 0.13.1, phf_generator 0.13.1, phf_macros 0.13.1, phf_shared 0.13.1, plist 1.10.0, portable-pty 0.9.0, precomputed-hash 0.1.1, quick-xml 0.41.0, rfd 0.16.0, schemars 0.8.22, schemars 0.9.0, schemars 1.2.1, schemars_derive 0.8.22, simd-adler32 0.3.10, slab 0.4.12, strsim 0.11.1, synstructure 0.13.2, tauri-winres 0.3.6, tokio 1.53.0, tokio-macros 2.7.0, tower 0.5.3, tower-http 0.6.11, tower-layer 0.3.3, tower-service 0.3.3, tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36, try-lock 0.2.5, urlpattern 0.6.0, vswhom 0.1.0, vswhom-sys 0.1.3, want 0.3.1, webview2-com 0.38.2, webview2-com-macros 0.8.1, webview2-com-sys 0.38.2, winnow 1.0.4, winreg 0.10.1, winreg 0.55.0, zmij 1.0.23

### Apache-2.0 OR MIT（32）

atomic-waker 1.1.2, autocfg 1.5.1, bit-set 0.8.0, bit-vec 0.8.0, cargo_toml 1.0.1, ctor 1.0.14, equivalent 1.0.2, fastrand 2.4.1, idna_adapter 1.2.2, indexmap 1.9.3, indexmap 2.14.0, muda 0.19.3, pin-project-lite 0.2.17, rustc-hash 2.1.3, tauri 2.11.5, tauri-build 2.7.3, tauri-codegen 2.6.3, tauri-macros 2.6.3, tauri-plugin 2.6.3, tauri-plugin-dialog 2.7.2, tauri-plugin-fs 2.5.1, tauri-plugin-log 2.9.0, tauri-plugin-notification 2.3.3, tauri-plugin-single-instance 2.4.3, tauri-runtime 2.11.3, tauri-runtime-wry 2.11.4, tauri-utils 2.10.4, utf8_iter 1.0.4, uuid 1.24.0, window-vibrancy 0.6.0, wry 0.55.1, zeroize 1.9.0

### Unicode-3.0（18）

icu_collections 2.2.0, icu_locale_core 2.2.0, icu_normalizer 2.2.0, icu_normalizer_data 2.2.0, icu_properties 2.2.0, icu_properties_data 2.2.0, icu_provider 2.2.0, litemap 0.8.2, potential_utf 0.1.5, tinystr 0.8.3, writeable 0.6.3, yoke 0.8.3, yoke-derive 0.8.2, zerofrom 0.1.8, zerofrom-derive 0.1.7, zerotrie 0.2.4, zerovec 0.11.6, zerovec-derive 0.11.3

### MIT/Apache-2.0（15）

bitflags 1.3.2, bs58 0.5.1, downcast-rs 1.2.1, foreign-types 0.5.0, foreign-types-macros 0.2.3, foreign-types-shared 0.3.1, ident_case 1.0.1, json-patch 3.0.1, json-patch 4.2.0, mac-notification-sys 0.6.15, serde_urlencoded 0.7.1, shell-words 1.1.1, siphasher 1.0.3, version_check 0.9.5, winapi 0.3.9

### Zlib OR Apache-2.0 OR MIT（8）

dispatch2 0.3.1, objc2-app-kit 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-exception-helper 0.1.1, objc2-io-surface 0.3.2, objc2-web-kit 0.3.2, tinyvec 1.12.0

### BSD-3-Clause（5）

alloc-no-stdlib 2.0.4, alloc-no-stdlib 3.0.0, alloc-stdlib 0.2.4, alloc-stdlib 0.3.0, subtle 2.6.1

### MPL-2.0（5）

cssparser 0.37.0, cssparser-macros 0.7.1, dtoa-short 0.3.5, option-ext 0.2.0, selectors 0.38.0

### MIT OR Apache-2.0 OR Zlib（4）

lru-slab 0.1.2, raw-window-handle 0.6.2, static_vcruntime 3.0.0, tinyvec_macros 0.1.1

### Unlicense OR MIT（4）

aho-corasick 1.1.4, byteorder 1.5.0, memchr 2.8.3, winapi-util 0.1.11

### Apache-2.0（2）

sync_wrapper 1.0.2, tao 0.35.3

### Apache-2.0 OR ISC OR MIT（2）

hyper-rustls 0.27.9, rustls 0.23.46

### BSD-3-Clause AND MIT（2）

brotli 8.0.4, brotli 9.1.5

### BSD-3-Clause/MIT（2）

brotli-decompressor 5.0.3, brotli-decompressor 6.4.2

### ISC（2）

rustls-webpki 0.103.16, untrusted 0.9.0

### Unlicense/MIT（2）

same-file 1.0.6, walkdir 2.5.0

### (Apache-2.0 OR MIT) AND BSD-3-Clause（1）

encoding_rs 0.8.35

### (MIT OR Apache-2.0) AND Unicode-3.0（1）

unicode-ident 1.0.24

### 0BSD OR MIT OR Apache-2.0（1）

adler2 2.0.1

### Apache-2.0 / MIT（1）

fnv 1.0.7

### Apache-2.0 AND ISC（1）

ring 0.17.14

### Apache-2.0 AND MIT（1）

dpi 0.1.2

### Apache-2.0 OR BSL-1.0（1）

ryu 1.0.23

### Apache-2.0/MIT（1）

shared_library 0.1.9

### BSD-2-Clause OR Apache-2.0（1）

serial2 0.2.37

### BSD-2-Clause OR Apache-2.0 OR MIT（1）

zerocopy 0.8.54

### CC0-1.0 OR MIT-0 OR Apache-2.0（1）

dunce 1.0.5

### CDLA-Permissive-2.0（1）

webpki-roots 1.0.9

### MIT OR Zlib OR Apache-2.0（1）

miniz_oxide 0.8.9

### Zlib（1）

foldhash 0.2.0
