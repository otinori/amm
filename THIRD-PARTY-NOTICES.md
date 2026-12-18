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

### MIT OR Apache-2.0（169）

anyhow 1.0.105, base64 0.21.7, base64 0.23.1, bitflags 2.13.2, block-buffer 0.12.2, camino 1.2.6, cargo-platform 0.3.3, cc 1.14.0, cfg-if 1.0.5, chacha20 0.10.2, cmake 0.1.58, cookie 0.18.4, core-foundation 0.10.1, core-foundation-sys 0.8.7, core-graphics 0.25.0, core-graphics-types 0.2.0, cpufeatures 0.3.2, crc32fast 1.5.6, crossbeam-channel 0.5.17, crossbeam-utils 0.8.23, crypto-common 0.2.2, deranged 0.5.9, digest 0.11.3, dirs 7.0.0, dirs-sys 0.5.0, displaydoc 0.2.7, dtoa 1.0.11, dyn-clone 1.0.20, embed_plist 1.2.2, erased-serde 0.4.12, errno 0.3.15, fdeflate 0.3.7, find-msvc-tools 0.1.18, flate2 1.1.11, form_urlencoded 1.2.3, futures-channel 0.3.34, futures-core 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getrandom 0.2.17, getrandom 0.3.4, getrandom 0.4.4, glob 0.3.4, hashbrown 0.12.3, hashbrown 0.17.2, heck 0.5.0, html5ever 0.40.1, http 1.6.0, httparse 1.10.1, hybrid-array 0.4.16, idna 1.1.0, ipnet 2.12.3, itoa 1.0.19, jobserver 0.1.36, jsonptr 0.8.2, keyboard-types 0.8.3, lazy_static 1.5.1, libc 0.2.191, lock_api 0.4.14, log 0.4.35, markup5ever 0.40.0, mime 0.3.18, notify-rust 4.19.0, num-conv 0.2.2, num_threads 0.1.8, once_cell 1.21.4, parking_lot 0.12.5, parking_lot_core 0.9.12, percent-encoding 2.3.2, pkg-config 0.3.34, png 0.18.1, powerfmt 0.2.1, proc-macro2 1.0.107, quinn 0.11.12, quinn-proto 0.11.19, quinn-udp 0.5.16, quote 1.0.47, rand 0.10.5, rand_core 0.10.1, rand_pcg 0.10.3, regex 1.13.2, regex-automata 0.4.19, regex-syntax 0.8.12, reqwest 0.13.5, rustc_version 0.4.1, rustls-pki-types 1.16.0, rustls-platform-verifier 0.7.1, rustversion 1.0.23, scopeguard 1.2.0, security-framework 3.7.0, security-framework-sys 2.17.0, semver 1.0.28, serde 1.0.230, serde-untagged 0.1.9, serde_core 1.0.230, serde_derive 1.0.230, serde_derive_internals 0.29.1, serde_json 1.0.157, serde_repr 0.1.21, serde_spanned 1.1.3, serde_with 3.25.0, serde_with_macros 3.25.0, serialize-to-javascript 0.1.2, serialize-to-javascript-impl 0.1.2, servo_arc 0.5.0, sha2 0.11.3, shlex 2.0.1, signal-hook-registry 1.4.9, simdutf8 0.1.5, siphasher 1.0.5, smallvec 1.16.6, socket2 0.6.7, stable_deref_trait 1.2.1, string_cache 0.11.0, string_cache_codegen 0.11.2, swift-rs 1.0.9, syn 2.0.119, syn 3.0.10, tauri-winrt-notification 0.8.1, tendril 0.5.1, thiserror 1.0.69, thiserror 2.0.21, thiserror-impl 1.0.69, thiserror-impl 2.0.21, time 0.3.55, time-core 0.1.9, time-macros 0.2.32, tokio-rustls 0.26.6, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spec-1.1.0, tray-icon 0.27.0, typeid 1.0.3, typenum 1.20.1, unicode-segmentation 1.14.0, url 2.5.9, web-time 1.1.0, web_atoms 0.3.0, windows 0.101.0, windows 0.62.2, windows-collections 0.101.0, windows-collections 0.3.2, windows-core 0.101.0, windows-core 0.62.2, windows-future 0.101.0, windows-future 0.3.2, windows-implement 0.101.0, windows-implement 0.60.2, windows-interface 0.101.0, windows-interface 0.59.3, windows-link 0.101.0, windows-link 0.2.1, windows-numerics 0.101.0, windows-numerics 0.3.1, windows-reference 0.101.0, windows-result 0.101.0, windows-result 0.4.1, windows-strings 0.101.0, windows-strings 0.5.1, windows-sys 0.101.0, windows-sys 0.61.2, windows-threading 0.101.0, windows-threading 0.2.1, windows-time 0.101.0, windows-version 0.1.7

### MIT（66）

block2 0.6.2, bytes 1.12.2, cargo_metadata 0.23.1, cfb 0.14.0, cfg_aliases 0.1.1, cfg_aliases 0.2.2, darling 0.24.1, darling_core 0.24.1, darling_macro 0.24.1, derive_more 2.1.1, derive_more-impl 2.1.1, dom_query 0.30.0, embed-resource 3.0.12, fern 0.7.1, filedescriptor 0.8.3, http-body 1.1.0, http-body-util 0.1.5, hyper 1.13.1, hyper-util 0.1.22, ico 0.6.0, infer 0.22.0, mio 1.2.6, new_debug_unreachable 1.0.6, nix 0.28.0, objc2 0.6.5, objc2-encode 4.1.0, objc2-foundation 0.3.2, phf 0.14.0, phf_codegen 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0, plist 1.10.5, portable-pty 0.9.0, precomputed-hash 0.1.1, quick-xml 0.42.0, rfd 0.18.0, schemars 0.8.22, schemars_derive 0.8.22, simd-adler32 0.3.10, slab 0.4.12, strsim 0.11.1, synstructure 0.14.0, tauri-winres 0.3.7, tokio 1.54.2, tokio-macros 2.7.2, tokio-util 0.7.20, tower 0.5.3, tower-http 0.6.11, tower-layer 0.3.3, tower-service 0.3.3, tracing 0.1.45, tracing-attributes 0.1.32, tracing-core 0.1.37, try-lock 0.2.5, urlpattern 0.6.0, vswhom 0.1.0, vswhom-sys 0.1.3, want 0.3.2, webview2-com 0.39.1, webview2-com-macros 0.8.1, webview2-com-sys 0.39.1, winnow 1.0.5, winreg 0.10.1, winreg 0.56.0, zmij 1.0.23

### Apache-2.0 OR MIT（35）

atomic-waker 1.1.2, autocfg 1.5.2, bit-set 0.11.1, bit-vec 0.10.2, cargo_toml 1.0.1, const-oid 0.10.3, ctor 1.0.15, equivalent 1.0.3, fastrand 2.5.0, idna_adapter 1.2.2, indexmap 1.9.3, indexmap 2.15.0, muda 0.22.3, multiversion_no_op 1.0.0, pin-project-lite 0.2.19, rustc-hash 2.1.5, tauri 2.13.1, tauri-build 2.8.1, tauri-codegen 2.8.1, tauri-macros 2.8.1, tauri-plugin 2.8.1, tauri-plugin-dialog 2.9.0, tauri-plugin-fs 2.8.0, tauri-plugin-log 2.10.2, tauri-plugin-notification 2.8.1, tauri-plugin-single-instance 2.5.5, tauri-runtime 2.13.1, tauri-runtime-wry 2.14.0, tauri-utils 2.11.1, utf8_iter 1.1.0, utf_types 1.0.0, uuid 1.29.3, window-vibrancy 0.8.1, wry 0.58.2, zeroize 1.9.2

### Unicode-3.0（18）

icu_collections 2.4.0, icu_locale_core 2.4.0, icu_normalizer 2.4.0, icu_normalizer_data 2.4.0, icu_properties 2.4.0, icu_properties_data 2.4.0, icu_provider 2.4.0, litemap 0.8.3, potential_utf 0.1.6, tinystr 0.8.5, writeable 0.6.4, yoke 0.8.4, yoke-derive 0.8.4, zerofrom 0.1.8, zerofrom-derive 0.1.8, zerotrie 0.2.5, zerovec 0.11.9, zerovec-derive 0.11.7

### MIT/Apache-2.0（12）

bitflags 1.3.2, core_detect 1.0.0, downcast-rs 1.2.1, foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1, ident_case 1.0.1, json-patch 5.0.0, mac-notification-sys 0.6.16, shell-words 1.1.1, version_check 0.9.5, winapi 0.3.9

### Zlib OR Apache-2.0 OR MIT（10）

dispatch2 0.3.1, objc2-app-kit 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-exception-helper 0.1.1, objc2-io-surface 0.3.2, objc2-quartz-core 0.3.2, objc2-uniform-type-identifiers 0.3.2, objc2-web-kit 0.3.2, tinyvec 1.13.3

### MPL-2.0（5）

cssparser 0.38.0, cssparser-macros 0.7.1, dtoa-short 0.3.5, option-ext 0.2.0, selectors 0.41.0

### Unlicense OR MIT（4）

aho-corasick 1.1.5, byteorder 1.5.1, memchr 2.8.4, winapi-util 0.1.11

### BSD-3-Clause（3）

alloc-no-stdlib 3.0.0, alloc-stdlib 0.3.0, subtle 2.6.1

### MIT OR Apache-2.0 OR Zlib（3）

lru-slab 0.1.3, raw-window-handle 0.6.2, static_vcruntime 3.0.0

### Apache-2.0（2）

sync_wrapper 1.0.3, tao 0.38.0

### Apache-2.0 OR ISC OR MIT（2）

hyper-rustls 0.27.11, rustls 0.23.49

### ISC（2）

rustls-webpki 0.103.17, untrusted 0.9.0

### MIT OR Zlib OR Apache-2.0（2）

miniz_oxide 0.8.9, miniz_oxide 0.9.1

### Unlicense/MIT（2）

same-file 1.0.6, walkdir 2.5.1

### Zlib（2）

foldhash 0.2.0, zlib-rs 0.6.10

### (Apache-2.0 OR MIT) AND BSD-3-Clause（1）

encoding_rs 0.8.44

### (MIT OR Apache-2.0) AND Unicode-3.0（1）

unicode-ident 1.0.27

### 0BSD OR MIT OR Apache-2.0（1）

adler2 2.0.1

### Apache-2.0 / MIT（1）

fnv 1.0.7

### Apache-2.0 AND ISC（1）

ring 0.17.14

### Apache-2.0 AND MIT（1）

dpi 0.1.2

### Apache-2.0/MIT（1）

shared_library 0.1.9

### BSD-2-Clause OR Apache-2.0（1）

serial2 0.2.41

### BSD-3-Clause AND MIT（1）

brotli 9.1.6

### BSD-3-Clause/MIT（1）

brotli-decompressor 6.4.2

### CC0-1.0 OR MIT-0 OR Apache-2.0（1）

dunce 1.0.5

### CDLA-Permissive-2.0（1）

webpki-root-certs 1.0.12

### ISC AND (Apache-2.0 OR ISC)（1）

aws-lc-rs 1.20.0

### ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)（1）

aws-lc-sys 0.48.0
