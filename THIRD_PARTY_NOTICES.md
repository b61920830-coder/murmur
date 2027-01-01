# Third-Party Notices

Murmur's own code is licensed under the [MIT License](LICENSE). The following third-party components remain under their respective licenses.

## Speech recognition

| Component | How Murmur uses it | License |
| --- | --- | --- |
| [TinyASR](https://github.com/dkaraush/tinyasr/tree/caecfc07cc1ebc5cc13337642ae7641c56455a6d) from Telegram | Rust library compiled into Murmur, pinned to revision `caecfc07cc1ebc5cc13337642ae7641c56455a6d` | Apache-2.0 |
| [TinyASR models](https://huggingface.co/TelegramMessenger/TinyASR): `en-ru-uk.tzf` and `tinypar.tpar` | Downloaded at build time and bundled unchanged in the Windows installer and portable ZIP | Apache-2.0 |
| [Silero VAD](https://github.com/snakers4/silero-vad): `silero_vad.onnx` | Downloaded from the TinyASR model repository and bundled unchanged for voice activity detection | MIT |

The models are not stored in this source repository. According to the TinyASR model card, its models were trained primarily on [YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (ESPnet, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)); see the dataset card for per-source attribution.

## Main dependencies

| Dependency | Purpose | License |
| --- | --- | --- |
| [Tauri](https://github.com/tauri-apps/tauri) 2.13.1 | Desktop application framework | Apache-2.0 OR MIT |
| [tauri-build](https://crates.io/crates/tauri-build) 2.8.1 | Build-time Tauri integration | Apache-2.0 OR MIT |
| [@tauri-apps/cli](https://www.npmjs.com/package/@tauri-apps/cli) 2.x | Build tool; not bundled in the app | Apache-2.0 OR MIT |
| [serde](https://crates.io/crates/serde) 1.0.230 | Serialization | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json) 1.0.158 | Local JSON storage | MIT OR Apache-2.0 |
| [cpal](https://crates.io/crates/cpal) 0.15.3 | Microphone capture | Apache-2.0 |
| [arboard](https://crates.io/crates/arboard) 3.7.0 | Clipboard access | MIT OR Apache-2.0 |
| [windows](https://crates.io/crates/windows) 0.58.0 | Windows API bindings | MIT OR Apache-2.0 |
| [TinyASR](https://github.com/dkaraush/tinyasr) 0.1.0 | Offline speech recognition | Apache-2.0 |

The frontend is plain HTML, CSS, and JavaScript, with no bundled JavaScript libraries. On Windows, Tauri uses Microsoft Edge WebView2, which is provided by Microsoft under its own terms.

## All locked Rust dependencies

The list below covers every external package version in `Cargo.lock`, including build dependencies and packages used only on other platforms. Each package name links to its source on crates.io or, for TinyASR, GitHub. Where a package offers a choice of licenses, it may be used under any of the offered licenses.

| Package | Version | License |
| --- | --- | --- |
| [adler2](https://crates.io/crates/adler2/2.0.1) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| [adler32furious](https://crates.io/crates/adler32furious/0.1.3) | 0.1.3 | MIT OR Apache-2.0 |
| [aho-corasick](https://crates.io/crates/aho-corasick/1.1.5) | 1.1.5 | Unlicense OR MIT |
| [alloc-no-stdlib](https://crates.io/crates/alloc-no-stdlib/3.0.0) | 3.0.0 | BSD-3-Clause |
| [alloc-stdlib](https://crates.io/crates/alloc-stdlib/0.3.0) | 0.3.0 | BSD-3-Clause |
| [alsa](https://crates.io/crates/alsa/0.9.1) | 0.9.1 | Apache-2.0/MIT |
| [alsa-sys](https://crates.io/crates/alsa-sys/0.3.1) | 0.3.1 | MIT |
| [anyhow](https://crates.io/crates/anyhow/1.0.106) | 1.0.106 | MIT OR Apache-2.0 |
| [arboard](https://crates.io/crates/arboard/3.7.0) | 3.7.0 | MIT OR Apache-2.0 |
| [async-channel](https://crates.io/crates/async-channel/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [atk](https://crates.io/crates/atk/0.19.0) | 0.19.0 | MIT |
| [atk-sys](https://crates.io/crates/atk-sys/0.19.0) | 0.19.0 | MIT |
| [atomic-waker](https://crates.io/crates/atomic-waker/1.1.2) | 1.1.2 | Apache-2.0 OR MIT |
| [autocfg](https://crates.io/crates/autocfg/1.5.2) | 1.5.2 | Apache-2.0 OR MIT |
| [base64](https://crates.io/crates/base64/0.21.7) | 0.21.7 | MIT OR Apache-2.0 |
| [base64](https://crates.io/crates/base64/0.23.1) | 0.23.1 | MIT OR Apache-2.0 |
| [bindgen](https://crates.io/crates/bindgen/0.72.1) | 0.72.1 | BSD-3-Clause |
| [bit-set](https://crates.io/crates/bit-set/0.11.1) | 0.11.1 | Apache-2.0 OR MIT |
| [bit-vec](https://crates.io/crates/bit-vec/0.10.2) | 0.10.2 | Apache-2.0 OR MIT |
| [bitflags](https://crates.io/crates/bitflags/1.3.2) | 1.3.2 | MIT/Apache-2.0 |
| [bitflags](https://crates.io/crates/bitflags/2.13.4) | 2.13.4 | MIT OR Apache-2.0 |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.3) | 0.12.3 | MIT OR Apache-2.0 |
| [block2](https://crates.io/crates/block2/0.6.2) | 0.6.2 | MIT |
| [brotli](https://crates.io/crates/brotli/9.1.6) | 9.1.6 | BSD-3-Clause AND MIT |
| [brotli-decompressor](https://crates.io/crates/brotli-decompressor/6.4.2) | 6.4.2 | BSD-3-Clause/MIT |
| [bumpalo](https://crates.io/crates/bumpalo/3.20.4) | 3.20.4 | MIT OR Apache-2.0 |
| [bytemuck](https://crates.io/crates/bytemuck/1.25.2) | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| [byteorder](https://crates.io/crates/byteorder/1.5.1) | 1.5.1 | Unlicense OR MIT |
| [byteorder-lite](https://crates.io/crates/byteorder-lite/0.1.0) | 0.1.0 | Unlicense OR MIT |
| [bytes](https://crates.io/crates/bytes/1.12.2) | 1.12.2 | MIT |
| [cairo-rs](https://crates.io/crates/cairo-rs/0.22.11) | 0.22.11 | MIT |
| [cairo-sys-rs](https://crates.io/crates/cairo-sys-rs/0.22.9) | 0.22.9 | MIT |
| [camino](https://crates.io/crates/camino/1.2.6) | 1.2.6 | MIT OR Apache-2.0 |
| [cargo-platform](https://crates.io/crates/cargo-platform/0.3.5) | 0.3.5 | MIT OR Apache-2.0 |
| [cargo_metadata](https://crates.io/crates/cargo_metadata/0.23.1) | 0.23.1 | MIT |
| [cargo_toml](https://crates.io/crates/cargo_toml/1.0.1) | 1.0.1 | Apache-2.0 OR MIT |
| [cc](https://crates.io/crates/cc/1.16.0) | 1.16.0 | MIT OR Apache-2.0 |
| [cesu8](https://crates.io/crates/cesu8/1.1.0) | 1.1.0 | Apache-2.0/MIT |
| [cexpr](https://crates.io/crates/cexpr/0.6.0) | 0.6.0 | Apache-2.0/MIT |
| [cfb](https://crates.io/crates/cfb/0.14.0) | 0.14.0 | MIT |
| [cfg-expr](https://crates.io/crates/cfg-expr/0.20.11) | 0.20.11 | MIT OR Apache-2.0 |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | MIT OR Apache-2.0 |
| [clang-sys](https://crates.io/crates/clang-sys/1.9.1) | 1.9.1 | Apache-2.0 |
| [clipboard-win](https://crates.io/crates/clipboard-win/5.5.1) | 5.5.1 | BSL-1.0 |
| [combine](https://crates.io/crates/combine/4.6.10) | 4.6.10 | MIT |
| [concurrent-queue](https://crates.io/crates/concurrent-queue/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [const-oid](https://crates.io/crates/const-oid/0.10.3) | 0.10.3 | Apache-2.0 OR MIT |
| [cookie](https://crates.io/crates/cookie/0.18.4) | 0.18.4 | MIT OR Apache-2.0 |
| [core-foundation-sys](https://crates.io/crates/core-foundation-sys/0.8.7) | 0.8.7 | MIT OR Apache-2.0 |
| [coreaudio-rs](https://crates.io/crates/coreaudio-rs/0.11.3) | 0.11.3 | MIT/Apache-2.0 |
| [coreaudio-sys](https://crates.io/crates/coreaudio-sys/0.2.18) | 0.2.18 | MIT |
| [cpal](https://crates.io/crates/cpal/0.15.3) | 0.15.3 | Apache-2.0 |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [crc32fast](https://crates.io/crates/crc32fast/1.5.6) | 1.5.6 | MIT OR Apache-2.0 |
| [crossbeam-channel](https://crates.io/crates/crossbeam-channel/0.5.17) | 0.5.17 | MIT OR Apache-2.0 |
| [crossbeam-utils](https://crates.io/crates/crossbeam-utils/0.8.23) | 0.8.23 | MIT OR Apache-2.0 |
| [crunchy](https://crates.io/crates/crunchy/0.2.4) | 0.2.4 | MIT |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | MIT OR Apache-2.0 |
| [cssparser](https://crates.io/crates/cssparser/0.38.0) | 0.38.0 | MPL-2.0 |
| [cssparser-macros](https://crates.io/crates/cssparser-macros/0.7.1) | 0.7.1 | MPL-2.0 |
| [ctor](https://crates.io/crates/ctor/1.0.15) | 1.0.15 | Apache-2.0 OR MIT |
| [darling](https://crates.io/crates/darling/0.24.1) | 0.24.1 | MIT |
| [darling_core](https://crates.io/crates/darling_core/0.24.1) | 0.24.1 | MIT |
| [darling_macro](https://crates.io/crates/darling_macro/0.24.1) | 0.24.1 | MIT |
| [dasp_sample](https://crates.io/crates/dasp_sample/0.11.0) | 0.11.0 | MIT OR Apache-2.0 |
| [dbus](https://crates.io/crates/dbus/0.9.12) | 0.9.12 | Apache-2.0/MIT |
| [deranged](https://crates.io/crates/deranged/0.5.9) | 0.5.9 | MIT OR Apache-2.0 |
| [derive_more](https://crates.io/crates/derive_more/2.1.1) | 2.1.1 | MIT |
| [derive_more-impl](https://crates.io/crates/derive_more-impl/2.1.1) | 2.1.1 | MIT |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | MIT OR Apache-2.0 |
| [dirs](https://crates.io/crates/dirs/7.0.0) | 7.0.0 | MIT OR Apache-2.0 |
| [dirs-sys](https://crates.io/crates/dirs-sys/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [dispatch2](https://crates.io/crates/dispatch2/0.3.1) | 0.3.1 | Zlib OR Apache-2.0 OR MIT |
| [displaydoc](https://crates.io/crates/displaydoc/0.2.7) | 0.2.7 | MIT OR Apache-2.0 |
| [dlopen2](https://crates.io/crates/dlopen2/0.8.2) | 0.8.2 | MIT |
| [dlopen2_derive](https://crates.io/crates/dlopen2_derive/0.4.3) | 0.4.3 | MIT |
| [dom_query](https://crates.io/crates/dom_query/0.30.1) | 0.30.1 | MIT |
| [dpi](https://crates.io/crates/dpi/0.1.2) | 0.1.2 | Apache-2.0 AND MIT |
| [dtoa](https://crates.io/crates/dtoa/1.0.11) | 1.0.11 | MIT OR Apache-2.0 |
| [dtoa-short](https://crates.io/crates/dtoa-short/0.3.5) | 0.3.5 | MPL-2.0 |
| [dunce](https://crates.io/crates/dunce/1.0.5) | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| [dyn-clone](https://crates.io/crates/dyn-clone/1.0.20) | 1.0.20 | MIT OR Apache-2.0 |
| [either](https://crates.io/crates/either/1.19.0) | 1.19.0 | MIT OR Apache-2.0 |
| [embed-resource](https://crates.io/crates/embed-resource/3.0.12) | 3.0.12 | MIT |
| [embed_plist](https://crates.io/crates/embed_plist/1.2.2) | 1.2.2 | MIT OR Apache-2.0 |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | Apache-2.0 OR MIT |
| [erased-serde](https://crates.io/crates/erased-serde/0.4.12) | 0.4.12 | MIT OR Apache-2.0 |
| [errno](https://crates.io/crates/errno/0.3.15) | 0.3.15 | MIT OR Apache-2.0 |
| [error-code](https://crates.io/crates/error-code/3.4.1) | 3.4.1 | BSL-1.0 |
| [event-listener](https://crates.io/crates/event-listener/5.4.2) | 5.4.2 | Apache-2.0 OR MIT |
| [event-listener-strategy](https://crates.io/crates/event-listener-strategy/0.5.4) | 0.5.4 | Apache-2.0 OR MIT |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [fax](https://crates.io/crates/fax/0.2.7) | 0.2.7 | MIT |
| [fdeflate](https://crates.io/crates/fdeflate/0.3.7) | 0.3.7 | MIT OR Apache-2.0 |
| [field-offset](https://crates.io/crates/field-offset/0.3.8) | 0.3.8 | MIT OR Apache-2.0 |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.18) | 0.1.18 | MIT OR Apache-2.0 |
| [flate2](https://crates.io/crates/flate2/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [fnv](https://crates.io/crates/fnv/1.0.7) | 1.0.7 | Apache-2.0 / MIT |
| [foldhash](https://crates.io/crates/foldhash/0.2.0) | 0.2.0 | Zlib |
| [form_urlencoded](https://crates.io/crates/form_urlencoded/1.2.3) | 1.2.3 | MIT OR Apache-2.0 |
| [futures-channel](https://crates.io/crates/futures-channel/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-core](https://crates.io/crates/futures-core/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-executor](https://crates.io/crates/futures-executor/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-io](https://crates.io/crates/futures-io/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-macro](https://crates.io/crates/futures-macro/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-sink](https://crates.io/crates/futures-sink/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-task](https://crates.io/crates/futures-task/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-util](https://crates.io/crates/futures-util/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [gdk](https://crates.io/crates/gdk/0.19.0) | 0.19.0 | MIT |
| [gdk-pixbuf](https://crates.io/crates/gdk-pixbuf/0.22.11) | 0.22.11 | MIT |
| [gdk-pixbuf-sys](https://crates.io/crates/gdk-pixbuf-sys/0.22.9) | 0.22.9 | MIT |
| [gdk-sys](https://crates.io/crates/gdk-sys/0.19.0) | 0.19.0 | MIT |
| [gdkwayland-sys](https://crates.io/crates/gdkwayland-sys/0.19.0) | 0.19.0 | MIT |
| [gdkx11](https://crates.io/crates/gdkx11/0.19.0) | 0.19.0 | MIT |
| [gdkx11-sys](https://crates.io/crates/gdkx11-sys/0.19.0) | 0.19.0 | MIT |
| [gethostname](https://crates.io/crates/gethostname/1.1.0) | 1.1.0 | Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.3.4) | 0.3.4 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.4.4 | MIT OR Apache-2.0 |
| [gio](https://crates.io/crates/gio/0.22.11) | 0.22.11 | MIT |
| [gio-sys](https://crates.io/crates/gio-sys/0.22.11) | 0.22.11 | MIT |
| [glib](https://crates.io/crates/glib/0.22.11) | 0.22.11 | MIT |
| [glib-macros](https://crates.io/crates/glib-macros/0.22.11) | 0.22.11 | MIT |
| [glib-sys](https://crates.io/crates/glib-sys/0.22.11) | 0.22.11 | MIT |
| [glob](https://crates.io/crates/glob/0.3.4) | 0.3.4 | MIT OR Apache-2.0 |
| [gobject-sys](https://crates.io/crates/gobject-sys/0.22.9) | 0.22.9 | MIT |
| [gtk](https://crates.io/crates/gtk/0.19.0) | 0.19.0 | MIT |
| [gtk-sys](https://crates.io/crates/gtk-sys/0.19.0) | 0.19.0 | MIT |
| [gtk3-macros](https://crates.io/crates/gtk3-macros/0.19.0) | 0.19.0 | MIT |
| [half](https://crates.io/crates/half/2.7.1) | 2.7.1 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.17.2 | MIT OR Apache-2.0 |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [html5ever](https://crates.io/crates/html5ever/0.40.1) | 0.40.1 | MIT OR Apache-2.0 |
| [http](https://crates.io/crates/http/1.6.0) | 1.6.0 | MIT OR Apache-2.0 |
| [http-body](https://crates.io/crates/http-body/1.1.0) | 1.1.0 | MIT |
| [http-body-util](https://crates.io/crates/http-body-util/0.1.5) | 0.1.5 | MIT |
| [httparse](https://crates.io/crates/httparse/1.10.1) | 1.10.1 | MIT OR Apache-2.0 |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.16) | 0.4.16 | MIT OR Apache-2.0 |
| [hyper](https://crates.io/crates/hyper/1.13.1) | 1.13.1 | MIT |
| [hyper-util](https://crates.io/crates/hyper-util/0.1.23) | 0.1.23 | MIT |
| [ico](https://crates.io/crates/ico/0.6.0) | 0.6.0 | MIT |
| [icu_collections](https://crates.io/crates/icu_collections/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_locale_core](https://crates.io/crates/icu_locale_core/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_normalizer](https://crates.io/crates/icu_normalizer/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_properties](https://crates.io/crates/icu_properties/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_properties_data](https://crates.io/crates/icu_properties_data/2.4.0) | 2.4.0 | Unicode-3.0 |
| [icu_provider](https://crates.io/crates/icu_provider/2.4.0) | 2.4.0 | Unicode-3.0 |
| [ident_case](https://crates.io/crates/ident_case/1.0.1) | 1.0.1 | MIT/Apache-2.0 |
| [idna](https://crates.io/crates/idna/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [idna_adapter](https://crates.io/crates/idna_adapter/1.2.2) | 1.2.2 | Apache-2.0 OR MIT |
| [image](https://crates.io/crates/image/0.25.10) | 0.25.10 | MIT OR Apache-2.0 |
| [indexmap](https://crates.io/crates/indexmap/2.15.0) | 2.15.0 | Apache-2.0 OR MIT |
| [infer](https://crates.io/crates/infer/0.22.0) | 0.22.0 | MIT |
| [ipnet](https://crates.io/crates/ipnet/2.12.3) | 2.12.3 | MIT OR Apache-2.0 |
| [itertools](https://crates.io/crates/itertools/0.13.0) | 0.13.0 | MIT OR Apache-2.0 |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | MIT OR Apache-2.0 |
| [javascriptcore-rs](https://crates.io/crates/javascriptcore-rs/2.1.0) | 2.1.0 | MIT |
| [javascriptcore-rs-sys](https://crates.io/crates/javascriptcore-rs-sys/2.1.0) | 2.1.0 | MIT |
| [jni](https://crates.io/crates/jni/0.21.1) | 0.21.1 | MIT/Apache-2.0 |
| [jni-sys](https://crates.io/crates/jni-sys/0.3.1) | 0.3.1 | MIT OR Apache-2.0 |
| [jni-sys](https://crates.io/crates/jni-sys/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [jni-sys-macros](https://crates.io/crates/jni-sys-macros/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [jobserver](https://crates.io/crates/jobserver/0.1.36) | 0.1.36 | MIT OR Apache-2.0 |
| [js-sys](https://crates.io/crates/js-sys/0.3.109) | 0.3.109 | MIT OR Apache-2.0 |
| [json-patch](https://crates.io/crates/json-patch/5.0.0) | 5.0.0 | MIT/Apache-2.0 |
| [jsonptr](https://crates.io/crates/jsonptr/0.8.2) | 0.8.2 | MIT OR Apache-2.0 |
| [keyboard-types](https://crates.io/crates/keyboard-types/0.8.3) | 0.8.3 | MIT OR Apache-2.0 |
| [libappindicator](https://crates.io/crates/libappindicator/0.10.0) | 0.10.0 | Apache-2.0 OR MIT |
| [libappindicator-sys](https://crates.io/crates/libappindicator-sys/0.10.0) | 0.10.0 | Apache-2.0 OR MIT |
| [libc](https://crates.io/crates/libc/0.2.192) | 0.2.192 | MIT OR Apache-2.0 |
| [libdbus-sys](https://crates.io/crates/libdbus-sys/0.2.7) | 0.2.7 | Apache-2.0/MIT |
| [libloading](https://crates.io/crates/libloading/0.8.9) | 0.8.9 | ISC |
| [libloading](https://crates.io/crates/libloading/0.9.1) | 0.9.1 | ISC |
| [libredox](https://crates.io/crates/libredox/0.1.25) | 0.1.25 | MIT |
| [link-section](https://crates.io/crates/link-section/0.19.5) | 0.19.5 | Apache-2.0 OR MIT |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [litemap](https://crates.io/crates/litemap/0.8.3) | 0.8.3 | Unicode-3.0 |
| [lock_api](https://crates.io/crates/lock_api/0.4.14) | 0.4.14 | MIT OR Apache-2.0 |
| [log](https://crates.io/crates/log/0.4.35) | 0.4.35 | MIT OR Apache-2.0 |
| [mach2](https://crates.io/crates/mach2/0.4.3) | 0.4.3 | BSD-2-Clause OR MIT OR Apache-2.0 |
| [markup5ever](https://crates.io/crates/markup5ever/0.40.0) | 0.40.0 | MIT OR Apache-2.0 |
| [memchr](https://crates.io/crates/memchr/2.8.4) | 2.8.4 | Unlicense OR MIT |
| [memoffset](https://crates.io/crates/memoffset/0.9.1) | 0.9.1 | MIT |
| [mime](https://crates.io/crates/mime/0.3.18) | 0.3.18 | MIT OR Apache-2.0 |
| [minimal-lexical](https://crates.io/crates/minimal-lexical/0.2.1) | 0.2.1 | MIT/Apache-2.0 |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.8.9) | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| [mio](https://crates.io/crates/mio/1.2.6) | 1.2.6 | MIT |
| [moxcms](https://crates.io/crates/moxcms/0.8.2) | 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| [muda](https://crates.io/crates/muda/0.22.3) | 0.22.3 | Apache-2.0 OR MIT |
| [ndk](https://crates.io/crates/ndk/0.8.0) | 0.8.0 | MIT OR Apache-2.0 |
| [ndk](https://crates.io/crates/ndk/0.9.0) | 0.9.0 | MIT OR Apache-2.0 |
| [ndk-context](https://crates.io/crates/ndk-context/0.1.1) | 0.1.1 | MIT OR Apache-2.0 |
| [ndk-sys](https://crates.io/crates/ndk-sys/0.5.0+25.2.9519653) | 0.5.0+25.2.9519653 | MIT OR Apache-2.0 |
| [ndk-sys](https://crates.io/crates/ndk-sys/0.6.0+11769913) | 0.6.0+11769913 | MIT OR Apache-2.0 |
| [new_debug_unreachable](https://crates.io/crates/new_debug_unreachable/1.0.6) | 1.0.6 | MIT |
| [nom](https://crates.io/crates/nom/7.1.3) | 7.1.3 | MIT |
| [num-conv](https://crates.io/crates/num-conv/0.2.2) | 0.2.2 | MIT OR Apache-2.0 |
| [num-derive](https://crates.io/crates/num-derive/0.4.2) | 0.4.2 | MIT OR Apache-2.0 |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | MIT OR Apache-2.0 |
| [num_enum](https://crates.io/crates/num_enum/0.7.7) | 0.7.7 | BSD-3-Clause OR MIT OR Apache-2.0 |
| [num_enum_derive](https://crates.io/crates/num_enum_derive/0.7.7) | 0.7.7 | BSD-3-Clause OR MIT OR Apache-2.0 |
| [objc2](https://crates.io/crates/objc2/0.6.5) | 0.6.5 | MIT |
| [objc2-app-kit](https://crates.io/crates/objc2-app-kit/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-cloud-kit](https://crates.io/crates/objc2-cloud-kit/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-data](https://crates.io/crates/objc2-core-data/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-foundation](https://crates.io/crates/objc2-core-foundation/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-graphics](https://crates.io/crates/objc2-core-graphics/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-image](https://crates.io/crates/objc2-core-image/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-location](https://crates.io/crates/objc2-core-location/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-text](https://crates.io/crates/objc2-core-text/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-video](https://crates.io/crates/objc2-core-video/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-encode](https://crates.io/crates/objc2-encode/4.1.0) | 4.1.0 | MIT |
| [objc2-exception-helper](https://crates.io/crates/objc2-exception-helper/0.1.1) | 0.1.1 | Zlib OR Apache-2.0 OR MIT |
| [objc2-foundation](https://crates.io/crates/objc2-foundation/0.3.2) | 0.3.2 | MIT |
| [objc2-io-surface](https://crates.io/crates/objc2-io-surface/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-quartz-core](https://crates.io/crates/objc2-quartz-core/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-ui-kit](https://crates.io/crates/objc2-ui-kit/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-user-notifications](https://crates.io/crates/objc2-user-notifications/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-web-kit](https://crates.io/crates/objc2-web-kit/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [oboe](https://crates.io/crates/oboe/0.6.1) | 0.6.1 | Apache-2.0 |
| [oboe-sys](https://crates.io/crates/oboe-sys/0.6.1) | 0.6.1 | Apache-2.0 |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 |
| [option-ext](https://crates.io/crates/option-ext/0.2.0) | 0.2.0 | MPL-2.0 |
| [pango](https://crates.io/crates/pango/0.22.9) | 0.22.9 | MIT |
| [pango-sys](https://crates.io/crates/pango-sys/0.22.11) | 0.22.11 | MIT |
| [parking](https://crates.io/crates/parking/2.2.1) | 2.2.1 | Apache-2.0 OR MIT |
| [parking_lot](https://crates.io/crates/parking_lot/0.12.5) | 0.12.5 | MIT OR Apache-2.0 |
| [parking_lot_core](https://crates.io/crates/parking_lot_core/0.9.12) | 0.9.12 | MIT OR Apache-2.0 |
| [percent-encoding](https://crates.io/crates/percent-encoding/2.3.2) | 2.3.2 | MIT OR Apache-2.0 |
| [phf](https://crates.io/crates/phf/0.14.0) | 0.14.0 | MIT |
| [phf_codegen](https://crates.io/crates/phf_codegen/0.14.0) | 0.14.0 | MIT |
| [phf_generator](https://crates.io/crates/phf_generator/0.14.0) | 0.14.0 | MIT |
| [phf_macros](https://crates.io/crates/phf_macros/0.14.0) | 0.14.0 | MIT |
| [phf_shared](https://crates.io/crates/phf_shared/0.14.0) | 0.14.0 | MIT |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.19) | 0.2.19 | Apache-2.0 OR MIT |
| [pkg-config](https://crates.io/crates/pkg-config/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [plist](https://crates.io/crates/plist/1.11.1) | 1.11.1 | MIT |
| [png](https://crates.io/crates/png/0.18.1) | 0.18.1 | MIT OR Apache-2.0 |
| [potential_utf](https://crates.io/crates/potential_utf/0.1.6) | 0.1.6 | Unicode-3.0 |
| [powerfmt](https://crates.io/crates/powerfmt/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [precomputed-hash](https://crates.io/crates/precomputed-hash/0.1.1) | 0.1.1 | MIT |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.113) | 1.0.113 | MIT OR Apache-2.0 |
| [pxfm](https://crates.io/crates/pxfm/0.2.5) | 0.2.5 | BSD-3-Clause OR Apache-2.0 |
| [quick-error](https://crates.io/crates/quick-error/2.0.1) | 2.0.1 | MIT/Apache-2.0 |
| [quick-xml](https://crates.io/crates/quick-xml/0.43.0) | 0.43.0 | MIT |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 |
| [r-efi](https://crates.io/crates/r-efi/5.3.0) | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| [r-efi](https://crates.io/crates/r-efi/7.2.0) | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| [raw-window-handle](https://crates.io/crates/raw-window-handle/0.6.2) | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.5.18) | 0.5.18 | MIT |
| [redox_users](https://crates.io/crates/redox_users/0.5.3) | 0.5.3 | MIT |
| [regex](https://crates.io/crates/regex/1.13.2) | 1.13.2 | MIT OR Apache-2.0 |
| [regex-automata](https://crates.io/crates/regex-automata/0.4.19) | 0.4.19 | MIT OR Apache-2.0 |
| [regex-syntax](https://crates.io/crates/regex-syntax/0.8.12) | 0.8.12 | MIT OR Apache-2.0 |
| [reqwest](https://crates.io/crates/reqwest/0.13.6) | 0.13.6 | MIT OR Apache-2.0 |
| [rustc-hash](https://crates.io/crates/rustc-hash/2.1.5) | 2.1.5 | Apache-2.0 OR MIT |
| [rustc_version](https://crates.io/crates/rustc_version/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [rustix](https://crates.io/crates/rustix/1.1.7) | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | MIT OR Apache-2.0 |
| [same-file](https://crates.io/crates/same-file/1.0.6) | 1.0.6 | Unlicense/MIT |
| [schemars](https://crates.io/crates/schemars/0.8.22) | 0.8.22 | MIT |
| [schemars_derive](https://crates.io/crates/schemars_derive/0.8.22) | 0.8.22 | MIT |
| [scopeguard](https://crates.io/crates/scopeguard/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [selectors](https://crates.io/crates/selectors/0.41.0) | 0.41.0 | MPL-2.0 |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde-untagged](https://crates.io/crates/serde-untagged/0.1.9) | 0.1.9 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive_internals](https://crates.io/crates/serde_derive_internals/0.29.1) | 0.29.1 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json/1.0.158) | 1.0.158 | MIT OR Apache-2.0 |
| [serde_repr](https://crates.io/crates/serde_repr/0.1.21) | 0.1.21 | MIT OR Apache-2.0 |
| [serde_spanned](https://crates.io/crates/serde_spanned/1.1.3) | 1.1.3 | MIT OR Apache-2.0 |
| [serde_with](https://crates.io/crates/serde_with/3.25.0) | 3.25.0 | MIT OR Apache-2.0 |
| [serde_with_macros](https://crates.io/crates/serde_with_macros/3.25.0) | 3.25.0 | MIT OR Apache-2.0 |
| [serialize-to-javascript](https://crates.io/crates/serialize-to-javascript/0.1.2) | 0.1.2 | MIT OR Apache-2.0 |
| [serialize-to-javascript-impl](https://crates.io/crates/serialize-to-javascript-impl/0.1.2) | 0.1.2 | MIT OR Apache-2.0 |
| [servo_arc](https://crates.io/crates/servo_arc/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [sha2](https://crates.io/crates/sha2/0.11.3) | 0.11.3 | MIT OR Apache-2.0 |
| [shlex](https://crates.io/crates/shlex/1.3.0) | 1.3.0 | MIT OR Apache-2.0 |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | MIT OR Apache-2.0 |
| [simd-adler32](https://crates.io/crates/simd-adler32/0.3.10) | 0.3.10 | MIT |
| [siphasher](https://crates.io/crates/siphasher/1.0.6) | 1.0.6 | MIT OR Apache-2.0 |
| [sirocco](https://crates.io/crates/sirocco/0.4.3) | 0.4.3 | MIT OR Apache-2.0 |
| [slab](https://crates.io/crates/slab/0.4.12) | 0.4.12 | MIT |
| [smallvec](https://crates.io/crates/smallvec/1.16.8) | 1.16.8 | MIT OR Apache-2.0 |
| [socket2](https://crates.io/crates/socket2/0.6.7) | 0.6.7 | MIT OR Apache-2.0 |
| [soup3](https://crates.io/crates/soup3/0.9.0) | 0.9.0 | MIT |
| [soup3-sys](https://crates.io/crates/soup3-sys/0.9.0) | 0.9.0 | MIT |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait/1.2.1) | 1.2.1 | MIT OR Apache-2.0 |
| [static_vcruntime](https://crates.io/crates/static_vcruntime/3.0.0) | 3.0.0 | MIT OR Apache-2.0 OR Zlib |
| [string_cache](https://crates.io/crates/string_cache/0.11.0) | 0.11.0 | MIT OR Apache-2.0 |
| [string_cache_codegen](https://crates.io/crates/string_cache_codegen/0.11.2) | 0.11.2 | MIT OR Apache-2.0 |
| [strsim](https://crates.io/crates/strsim/0.11.1) | 0.11.1 | MIT |
| [swift-rs](https://crates.io/crates/swift-rs/1.0.9) | 1.0.9 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/3.0.15) | 3.0.15 | MIT OR Apache-2.0 |
| [sync_wrapper](https://crates.io/crates/sync_wrapper/1.0.3) | 1.0.3 | Apache-2.0 |
| [synstructure](https://crates.io/crates/synstructure/0.14.0) | 0.14.0 | MIT |
| [system-deps](https://crates.io/crates/system-deps/7.0.8) | 7.0.8 | MIT OR Apache-2.0 |
| [system-deps](https://crates.io/crates/system-deps/9.0.1) | 9.0.1 | MIT OR Apache-2.0 |
| [tao](https://crates.io/crates/tao/0.38.1) | 0.38.1 | Apache-2.0 |
| [tao-macros](https://crates.io/crates/tao-macros/0.1.4) | 0.1.4 | MIT OR Apache-2.0 |
| [target-lexicon](https://crates.io/crates/target-lexicon/0.13.5) | 0.13.5 | Apache-2.0 WITH LLVM-exception |
| [tauri](https://crates.io/crates/tauri/2.13.1) | 2.13.1 | Apache-2.0 OR MIT |
| [tauri-build](https://crates.io/crates/tauri-build/2.8.1) | 2.8.1 | Apache-2.0 OR MIT |
| [tauri-codegen](https://crates.io/crates/tauri-codegen/2.8.1) | 2.8.1 | Apache-2.0 OR MIT |
| [tauri-macros](https://crates.io/crates/tauri-macros/2.8.1) | 2.8.1 | Apache-2.0 OR MIT |
| [tauri-runtime](https://crates.io/crates/tauri-runtime/2.13.1) | 2.13.1 | Apache-2.0 OR MIT |
| [tauri-runtime-wry](https://crates.io/crates/tauri-runtime-wry/2.14.0) | 2.14.0 | Apache-2.0 OR MIT |
| [tauri-utils](https://crates.io/crates/tauri-utils/2.11.1) | 2.11.1 | Apache-2.0 OR MIT |
| [tauri-winres](https://crates.io/crates/tauri-winres/0.3.7) | 0.3.7 | MIT |
| [tendril](https://crates.io/crates/tendril/0.5.1) | 0.5.1 | MIT OR Apache-2.0 |
| [thiserror](https://crates.io/crates/thiserror/1.0.69) | 1.0.69 | MIT OR Apache-2.0 |
| [thiserror](https://crates.io/crates/thiserror/2.0.30) | 2.0.30 | MIT OR Apache-2.0 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/1.0.69) | 1.0.69 | MIT OR Apache-2.0 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.30) | 2.0.30 | MIT OR Apache-2.0 |
| [tiff](https://crates.io/crates/tiff/0.11.3) | 0.11.3 | MIT |
| [time](https://crates.io/crates/time/0.3.55) | 0.3.55 | MIT OR Apache-2.0 |
| [time-core](https://crates.io/crates/time-core/0.1.9) | 0.1.9 | MIT OR Apache-2.0 |
| [time-macros](https://crates.io/crates/time-macros/0.2.32) | 0.2.32 | MIT OR Apache-2.0 |
| [tinyasr](https://github.com/dkaraush/tinyasr/tree/caecfc07cc1ebc5cc13337642ae7641c56455a6d) | 0.1.0 | Apache-2.0 |
| [tinystr](https://crates.io/crates/tinystr/0.8.5) | 0.8.5 | Unicode-3.0 |
| [tokio](https://crates.io/crates/tokio/1.55.1) | 1.55.1 | MIT |
| [tokio-util](https://crates.io/crates/tokio-util/0.7.20) | 0.7.20 | MIT |
| [toml](https://crates.io/crates/toml/1.2.3+spec-1.1.0) | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.22+spec-1.1.0) | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_writer](https://crates.io/crates/toml_writer/1.2.0+spec-1.1.0) | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| [tower](https://crates.io/crates/tower/0.5.3) | 0.5.3 | MIT |
| [tower-http](https://crates.io/crates/tower-http/0.7.1) | 0.7.1 | MIT |
| [tower-layer](https://crates.io/crates/tower-layer/0.3.3) | 0.3.3 | MIT |
| [tower-service](https://crates.io/crates/tower-service/0.3.3) | 0.3.3 | MIT |
| [tracing](https://crates.io/crates/tracing/0.1.45) | 0.1.45 | MIT |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.37) | 0.1.37 | MIT |
| [tray-icon](https://crates.io/crates/tray-icon/0.27.0) | 0.27.0 | MIT OR Apache-2.0 |
| [try-lock](https://crates.io/crates/try-lock/0.2.5) | 0.2.5 | MIT |
| [typeid](https://crates.io/crates/typeid/1.0.3) | 1.0.3 | MIT OR Apache-2.0 |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | MIT OR Apache-2.0 |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation/1.14.0) | 1.14.0 | MIT OR Apache-2.0 |
| [url](https://crates.io/crates/url/2.5.9) | 2.5.9 | MIT OR Apache-2.0 |
| [urlpattern](https://crates.io/crates/urlpattern/0.6.0) | 0.6.0 | MIT |
| [utf8_iter](https://crates.io/crates/utf8_iter/1.1.0) | 1.1.0 | Apache-2.0 OR MIT |
| [utf_types](https://crates.io/crates/utf_types/1.0.0) | 1.0.0 | Apache-2.0 OR MIT |
| [uuid](https://crates.io/crates/uuid/1.30.1) | 1.30.1 | Apache-2.0 OR MIT |
| [version-compare](https://crates.io/crates/version-compare/0.2.2) | 0.2.2 | MIT |
| [version_check](https://crates.io/crates/version_check/0.9.5) | 0.9.5 | MIT/Apache-2.0 |
| [vswhom](https://crates.io/crates/vswhom/0.1.0) | 0.1.0 | MIT |
| [vswhom-sys](https://crates.io/crates/vswhom-sys/0.1.3) | 0.1.3 | MIT |
| [walkdir](https://crates.io/crates/walkdir/2.5.1) | 2.5.1 | Unlicense/MIT |
| [want](https://crates.io/crates/want/0.3.2) | 0.3.2 | MIT |
| [wasi](https://crates.io/crates/wasi/0.11.1+wasi-snapshot-preview1) | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [wasip2](https://crates.io/crates/wasip2/1.0.4+wasi-0.2.12) | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [wasm-bindgen](https://crates.io/crates/wasm-bindgen/0.2.132) | 0.2.132 | MIT OR Apache-2.0 |
| [wasm-bindgen-futures](https://crates.io/crates/wasm-bindgen-futures/0.4.82) | 0.4.82 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro](https://crates.io/crates/wasm-bindgen-macro/0.2.132) | 0.2.132 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro-support](https://crates.io/crates/wasm-bindgen-macro-support/0.2.132) | 0.2.132 | MIT OR Apache-2.0 |
| [wasm-bindgen-shared](https://crates.io/crates/wasm-bindgen-shared/0.2.132) | 0.2.132 | MIT OR Apache-2.0 |
| [wasm-streams](https://crates.io/crates/wasm-streams/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [web-sys](https://crates.io/crates/web-sys/0.3.109) | 0.3.109 | MIT OR Apache-2.0 |
| [web-time](https://crates.io/crates/web-time/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [web_atoms](https://crates.io/crates/web_atoms/0.3.0) | 0.3.0 | MIT OR Apache-2.0 |
| [webkit2gtk](https://crates.io/crates/webkit2gtk/3.1.0) | 3.1.0 | MIT |
| [webkit2gtk-sys](https://crates.io/crates/webkit2gtk-sys/3.1.0) | 3.1.0 | MIT |
| [webview2-com](https://crates.io/crates/webview2-com/0.39.1) | 0.39.1 | MIT |
| [webview2-com-macros](https://crates.io/crates/webview2-com-macros/0.8.1) | 0.8.1 | MIT |
| [webview2-com-sys](https://crates.io/crates/webview2-com-sys/0.39.1) | 0.39.1 | MIT |
| [weezl](https://crates.io/crates/weezl/0.1.12) | 0.1.12 | MIT OR Apache-2.0 |
| [winapi](https://crates.io/crates/winapi/0.3.9) | 0.3.9 | MIT/Apache-2.0 |
| [winapi-i686-pc-windows-gnu](https://crates.io/crates/winapi-i686-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 |
| [winapi-util](https://crates.io/crates/winapi-util/0.1.11) | 0.1.11 | Unlicense OR MIT |
| [winapi-x86_64-pc-windows-gnu](https://crates.io/crates/winapi-x86_64-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 |
| [window-vibrancy](https://crates.io/crates/window-vibrancy/0.8.1) | 0.8.1 | Apache-2.0 OR MIT |
| [windows](https://crates.io/crates/windows/0.54.0) | 0.54.0 | MIT OR Apache-2.0 |
| [windows](https://crates.io/crates/windows/0.58.0) | 0.58.0 | MIT OR Apache-2.0 |
| [windows](https://crates.io/crates/windows/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-collections](https://crates.io/crates/windows-collections/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-core](https://crates.io/crates/windows-core/0.54.0) | 0.54.0 | MIT OR Apache-2.0 |
| [windows-core](https://crates.io/crates/windows-core/0.58.0) | 0.58.0 | MIT OR Apache-2.0 |
| [windows-core](https://crates.io/crates/windows-core/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-future](https://crates.io/crates/windows-future/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-implement](https://crates.io/crates/windows-implement/0.58.0) | 0.58.0 | MIT OR Apache-2.0 |
| [windows-implement](https://crates.io/crates/windows-implement/0.60.2) | 0.60.2 | MIT OR Apache-2.0 |
| [windows-interface](https://crates.io/crates/windows-interface/0.58.0) | 0.58.0 | MIT OR Apache-2.0 |
| [windows-interface](https://crates.io/crates/windows-interface/0.59.3) | 0.59.3 | MIT OR Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link/0.101.0) | 0.101.0 | MIT OR Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-numerics](https://crates.io/crates/windows-numerics/0.3.1) | 0.3.1 | MIT OR Apache-2.0 |
| [windows-result](https://crates.io/crates/windows-result/0.1.2) | 0.1.2 | MIT OR Apache-2.0 |
| [windows-result](https://crates.io/crates/windows-result/0.2.0) | 0.2.0 | MIT OR Apache-2.0 |
| [windows-result](https://crates.io/crates/windows-result/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [windows-strings](https://crates.io/crates/windows-strings/0.1.0) | 0.1.0 | MIT OR Apache-2.0 |
| [windows-strings](https://crates.io/crates/windows-strings/0.5.1) | 0.5.1 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.101.0) | 0.101.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.45.0) | 0.45.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 |
| [windows-targets](https://crates.io/crates/windows-targets/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows-targets](https://crates.io/crates/windows-targets/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows-threading](https://crates.io/crates/windows-threading/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-version](https://crates.io/crates/windows-version/0.1.7) | 0.1.7 | MIT OR Apache-2.0 |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_i686_gnullvm](https://crates.io/crates/windows_i686_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 |
| [winnow](https://crates.io/crates/winnow/1.0.5) | 1.0.5 | MIT |
| [winreg](https://crates.io/crates/winreg/0.56.0) | 0.56.0 | MIT |
| [wit-bindgen](https://crates.io/crates/wit-bindgen/0.57.1) | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [writeable](https://crates.io/crates/writeable/0.6.4) | 0.6.4 | Unicode-3.0 |
| [wry](https://crates.io/crates/wry/0.58.3) | 0.58.3 | Apache-2.0 OR MIT |
| [x11](https://crates.io/crates/x11/2.21.0) | 2.21.0 | MIT |
| [x11-dl](https://crates.io/crates/x11-dl/2.21.0) | 2.21.0 | MIT |
| [x11rb](https://crates.io/crates/x11rb/0.13.2) | 0.13.2 | MIT OR Apache-2.0 |
| [x11rb-protocol](https://crates.io/crates/x11rb-protocol/0.13.2) | 0.13.2 | MIT OR Apache-2.0 |
| [yoke](https://crates.io/crates/yoke/0.8.4) | 0.8.4 | Unicode-3.0 |
| [yoke-derive](https://crates.io/crates/yoke-derive/0.8.4) | 0.8.4 | Unicode-3.0 |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.66) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.66) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerofrom](https://crates.io/crates/zerofrom/0.1.8) | 0.1.8 | Unicode-3.0 |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive/0.1.8) | 0.1.8 | Unicode-3.0 |
| [zerotrie](https://crates.io/crates/zerotrie/0.2.5) | 0.2.5 | Unicode-3.0 |
| [zerovec](https://crates.io/crates/zerovec/0.11.9) | 0.11.9 | Unicode-3.0 |
| [zerovec-derive](https://crates.io/crates/zerovec-derive/0.11.7) | 0.11.7 | Unicode-3.0 |
| [zlib-rs](https://crates.io/crates/zlib-rs/0.6.10) | 0.6.10 | Zlib |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | MIT |
| [zune-core](https://crates.io/crates/zune-core/0.5.6) | 0.5.6 | MIT OR Apache-2.0 OR Zlib |
| [zune-jpeg](https://crates.io/crates/zune-jpeg/0.5.19) | 0.5.19 | MIT OR Apache-2.0 OR Zlib |

## License texts

### Silero VAD — MIT License

```text
MIT License

Copyright (c) 2020-present Silero Team

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### TinyASR — Apache License 2.0

```text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```
