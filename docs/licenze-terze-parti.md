# Licenze delle dipendenze

Elenco generato da `scripts/licenze-terze-parti.py` (non modificare a mano). Aurora e' rilasciata con la GNU GPL 3 (`LICENSE`);
le librerie qui sotto mantengono la propria licenza. Dove una libreria ne offre piu' di una (`MIT OR Apache-2.0`) si usa la piu' permissiva.
Gli avvisi che accompagnano il programma sono in `THIRD-PARTY-NOTICES.md`.

## Rust: 619 pacchetti

| Licenza | Pacchetti |
|---|---|
| MIT OR Apache-2.0 | 274 |
| MIT | 150 |
| Apache-2.0 OR MIT | 58 |
| Zlib OR Apache-2.0 OR MIT | 24 |
| MIT/Apache-2.0 | 18 |
| Unicode-3.0 | 18 |
| Unlicense OR MIT | 14 |
| MPL-2.0 | 6 |
| Apache-2.0/MIT | 5 |
| Apache-2.0 | 5 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 5 |
| BSD-2-Clause OR MIT OR Apache-2.0 | 3 |
| ISC | 3 |
| BSD-3-Clause | 3 |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | 2 |
| Zlib | 2 |
| MIT OR Zlib OR Apache-2.0 | 2 |
| BSD-3-Clause OR MIT OR Apache-2.0 | 2 |
| BSD-2-Clause | 2 |
| MIT OR Apache-2.0 OR LGPL-2.1-or-later | 2 |
| Unlicense/MIT | 2 |
| BSD-2-Clause OR Apache-2.0 OR MIT | 2 |
| MIT OR Apache-2.0 OR Zlib | 2 |
| 0BSD OR MIT OR Apache-2.0 | 1 |
| MIT OR BSD-3-Clause | 1 |
| MIT AND BSD-3-Clause | 1 |
| Apache-2.0 AND ISC | 1 |
| Apache-2.0 OR ISC OR MIT | 1 |
| Apache-2.0 OR BSL-1.0 | 1 |
| MPL-2.0+ | 1 |
| CC0-1.0 | 1 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 1 |
| CDLA-Permissive-2.0 | 1 |
| BSD-3-Clause AND MIT | 1 |
| BSD-3-Clause/MIT | 1 |
| Apache-2.0 AND MIT | 1 |
| Apache-2.0 / MIT | 1 |
| Apache-2.0 WITH LLVM-exception | 1 |

<details><summary>MIT OR Apache-2.0 (274)</summary>

aes 0.9.4, ahash 0.8.15, android_system_properties 0.1.6, anyhow 1.0.105, async-broadcast 0.7.2, async-recursion 1.2.0, async-trait 0.1.92, base64 0.21.7, base64 0.22.1, base64 0.23.1, bitflags 2.13.2, block-buffer 0.10.4, block-buffer 0.12.1, block-padding 0.4.2, bumpalo 3.20.4, camino 1.2.6, cargo-platform 0.3.3, cbc 0.2.1, cc 1.12.0, cfg-expr 0.20.11, cfg-if 1.0.5, chacha20 0.10.2, chrono 0.4.45, cipher 0.5.2, const-random 0.1.20, const-random-macro 0.1.18, cookie 0.18.3, cookie_store 0.22.1, core-foundation 0.10.1, core-foundation-sys 0.8.7, core-graphics 0.25.0, core-graphics-types 0.2.0, cpubits 0.1.1, cpufeatures 0.2.17, cpufeatures 0.3.1, crc32fast 1.5.6, crossbeam-channel 0.5.17, crossbeam-deque 0.8.8, crossbeam-epoch 0.9.21, crossbeam-utils 0.8.23, crypto-common 0.1.7, crypto-common 0.2.2, dasp_sample 0.11.0, deranged 0.5.9, digest 0.10.7, digest 0.11.3, dirs 6.0.0, dirs 7.0.0, dirs-sys 0.5.0, displaydoc 0.2.7, document-features 0.2.12, dtoa 1.0.11, dyn-clone 1.0.20, either 1.19.0, embed_plist 1.2.2, enumflags2 0.7.12, enumflags2_derive 0.7.12, erased-serde 0.4.11, errno 0.3.15, fdeflate 0.3.7, field-offset 0.3.6, find-msvc-tools 0.1.16, flate2 1.1.11, form_urlencoded 1.2.3, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getrandom 0.2.17, getrandom 0.3.4, getrandom 0.4.3, glob 0.3.4, hashbrown 0.12.3, hashbrown 0.17.2, hashlink 0.12.2, heck 0.5.0, hermit-abi 0.5.3, hex 0.4.3, hkdf 0.13.0, hmac 0.13.0, html5ever 0.40.1, http 1.6.0, httparse 1.10.1, httpdate 1.0.3, hybrid-array 0.4.15, iana-time-zone 0.1.65, iana-time-zone-haiku 0.1.2, idna 1.1.0, inout 0.2.6, io-kit-sys 0.5.0, ipnet 2.12.3, itoa 1.0.19, jni 0.22.4, jni-macros 0.22.4, jni-sys 0.3.1, jni-sys 0.4.1, jni-sys-macros 0.4.1, jpeg-decoder 0.3.2, js-sys 0.3.107, jsonptr 0.8.2, keyboard-types 0.8.3, lazy_static 1.5.1, libc 0.2.191, litrs 1.1.0, lock_api 0.4.14, log 0.4.35, markup5ever 0.40.0, mime 0.3.18, ndk 0.9.0, ndk-context 0.1.1, ndk-sys 0.6.0+11769913, notify-rust 4.19.0, num 0.4.3, num-bigint 0.4.8, num-complex 0.4.6, num-conv 0.2.2, num-derive 0.4.2, num-integer 0.1.47, num-iter 0.1.46, num-rational 0.4.2, num-traits 0.2.19, once_cell 1.21.4, ordered-stream 0.2.0, parking_lot 0.12.5, parking_lot_core 0.9.12, percent-encoding 2.3.2, piper 0.2.5, pkg-config 0.3.34, png 0.18.1, powerfmt 0.2.1, ppv-lite86 0.2.21, primal-check 0.3.4, proc-macro-crate 3.5.0, proc-macro2 1.0.107, qrcode 0.15.0, quote 1.0.47, rand 0.10.4, rand 0.9.5, rand_chacha 0.9.0, rand_core 0.10.1, rand_core 0.9.5, rayon 1.12.0, rayon-core 1.13.0, ref-cast 1.0.27, ref-cast-impl 1.0.27, regex 1.13.2, regex-automata 0.4.19, regex-syntax 0.8.12, reqwest 0.13.5, rhai 1.27.0, rhai_codegen 3.3.0, rustc_version 0.4.1, rustfft 6.4.1, rustls-pki-types 1.16.0, rustversion 1.0.23, scopeguard 1.2.0, secret-service 6.0.0, semver 1.0.28, serde 1.0.229, serde-untagged 0.1.9, serde_core 1.0.229, serde_derive 1.0.229, serde_derive_internals 0.29.1, serde_json 1.0.154, serde_path_to_error 0.1.20, serde_repr 0.1.21, serde_spanned 1.1.3, serde_with 3.25.0, serde_with_macros 3.25.0, serialize-to-javascript 0.1.2, serialize-to-javascript-impl 0.1.2, servo_arc 0.5.0, sha1 0.10.7, sha1 0.11.0, sha2 0.11.3, shlex 2.0.1, signal-hook-registry 1.4.8, simdutf8 0.1.5, siphasher 1.0.4, smallvec 1.16.6, socket2 0.6.5, softbuffer 0.4.8, stable_deref_trait 1.2.1, static_assertions 1.1.0, strength_reduce 0.2.4, string_cache 0.11.0, string_cache_codegen 0.11.2, swift-rs 1.0.9, syn 2.0.119, syn 3.0.10, system-deps 7.0.8, system-deps 9.0.1, tao-macros 0.1.4, tauri-winrt-notification 0.8.1, tempfile 3.27.0, tendril 0.5.1, thin-vec 0.2.21, thiserror 1.0.69, thiserror 2.0.21, thiserror-impl 1.0.69, thiserror-impl 2.0.21, thread_local 1.1.10, time 0.3.55, time-core 0.1.9, time-macros 0.2.32, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.21+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spec-1.1.0, transpose 0.2.3, tray-icon 0.27.0, tungstenite 0.29.0, tungstenite 0.30.0, typed-path 0.13.0, typeid 1.0.3, typenum 1.20.1, unicase 2.10.0, unicode-segmentation 1.13.3, ureq 3.5.2, ureq-proto 0.7.1, url 2.5.9, utf8-zero 0.8.1, utoipa 6.0.0, utoipa-gen 6.0.1, wasm-bindgen 0.2.130, wasm-bindgen-futures 0.4.80, wasm-bindgen-macro 0.2.130, wasm-bindgen-macro-support 0.2.130, wasm-bindgen-shared 0.2.130, wasm-streams 0.5.0, web-sys 0.3.107, web-time 1.1.0, web_atoms 0.3.0, windows 0.62.2, windows-collections 0.3.2, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-interface 0.59.3, windows-link 0.101.0, windows-link 0.2.1, windows-numerics 0.3.1, windows-registry 0.6.1, windows-result 0.4.1, windows-strings 0.5.1, windows-sys 0.101.0, windows-sys 0.45.0, windows-sys 0.52.0, windows-sys 0.61.2, windows-targets 0.42.2, windows-targets 0.52.6, windows-threading 0.2.1, windows-version 0.1.7, windows_aarch64_gnullvm 0.42.2, windows_aarch64_gnullvm 0.52.6, windows_aarch64_msvc 0.42.2, windows_aarch64_msvc 0.52.6, windows_i686_gnu 0.42.2, windows_i686_gnu 0.52.6, windows_i686_gnullvm 0.52.6, windows_i686_msvc 0.42.2, windows_i686_msvc 0.52.6, windows_x86_64_gnu 0.42.2, windows_x86_64_gnu 0.52.6, windows_x86_64_gnullvm 0.42.2, windows_x86_64_gnullvm 0.52.6, windows_x86_64_msvc 0.42.2, windows_x86_64_msvc 0.52.6

</details>

<details><summary>MIT (150)</summary>

alsa-sys 0.4.0, atk 0.19.0, atk-sys 0.19.0, auto-launch 0.6.0, axum 0.8.9, axum-core 0.5.6, block2 0.6.2, bytes 1.12.2, cairo-rs 0.22.11, cairo-sys-rs 0.22.9, cargo_metadata 0.23.1, castaway 0.2.4, cfb 0.14.0, cfg_aliases 0.2.2, combine 4.6.9, compact_str 0.10.0, crunchy 0.2.4, darling 0.24.1, darling_core 0.24.1, darling_macro 0.24.1, data-encoding 2.11.1, derive_more 2.1.1, derive_more-impl 2.1.1, dlopen2 0.8.2, dlopen2_derive 0.4.3, dom_query 0.30.0, embed-resource 3.0.12, endi 1.1.1, enum-primitive-derive 0.3.0, gdk 0.19.0, gdk-pixbuf 0.22.11, gdk-pixbuf-sys 0.22.9, gdk-sys 0.19.0, gdkwayland-sys 0.19.0, gdkx11 0.19.0, gdkx11-sys 0.19.0, generic-array 0.14.7, gio 0.22.11, gio-sys 0.22.11, glib 0.22.11, glib-macros 0.22.11, glib-sys 0.22.11, gobject-sys 0.22.9, gtk 0.19.0, gtk-sys 0.19.0, gtk3-macros 0.19.0, http-body 1.1.0, http-body-util 0.1.5, http-range-header 0.4.2, hyper 1.13.0, hyper-util 0.1.21, ico 0.6.0, infer 0.22.0, javascriptcore-rs 2.1.0, javascriptcore-rs-sys 2.1.0, libredox 0.1.25, libsqlite3-sys 0.40.0, matchers 0.2.0, memoffset 0.9.1, mime_guess 2.0.5, minisign-verify 0.3.0, mio 1.2.5, new_debug_unreachable 1.0.6, nix 0.31.4, nix 0.32.0, nu-ansi-term 0.50.3, objc2 0.6.5, objc2-encode 4.1.0, objc2-foundation 0.3.2, os_info 3.15.0, pango 0.22.9, pango-sys 0.22.11, phf 0.14.0, phf_codegen 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0, plist 1.10.5, precomputed-hash 0.1.1, pulseaudio 0.3.2, quick-xml 0.42.0, redox_syscall 0.5.18, redox_users 0.5.3, rfd 0.18.0, rsqlite-vfs 0.2.0, rusqlite 0.43.0, schemars 0.8.22, schemars 0.9.0, schemars 1.2.3, schemars_derive 0.8.22, sgp4 2.4.0, sharded-slab 0.1.7, simd-adler32 0.3.10, slab 0.4.12, smappservice-rs 0.1.3, socket-pktinfo 0.4.2, soup3 0.9.0, soup3-sys 0.9.0, spin 0.9.9, sqlite-wasm-rs 0.6.3, strsim 0.11.1, synstructure 0.14.0, tauri-winres 0.3.7, tokio 1.54.1, tokio-macros 2.7.2, tokio-tungstenite 0.29.0, tokio-tungstenite 0.30.0, tokio-util 0.7.20, tower 0.5.3, tower-http 0.6.11, tower-http 0.7.1, tower-layer 0.3.3, tower-service 0.3.3, tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36, tracing-log 0.2.0, tracing-subscriber 0.3.23, try-lock 0.2.5, uds_windows 1.2.1, urlpattern 0.6.0, valuable 0.1.1, version-compare 0.2.1, vswhom 0.1.0, vswhom-sys 0.1.3, want 0.3.2, webkit2gtk 3.1.0, webkit2gtk-sys 3.1.0, webview2-com 0.39.1, webview2-com-macros 0.8.1, webview2-com-sys 0.39.1, winnow 1.0.5, winreg 0.56.0, x11 2.21.0, x11-dl 2.21.0, zbus 5.19.0, zbus 6.6.0, zbus_macros 5.19.0, zbus_macros 6.6.0, zbus_names 4.3.5, zbus_utils 6.2.0, zcheapstr 1.4.0, zip 9.9.0, zmij 1.0.23, zocket 0.2.1, zruntime 0.2.4, zruntime 0.2.5, zvariant 5.15.1, zvariant_derive 5.15.1, zvariant_utils 4.2.0

</details>

<details><summary>Apache-2.0 OR MIT (58)</summary>

async-channel 2.5.0, async-executor 1.14.1, async-io 2.6.0, async-lock 3.5.0, async-process 2.5.0, async-signal 0.2.14, async-task 4.7.1, atomic-waker 1.1.2, autocfg 1.5.1, bit-set 0.11.1, bit-vec 0.10.2, blocking 1.7.0, cargo_toml 1.0.1, cmov 0.5.4, concurrent-queue 2.5.0, const-oid 0.10.3, ctor 1.0.14, ctutils 0.4.9, equivalent 1.0.3, event-listener 5.4.2, event-listener-strategy 0.5.4, fastrand 2.5.0, futures-lite 2.6.1, futures-lite 2.7.0, idna_adapter 1.2.2, indexmap 1.9.3, indexmap 2.14.2, libappindicator 0.10.0, libappindicator-sys 0.10.0, link-section 0.19.4, mdns-sd 0.22.1, muda 0.22.0, nusb 0.2.9, parking 2.2.1, pin-project-lite 0.2.19, polling 3.11.0, portable-atomic 1.15.0, portable-atomic-util 0.2.8, rustc-hash 2.1.3, simd_cesu8 1.2.0, tauri 2.13.0, tauri-build 2.8.0, tauri-codegen 2.8.0, tauri-macros 2.8.0, tauri-plugin 2.8.0, tauri-plugin-autostart 2.7.0, tauri-plugin-notification 2.8.1, tauri-plugin-single-instance 2.5.5, tauri-runtime 2.13.0, tauri-runtime-wry 2.13.0, tauri-utils 2.11.0, utf8_iter 1.1.0, utf_types 1.0.0, uuid 1.29.3, window-vibrancy 0.8.1, wry 0.58.2, zeroize 1.9.2, zeroize_derive 1.5.0

</details>

<details><summary>Zlib OR Apache-2.0 OR MIT (24)</summary>

bytemuck 1.25.2, dispatch2 0.3.1, objc2-app-kit 0.3.2, objc2-audio-toolbox 0.3.2, objc2-avf-audio 0.3.2, objc2-cloud-kit 0.3.2, objc2-core-audio 0.3.2, objc2-core-audio-types 0.3.2, objc2-core-data 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-core-image 0.3.2, objc2-core-location 0.3.2, objc2-core-text 0.3.2, objc2-exception-helper 0.1.1, objc2-io-surface 0.3.2, objc2-quartz-core 0.3.2, objc2-security 0.3.2, objc2-service-management 0.3.2, objc2-ui-kit 0.3.2, objc2-uniform-type-identifiers 0.3.2, objc2-user-notifications 0.3.2, objc2-web-kit 0.3.2, tinyvec 1.13.3

</details>

<details><summary>MIT/Apache-2.0 (18)</summary>

bitflags 1.3.2, bs58 0.5.1, coreaudio-rs 0.14.2, fallible-iterator 0.3.0, fallible-streaming-iterator 0.1.9, foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1, ident_case 1.0.1, jni 0.21.1, json-patch 5.0.0, mac-notification-sys 0.6.15, serde_urlencoded 0.7.1, vcpkg 0.2.15, version_check 0.9.5, winapi 0.3.9, winapi-i686-pc-windows-gnu 0.4.0, winapi-x86_64-pc-windows-gnu 0.4.0

</details>

<details><summary>Unicode-3.0 (18)</summary>

icu_collections 2.4.0, icu_locale_core 2.4.0, icu_normalizer 2.4.0, icu_normalizer_data 2.4.0, icu_properties 2.4.0, icu_properties_data 2.4.0, icu_provider 2.4.0, litemap 0.8.3, potential_utf 0.1.6, tinystr 0.8.5, writeable 0.6.4, yoke 0.8.4, yoke-derive 0.8.4, zerofrom 0.1.8, zerofrom-derive 0.1.8, zerotrie 0.2.5, zerovec 0.11.9, zerovec-derive 0.11.7

</details>

<details><summary>Unlicense OR MIT (14)</summary>

aho-corasick 1.1.5, byteorder 1.5.1, jiff 0.2.46, jiff 1.1.0, jiff-core 0.1.8, jiff-core 1.1.0, jiff-static 0.2.46, jiff-static 1.1.0, jiff-tzdb 0.1.10, jiff-tzdb 1.0.0, jiff-tzdb-platform 0.1.3, jiff-tzdb-platform 1.0.0, memchr 2.8.3, winapi-util 0.1.11

</details>

<details><summary>MPL-2.0 (6)</summary>

audio_thread_priority 0.35.1, cssparser 0.38.0, cssparser-macros 0.7.1, dtoa-short 0.3.5, option-ext 0.2.0, selectors 0.41.0

</details>

<details><summary>Apache-2.0 (5)</summary>

cpal 0.18.2, rtlsdr-nusb 0.3.1, sync_wrapper 1.0.2, tao 0.38.0, zopfli 0.8.4

</details>

<details><summary>Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT (5)</summary>

linux-raw-sys 0.12.1, rustix 1.1.6, wasi 0.11.1+wasi-snapshot-preview1, wasip2 1.0.4+wasi-0.2.12, wit-bindgen 0.57.1

</details>

<details><summary>Apache-2.0/MIT (5)</summary>

alsa 0.11.0, cesu8 1.1.0, dbus 0.9.12, flume 0.12.0, libdbus-sys 0.2.7

</details>

<details><summary>BSD-2-Clause OR MIT OR Apache-2.0 (3)</summary>

mach2 0.4.3, mach2 0.5.0, mach2 0.6.0

</details>

<details><summary>BSD-3-Clause (3)</summary>

alloc-no-stdlib 3.0.0, alloc-stdlib 0.3.0, subtle 2.6.1

</details>

<details><summary>ISC (3)</summary>

libloading 0.9.1, rustls-webpki 0.103.17, untrusted 0.9.0

</details>

<details><summary>BSD-2-Clause (2)</summary>

openjp2 0.7.2, openjp2-ctypes 0.7.2

</details>

<details><summary>BSD-2-Clause OR Apache-2.0 OR MIT (2)</summary>

zerocopy 0.8.66, zerocopy-derive 0.8.66

</details>

<details><summary>BSD-3-Clause OR MIT OR Apache-2.0 (2)</summary>

num_enum 0.7.6, num_enum_derive 0.7.6

</details>

<details><summary>CC0-1.0 OR MIT-0 OR Apache-2.0 (2)</summary>

constant_time_eq 0.6.2, dunce 1.0.5

</details>

<details><summary>MIT OR Apache-2.0 OR LGPL-2.1-or-later (2)</summary>

r-efi 5.3.0, r-efi 6.0.0

</details>

<details><summary>MIT OR Apache-2.0 OR Zlib (2)</summary>

raw-window-handle 0.6.2, static_vcruntime 3.0.0

</details>

<details><summary>MIT OR Zlib OR Apache-2.0 (2)</summary>

miniz_oxide 0.8.9, miniz_oxide 0.9.1

</details>

<details><summary>Unlicense/MIT (2)</summary>

same-file 1.0.6, walkdir 2.5.1

</details>

<details><summary>Zlib (2)</summary>

foldhash 0.2.0, zlib-rs 0.6.9

</details>

<details><summary>(MIT OR Apache-2.0) AND Unicode-3.0 (1)</summary>

unicode-ident 1.0.27

</details>

<details><summary>0BSD OR MIT OR Apache-2.0 (1)</summary>

adler2 2.0.1

</details>

<details><summary>Apache-2.0 / MIT (1)</summary>

fnv 1.0.7

</details>

<details><summary>Apache-2.0 AND ISC (1)</summary>

ring 0.17.14

</details>

<details><summary>Apache-2.0 AND MIT (1)</summary>

dpi 0.1.2

</details>

<details><summary>Apache-2.0 OR BSL-1.0 (1)</summary>

ryu 1.0.23

</details>

<details><summary>Apache-2.0 OR ISC OR MIT (1)</summary>

rustls 0.23.47

</details>

<details><summary>Apache-2.0 WITH LLVM-exception (1)</summary>

target-lexicon 0.13.5

</details>

<details><summary>BSD-3-Clause AND MIT (1)</summary>

brotli 9.1.3

</details>

<details><summary>BSD-3-Clause/MIT (1)</summary>

brotli-decompressor 6.4.1

</details>

<details><summary>CC0-1.0 (1)</summary>

tiny-keccak 2.0.2

</details>

<details><summary>CDLA-Permissive-2.0 (1)</summary>

webpki-roots 1.0.12

</details>

<details><summary>MIT AND BSD-3-Clause (1)</summary>

matchit 0.8.4

</details>

<details><summary>MIT OR BSD-3-Clause (1)</summary>

if-addrs 0.15.0

</details>

<details><summary>MPL-2.0+ (1)</summary>

smartstring 1.0.1

</details>

## Interfaccia (solo cio' che finisce nel programma): 17 pacchetti

| Licenza | Pacchetti |
|---|---|
| MIT | 9 |
| ISC | 5 |
| OFL-1.1 | 2 |
| BSD-2-Clause | 1 |

<details><summary>MIT (9)</summary>

@tanstack/query-core 5.108.4, @tanstack/react-query 5.108.4, commander 2.20.3, flag-icons 7.6.0, react 19.3.1, react-dom 19.3.1, scheduler 0.28.0, zod 4.6.7, zustand 5.1.0

</details>

<details><summary>ISC (5)</summary>

d3-array 3.2.4, d3-geo 3.1.2, internmap 2.0.3, topojson-client 3.1.0, world-atlas 2.0.2

</details>

<details><summary>OFL-1.1 (2)</summary>

@fontsource/ibm-plex-sans 5.3.0, @fontsource/jetbrains-mono 5.3.0

</details>

<details><summary>BSD-2-Clause (1)</summary>

leaflet 1.9.4

</details>

## Immagini incluse

- `app/public/maps/terra-*.jpg`: NASA Earth Observatory, Blue Marble Next Generation (giorno) e Black Marble (luci notturne), <https://visibleearth.nasa.gov>. Immagini della NASA di pubblico dominio, a uso libero con citazione della fonte («NASA Earth Observatory»). Usate nella mappa «Terra» dei Satelliti e nella vista «Terra» di Lorenzo, dove il credito e' scritto sulla mappa.
