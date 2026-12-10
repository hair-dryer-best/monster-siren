# 锁定依赖清单

由 Cargo.lock / cargo metadata 生成，含构建、测试和目标平台传递依赖。应用运行时不执行网络请求。

Nucleo / Symphonia 为冻结技术栈要求的 MPL-2.0 依赖；本包未修改第三方源文件。这里交付项目源码，不附加编译后的第三方代码。

| Crate | Version | Declared license |
| --- | --- | --- |
| [adler2](https://crates.io/crates/adler2/2.0.1) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| [allocator-api2](https://crates.io/crates/allocator-api2/0.2.21) | 0.2.21 | MIT OR Apache-2.0 |
| [alsa](https://crates.io/crates/alsa/0.11.0) | 0.11.0 | Apache-2.0/MIT |
| [alsa-sys](https://crates.io/crates/alsa-sys/0.4.0) | 0.4.0 | MIT |
| [anyhow](https://crates.io/crates/anyhow/1.0.104) | 1.0.104 | MIT OR Apache-2.0 |
| [approx](https://crates.io/crates/approx/0.5.1) | 0.5.1 | Apache-2.0 |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.8) | 0.7.8 | MIT OR Apache-2.0 |
| [autocfg](https://crates.io/crates/autocfg/1.5.1) | 1.5.1 | Apache-2.0 OR MIT |
| [bitflags](https://crates.io/crates/bitflags/1.3.2) | 1.3.2 | MIT/Apache-2.0 |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | MIT OR Apache-2.0 |
| [block2](https://crates.io/crates/block2/0.6.2) | 0.6.2 | MIT |
| [bumpalo](https://crates.io/crates/bumpalo/3.20.3) | 3.20.3 | MIT OR Apache-2.0 |
| [by_address](https://crates.io/crates/by_address/1.2.1) | 1.2.1 | MIT OR Apache-2.0 |
| [bytemuck](https://crates.io/crates/bytemuck/1.25.2) | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| [byteorder](https://crates.io/crates/byteorder/1.5.0) | 1.5.0 | Unlicense OR MIT |
| [bytes](https://crates.io/crates/bytes/1.12.1) | 1.12.1 | MIT |
| [castaway](https://crates.io/crates/castaway/0.2.4) | 0.2.4 | MIT |
| [cc](https://crates.io/crates/cc/1.4.6) | 1.4.6 | MIT OR Apache-2.0 |
| [cesu8](https://crates.io/crates/cesu8/1.1.0) | 1.1.0 | Apache-2.0/MIT |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.4) | 1.0.4 | MIT OR Apache-2.0 |
| [combine](https://crates.io/crates/combine/4.6.8) | 4.6.8 | MIT |
| [compact_str](https://crates.io/crates/compact_str/0.9.1) | 0.9.1 | MIT |
| [convert_case](https://crates.io/crates/convert_case/0.10.0) | 0.10.0 | MIT |
| [core_detect](https://crates.io/crates/core_detect/1.0.0) | 1.0.0 | MIT/Apache-2.0 |
| [coreaudio-rs](https://crates.io/crates/coreaudio-rs/0.14.2) | 0.14.2 | MIT/Apache-2.0 |
| [cpal](https://crates.io/crates/cpal/0.17.3) | 0.17.3 | Apache-2.0 |
| [crc32fast](https://crates.io/crates/crc32fast/1.5.2) | 1.5.2 | MIT OR Apache-2.0 |
| [critical-section](https://crates.io/crates/critical-section/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [crossbeam-channel](https://crates.io/crates/crossbeam-channel/0.5.17) | 0.5.17 | MIT OR Apache-2.0 |
| [crossbeam-deque](https://crates.io/crates/crossbeam-deque/0.8.8) | 0.8.8 | MIT OR Apache-2.0 |
| [crossbeam-epoch](https://crates.io/crates/crossbeam-epoch/0.9.21) | 0.9.21 | MIT OR Apache-2.0 |
| [crossbeam-utils](https://crates.io/crates/crossbeam-utils/0.8.23) | 0.8.23 | MIT OR Apache-2.0 |
| [crossterm](https://crates.io/crates/crossterm/0.29.0) | 0.29.0 | MIT |
| [crossterm_winapi](https://crates.io/crates/crossterm_winapi/0.9.1) | 0.9.1 | MIT |
| [darling](https://crates.io/crates/darling/0.24.1) | 0.24.1 | MIT |
| [darling_core](https://crates.io/crates/darling_core/0.24.1) | 0.24.1 | MIT |
| [darling_macro](https://crates.io/crates/darling_macro/0.24.1) | 0.24.1 | MIT |
| [dasp_sample](https://crates.io/crates/dasp_sample/0.11.0) | 0.11.0 | MIT OR Apache-2.0 |
| [data-encoding](https://crates.io/crates/data-encoding/2.11.1) | 2.11.1 | MIT |
| [deranged](https://crates.io/crates/deranged/0.5.8) | 0.5.8 | MIT OR Apache-2.0 |
| [derive_more](https://crates.io/crates/derive_more/2.1.1) | 2.1.1 | MIT |
| [derive_more-impl](https://crates.io/crates/derive_more-impl/2.1.1) | 2.1.1 | MIT |
| [directories](https://crates.io/crates/directories/6.0.0) | 6.0.0 | MIT OR Apache-2.0 |
| [dirs-sys](https://crates.io/crates/dirs-sys/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [dispatch2](https://crates.io/crates/dispatch2/0.3.1) | 0.3.1 | Zlib OR Apache-2.0 OR MIT |
| [document-features](https://crates.io/crates/document-features/0.2.12) | 0.2.12 | MIT OR Apache-2.0 |
| [either](https://crates.io/crates/either/1.18.0) | 1.18.0 | MIT OR Apache-2.0 |
| [encoding_rs](https://crates.io/crates/encoding_rs/0.8.41) | 0.8.41 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| [equivalent](https://crates.io/crates/equivalent/1.0.2) | 1.0.2 | Apache-2.0 OR MIT |
| [errno](https://crates.io/crates/errno/0.3.14) | 0.3.14 | MIT OR Apache-2.0 |
| [extended](https://crates.io/crates/extended/0.1.0) | 0.1.0 | MIT |
| [fallible-iterator](https://crates.io/crates/fallible-iterator/0.3.0) | 0.3.0 | MIT/Apache-2.0 |
| [fallible-streaming-iterator](https://crates.io/crates/fallible-streaming-iterator/0.1.9) | 0.1.9 | MIT/Apache-2.0 |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.12) | 0.1.12 | MIT OR Apache-2.0 |
| [flate2](https://crates.io/crates/flate2/1.1.10) | 1.1.10 | MIT OR Apache-2.0 |
| [foldhash](https://crates.io/crates/foldhash/0.2.0) | 0.2.0 | Zlib |
| [futures-core](https://crates.io/crates/futures-core/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-task](https://crates.io/crates/futures-task/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-util](https://crates.io/crates/futures-util/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.2.17) | 0.2.17 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.3.4) | 0.3.4 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.4.3) | 0.4.3 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown/0.16.1) | 0.16.1 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.1) | 0.17.1 | MIT OR Apache-2.0 |
| [hashlink](https://crates.io/crates/hashlink/0.12.2) | 0.12.2 | MIT OR Apache-2.0 |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [ident_case](https://crates.io/crates/ident_case/1.0.1) | 1.0.1 | MIT/Apache-2.0 |
| [indexmap](https://crates.io/crates/indexmap/2.14.2) | 2.14.2 | Apache-2.0 OR MIT |
| [indoc](https://crates.io/crates/indoc/2.0.7) | 2.0.7 | MIT OR Apache-2.0 |
| [instability](https://crates.io/crates/instability/0.3.13) | 0.3.13 | MIT |
| [itertools](https://crates.io/crates/itertools/0.14.0) | 0.14.0 | MIT OR Apache-2.0 |
| [itoa](https://crates.io/crates/itoa/1.0.18) | 1.0.18 | MIT OR Apache-2.0 |
| [jni](https://crates.io/crates/jni/0.21.1) | 0.21.1 | MIT/Apache-2.0 |
| [jni-sys](https://crates.io/crates/jni-sys/0.3.1) | 0.3.1 | MIT OR Apache-2.0 |
| [jni-sys](https://crates.io/crates/jni-sys/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [jni-sys-macros](https://crates.io/crates/jni-sys-macros/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [js-sys](https://crates.io/crates/js-sys/0.3.105) | 0.3.105 | MIT OR Apache-2.0 |
| [kasuari](https://crates.io/crates/kasuari/0.4.12) | 0.4.12 | MIT OR Apache-2.0 |
| [lazy_static](https://crates.io/crates/lazy_static/1.5.0) | 1.5.0 | MIT OR Apache-2.0 |
| [libc](https://crates.io/crates/libc/0.2.189) | 0.2.189 | MIT OR Apache-2.0 |
| [libm](https://crates.io/crates/libm/0.2.16) | 0.2.16 | MIT |
| [libredox](https://crates.io/crates/libredox/0.1.24) | 0.1.24 | MIT |
| [libsqlite3-sys](https://crates.io/crates/libsqlite3-sys/0.38.2) | 0.38.2 | MIT |
| [line-clipping](https://crates.io/crates/line-clipping/0.3.8) | 0.3.8 | MIT OR Apache-2.0 |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [litrs](https://crates.io/crates/litrs/1.0.0) | 1.0.0 | MIT OR Apache-2.0 |
| [lock_api](https://crates.io/crates/lock_api/0.4.14) | 0.4.14 | MIT OR Apache-2.0 |
| [lofty](https://crates.io/crates/lofty/0.25.1) | 0.25.1 | MIT OR Apache-2.0 |
| [lofty_attr](https://crates.io/crates/lofty_attr/0.13.0) | 0.13.0 | MIT OR Apache-2.0 |
| [log](https://crates.io/crates/log/0.4.34) | 0.4.34 | MIT OR Apache-2.0 |
| [lrc_rs](https://crates.io/crates/lrc_rs/1.0.1) | 1.0.1 | MIT |
| [lru](https://crates.io/crates/lru/0.18.4) | 0.18.4 | MIT |
| [mach2](https://crates.io/crates/mach2/0.5.0) | 0.5.0 | BSD-2-Clause OR MIT OR Apache-2.0 |
| [memchr](https://crates.io/crates/memchr/2.8.3) | 2.8.3 | Unlicense OR MIT |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| [mio](https://crates.io/crates/mio/1.2.3) | 1.2.3 | MIT |
| [multiversion](https://crates.io/crates/multiversion/0.9.0) | 0.9.0 | MIT OR Apache-2.0 |
| [multiversion-macros](https://crates.io/crates/multiversion-macros/0.9.0) | 0.9.0 | MIT OR Apache-2.0 |
| [multiversion_no_op](https://crates.io/crates/multiversion_no_op/1.0.0) | 1.0.0 | Apache-2.0 OR MIT |
| [ndk](https://crates.io/crates/ndk/0.9.0) | 0.9.0 | MIT OR Apache-2.0 |
| [ndk-context](https://crates.io/crates/ndk-context/0.1.1) | 0.1.1 | MIT OR Apache-2.0 |
| [ndk-sys](https://crates.io/crates/ndk-sys/0.6.0+11769913) | 0.6.0+11769913 | MIT OR Apache-2.0 |
| [nom](https://crates.io/crates/nom/8.0.0) | 8.0.0 | MIT |
| [nu-ansi-term](https://crates.io/crates/nu-ansi-term/0.50.3) | 0.50.3 | MIT |
| [nucleo](https://crates.io/crates/nucleo/0.5.0) | 0.5.0 | MPL-2.0 |
| [nucleo-matcher](https://crates.io/crates/nucleo-matcher/0.3.1) | 0.3.1 | MPL-2.0 |
| [num-bigint](https://crates.io/crates/num-bigint/0.4.8) | 0.4.8 | MIT OR Apache-2.0 |
| [num-conv](https://crates.io/crates/num-conv/0.2.2) | 0.2.2 | MIT OR Apache-2.0 |
| [num-derive](https://crates.io/crates/num-derive/0.4.2) | 0.4.2 | MIT OR Apache-2.0 |
| [num-integer](https://crates.io/crates/num-integer/0.1.47) | 0.1.47 | MIT OR Apache-2.0 |
| [num-rational](https://crates.io/crates/num-rational/0.4.2) | 0.4.2 | MIT OR Apache-2.0 |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | MIT OR Apache-2.0 |
| [num_enum](https://crates.io/crates/num_enum/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| [num_enum_derive](https://crates.io/crates/num_enum_derive/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| [num_threads](https://crates.io/crates/num_threads/0.1.7) | 0.1.7 | MIT OR Apache-2.0 |
| [objc2](https://crates.io/crates/objc2/0.6.4) | 0.6.4 | MIT |
| [objc2-audio-toolbox](https://crates.io/crates/objc2-audio-toolbox/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-avf-audio](https://crates.io/crates/objc2-avf-audio/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-audio](https://crates.io/crates/objc2-core-audio/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-audio-types](https://crates.io/crates/objc2-core-audio-types/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-core-foundation](https://crates.io/crates/objc2-core-foundation/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| [objc2-encode](https://crates.io/crates/objc2-encode/4.1.0) | 4.1.0 | MIT |
| [objc2-foundation](https://crates.io/crates/objc2-foundation/0.3.2) | 0.3.2 | MIT |
| [ogg_pager](https://crates.io/crates/ogg_pager/0.7.2) | 0.7.2 | MIT OR Apache-2.0 |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 |
| [option-ext](https://crates.io/crates/option-ext/0.2.0) | 0.2.0 | MPL-2.0 |
| [palette](https://crates.io/crates/palette/0.7.7) | 0.7.7 | MIT OR Apache-2.0 |
| [palette_derive](https://crates.io/crates/palette_derive/0.7.7) | 0.7.7 | MIT OR Apache-2.0 |
| [palette_math](https://crates.io/crates/palette_math/0.7.7) | 0.7.7 | MIT OR Apache-2.0 |
| [parking_lot](https://crates.io/crates/parking_lot/0.12.5) | 0.12.5 | MIT OR Apache-2.0 |
| [parking_lot_core](https://crates.io/crates/parking_lot_core/0.9.12) | 0.9.12 | MIT OR Apache-2.0 |
| [paste](https://crates.io/crates/paste/1.0.15) | 1.0.15 | MIT OR Apache-2.0 |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.17) | 0.2.17 | Apache-2.0 OR MIT |
| [pkg-config](https://crates.io/crates/pkg-config/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [portable-atomic](https://crates.io/crates/portable-atomic/1.15.0) | 1.15.0 | Apache-2.0 OR MIT |
| [powerfmt](https://crates.io/crates/powerfmt/0.2.0) | 0.2.0 | MIT OR Apache-2.0 |
| [ppv-lite86](https://crates.io/crates/ppv-lite86/0.2.21) | 0.2.21 | MIT OR Apache-2.0 |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 |
| [r-efi](https://crates.io/crates/r-efi/5.3.0) | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| [r-efi](https://crates.io/crates/r-efi/6.0.0) | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| [rand](https://crates.io/crates/rand/0.9.5) | 0.9.5 | MIT OR Apache-2.0 |
| [rand_chacha](https://crates.io/crates/rand_chacha/0.9.0) | 0.9.0 | MIT OR Apache-2.0 |
| [rand_core](https://crates.io/crates/rand_core/0.9.5) | 0.9.5 | MIT OR Apache-2.0 |
| [ratatui](https://crates.io/crates/ratatui/0.30.2) | 0.30.2 | MIT |
| [ratatui-core](https://crates.io/crates/ratatui-core/0.1.2) | 0.1.2 | MIT |
| [ratatui-crossterm](https://crates.io/crates/ratatui-crossterm/0.1.2) | 0.1.2 | MIT |
| [ratatui-widgets](https://crates.io/crates/ratatui-widgets/0.3.2) | 0.3.2 | MIT |
| [rayon](https://crates.io/crates/rayon/1.12.0) | 1.12.0 | MIT OR Apache-2.0 |
| [rayon-core](https://crates.io/crates/rayon-core/1.13.0) | 1.13.0 | MIT OR Apache-2.0 |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.5.18) | 0.5.18 | MIT |
| [redox_users](https://crates.io/crates/redox_users/0.5.2) | 0.5.2 | MIT |
| [rodio](https://crates.io/crates/rodio/0.22.2) | 0.22.2 | MIT OR Apache-2.0 |
| [rsqlite-vfs](https://crates.io/crates/rsqlite-vfs/0.1.1) | 0.1.1 | MIT |
| [rusqlite](https://crates.io/crates/rusqlite/0.40.2) | 0.40.2 | MIT |
| [rustc_version](https://crates.io/crates/rustc_version/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [rustix](https://crates.io/crates/rustix/1.1.4) | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | MIT OR Apache-2.0 |
| [ryu](https://crates.io/crates/ryu/1.0.23) | 1.0.23 | Apache-2.0 OR BSL-1.0 |
| [same-file](https://crates.io/crates/same-file/1.0.6) | 1.0.6 | Unlicense/MIT |
| [scopeguard](https://crates.io/crates/scopeguard/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.229) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json/1.0.151) | 1.0.151 | MIT OR Apache-2.0 |
| [serde_spanned](https://crates.io/crates/serde_spanned/1.1.1) | 1.1.1 | MIT OR Apache-2.0 |
| [sharded-slab](https://crates.io/crates/sharded-slab/0.1.7) | 0.1.7 | MIT |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | MIT OR Apache-2.0 |
| [signal-hook](https://crates.io/crates/signal-hook/0.3.18) | 0.3.18 | Apache-2.0/MIT |
| [signal-hook-mio](https://crates.io/crates/signal-hook-mio/0.2.5) | 0.2.5 | MIT OR Apache-2.0 |
| [signal-hook-registry](https://crates.io/crates/signal-hook-registry/1.4.8) | 1.4.8 | MIT OR Apache-2.0 |
| [simd-adler32](https://crates.io/crates/simd-adler32/0.3.10) | 0.3.10 | MIT |
| [simdutf8](https://crates.io/crates/simdutf8/0.1.5) | 0.1.5 | MIT OR Apache-2.0 |
| [slab](https://crates.io/crates/slab/0.4.12) | 0.4.12 | MIT |
| [smallvec](https://crates.io/crates/smallvec/1.16.1) | 1.16.1 | MIT OR Apache-2.0 |
| [sqlite-wasm-rs](https://crates.io/crates/sqlite-wasm-rs/0.5.5) | 0.5.5 | MIT |
| [static_assertions](https://crates.io/crates/static_assertions/1.1.0) | 1.1.0 | MIT OR Apache-2.0 |
| [strsim](https://crates.io/crates/strsim/0.11.1) | 0.11.1 | MIT |
| [strum](https://crates.io/crates/strum/0.28.0) | 0.28.0 | MIT |
| [strum_macros](https://crates.io/crates/strum_macros/0.28.0) | 0.28.0 | MIT |
| [symlink](https://crates.io/crates/symlink/0.1.0) | 0.1.0 | MIT/Apache-2.0 |
| [symphonia](https://crates.io/crates/symphonia/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-bundle-flac](https://crates.io/crates/symphonia-bundle-flac/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-bundle-mp3](https://crates.io/crates/symphonia-bundle-mp3/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-codec-aac](https://crates.io/crates/symphonia-codec-aac/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-codec-alac](https://crates.io/crates/symphonia-codec-alac/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-codec-pcm](https://crates.io/crates/symphonia-codec-pcm/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-codec-vorbis](https://crates.io/crates/symphonia-codec-vorbis/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-core](https://crates.io/crates/symphonia-core/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-format-isomp4](https://crates.io/crates/symphonia-format-isomp4/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-format-ogg](https://crates.io/crates/symphonia-format-ogg/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-format-riff](https://crates.io/crates/symphonia-format-riff/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-metadata](https://crates.io/crates/symphonia-metadata/0.5.5) | 0.5.5 | MPL-2.0 |
| [symphonia-utils-xiph](https://crates.io/crates/symphonia-utils-xiph/0.5.5) | 0.5.5 | MPL-2.0 |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/3.0.5) | 3.0.5 | MIT OR Apache-2.0 |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | MIT OR Apache-2.0 |
| [thiserror](https://crates.io/crates/thiserror/1.0.69) | 1.0.69 | MIT OR Apache-2.0 |
| [thiserror](https://crates.io/crates/thiserror/2.0.20) | 2.0.20 | MIT OR Apache-2.0 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/1.0.69) | 1.0.69 | MIT OR Apache-2.0 |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.20) | 2.0.20 | MIT OR Apache-2.0 |
| [thread_local](https://crates.io/crates/thread_local/1.1.10) | 1.1.10 | MIT OR Apache-2.0 |
| [time](https://crates.io/crates/time/0.3.55) | 0.3.55 | MIT OR Apache-2.0 |
| [time-core](https://crates.io/crates/time-core/0.1.9) | 0.1.9 | MIT OR Apache-2.0 |
| [time-macros](https://crates.io/crates/time-macros/0.2.32) | 0.2.32 | MIT OR Apache-2.0 |
| [toml](https://crates.io/crates/toml/0.9.12+spec-1.1.0) | 0.9.12+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_datetime](https://crates.io/crates/toml_datetime/0.7.5+spec-1.1.0) | 0.7.5+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.1+spec-1.1.0) | 1.1.1+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.15+spec-1.1.0) | 0.25.15+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.3+spec-1.1.0) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_writer](https://crates.io/crates/toml_writer/1.1.2+spec-1.1.0) | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 |
| [tracing](https://crates.io/crates/tracing/0.1.44) | 0.1.44 | MIT |
| [tracing-appender](https://crates.io/crates/tracing-appender/0.2.5) | 0.2.5 | MIT |
| [tracing-attributes](https://crates.io/crates/tracing-attributes/0.1.31) | 0.1.31 | MIT |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.36) | 0.1.36 | MIT |
| [tracing-log](https://crates.io/crates/tracing-log/0.2.0) | 0.2.0 | MIT |
| [tracing-subscriber](https://crates.io/crates/tracing-subscriber/0.3.23) | 0.3.23 | MIT |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.24) | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation/1.13.3) | 1.13.3 | MIT OR Apache-2.0 |
| [unicode-truncate](https://crates.io/crates/unicode-truncate/2.0.1) | 2.0.1 | MIT OR Apache-2.0 |
| [unicode-width](https://crates.io/crates/unicode-width/0.2.2) | 0.2.2 | MIT OR Apache-2.0 |
| [valuable](https://crates.io/crates/valuable/0.1.1) | 0.1.1 | MIT |
| [vcpkg](https://crates.io/crates/vcpkg/0.2.15) | 0.2.15 | MIT/Apache-2.0 |
| [walkdir](https://crates.io/crates/walkdir/2.5.0) | 2.5.0 | Unlicense/MIT |
| [wasi](https://crates.io/crates/wasi/0.11.1+wasi-snapshot-preview1) | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [wasip2](https://crates.io/crates/wasip2/1.0.4+wasi-0.2.12) | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [wasm-bindgen](https://crates.io/crates/wasm-bindgen/0.2.128) | 0.2.128 | MIT OR Apache-2.0 |
| [wasm-bindgen-futures](https://crates.io/crates/wasm-bindgen-futures/0.4.78) | 0.4.78 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro](https://crates.io/crates/wasm-bindgen-macro/0.2.128) | 0.2.128 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro-support](https://crates.io/crates/wasm-bindgen-macro-support/0.2.128) | 0.2.128 | MIT OR Apache-2.0 |
| [wasm-bindgen-shared](https://crates.io/crates/wasm-bindgen-shared/0.2.128) | 0.2.128 | MIT OR Apache-2.0 |
| [web-sys](https://crates.io/crates/web-sys/0.3.105) | 0.3.105 | MIT OR Apache-2.0 |
| [winapi](https://crates.io/crates/winapi/0.3.9) | 0.3.9 | MIT/Apache-2.0 |
| [winapi-i686-pc-windows-gnu](https://crates.io/crates/winapi-i686-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 |
| [winapi-util](https://crates.io/crates/winapi-util/0.1.11) | 0.1.11 | Unlicense OR MIT |
| [winapi-x86_64-pc-windows-gnu](https://crates.io/crates/winapi-x86_64-pc-windows-gnu/0.4.0) | 0.4.0 | MIT/Apache-2.0 |
| [windows](https://crates.io/crates/windows/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-collections](https://crates.io/crates/windows-collections/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-core](https://crates.io/crates/windows-core/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-future](https://crates.io/crates/windows-future/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-implement](https://crates.io/crates/windows-implement/0.60.2) | 0.60.2 | MIT OR Apache-2.0 |
| [windows-interface](https://crates.io/crates/windows-interface/0.59.3) | 0.59.3 | MIT OR Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-numerics](https://crates.io/crates/windows-numerics/0.3.1) | 0.3.1 | MIT OR Apache-2.0 |
| [windows-result](https://crates.io/crates/windows-result/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [windows-strings](https://crates.io/crates/windows-strings/0.5.1) | 0.5.1 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.45.0) | 0.45.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 |
| [windows-targets](https://crates.io/crates/windows-targets/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows-threading](https://crates.io/crates/windows-threading/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 |
| [winnow](https://crates.io/crates/winnow/0.7.15) | 0.7.15 | MIT |
| [winnow](https://crates.io/crates/winnow/1.0.4) | 1.0.4 | MIT |
| [wit-bindgen](https://crates.io/crates/wit-bindgen/0.57.1) | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.57) | 0.8.57 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.57) | 0.8.57 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zlib-rs](https://crates.io/crates/zlib-rs/0.6.7) | 0.6.7 | Zlib |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | MIT |
