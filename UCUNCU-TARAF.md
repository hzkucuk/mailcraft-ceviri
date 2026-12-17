# Üçüncü taraf yazılımlar ve modeller

MailCraft'ın kendisi ve kullandıkları için `ATTRIBUTION.md` dosyasına bakın. Burada, MailCraft
Çeviri'nin Windows ve Linux'ta eklediği çeviri ve dikte yardımcılarının kullandıkları yazar.

## Programın içindeki motorlar

| Yazılım | Ne işe yarar | Telif hakkı | Lisans |
|---|---|---|---|
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | çeviri modelini çalıştırır | Copyright (c) 2023-2026 The ggml authors | MIT |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp) | diktenin kesin yazısı | Copyright (c) 2023-2024 The ggml authors | MIT |
| [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) | diktenin canlı yazısı | Copyright (c) Xiaomi Corporation ve sherpa-onnx'e katkıda bulunanlar | Apache-2.0 |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | sherpa-onnx'in içinde | Copyright (c) Microsoft Corporation | MIT |

## Siz isteyince inen modeller

Programın içinde gelmezler; ilk kullanımda sorulur, Hugging Face'ten indirilirler.

| Model | Ne işe yarar | Kimin | Lisans |
|---|---|---|---|
| [Hy-MT3-1.8B](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF) | çeviri | Tencent | Apache-2.0 |
| [Nemotron 3.5 ASR Streaming 0.6B](https://huggingface.co/csukuangfj2/sherpa-onnx-nemotron-3.5-asr-streaming-0.6b-560ms-int8-2026-06-11) | diktenin canlı yazısı | NVIDIA | OpenMDW-1.1 |
| [Whisper large-v3-turbo](https://huggingface.co/ggerganov/whisper.cpp) | diktenin kesin yazısı | OpenAI | MIT |

## MIT lisansının metni

Yukarıda MIT yazan yazılımlar, yanlarındaki telif hakkı bildirimiyle birlikte, şu koşullarla
sunulur:

```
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

Apache-2.0'ın metni `LICENSE-APACHE` dosyasındadır.

## Rust kitaplıkları

Yardımcıların derlenirken kullandığı kitaplıklar. Her birinin kaynağı ve lisans metni
`https://crates.io/crates/<ad>` adresindedir.

- adler2 2.0.1: 0BSD OR MIT OR Apache-2.0
- aes 0.9.4: MIT OR Apache-2.0
- aho-corasick 1.1.5: Unlicense OR MIT
- allocator-api2 0.2.22: MIT OR Apache-2.0
- alsa 0.11.0: Apache-2.0/MIT
- alsa-sys 0.4.0: MIT
- android_system_properties 0.1.7: MIT OR Apache-2.0
- autocfg 1.5.2: Apache-2.0 OR MIT
- aws-lc-rs 1.20.0: ISC AND (Apache-2.0 OR ISC)
- aws-lc-sys 0.48.0: ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)
- base64 0.22.1: MIT OR Apache-2.0
- base64 0.23.1: MIT OR Apache-2.0
- bindgen 0.72.1: BSD-3-Clause
- bitflags 2.13.2: MIT OR Apache-2.0
- block-buffer 0.10.4: MIT OR Apache-2.0
- block-buffer 0.12.2: MIT OR Apache-2.0
- block2 0.6.2: MIT
- bumpalo 3.20.4: MIT OR Apache-2.0
- bytes 1.12.2: MIT
- bzip2 0.4.4: MIT/Apache-2.0
- bzip2 0.6.1: MIT OR Apache-2.0
- bzip2-sys 0.1.13+1.0.8: MIT/Apache-2.0
- cc 1.14.0: MIT OR Apache-2.0
- cexpr 0.6.0: Apache-2.0/MIT
- cfg-if 1.0.5: MIT OR Apache-2.0
- cfg_aliases 0.2.2: MIT
- cipher 0.5.2: MIT OR Apache-2.0
- clang-sys 1.9.1: Apache-2.0
- cmake 0.1.58: MIT OR Apache-2.0
- cmov 0.5.4: Apache-2.0 OR MIT
- const-oid 0.10.3: Apache-2.0 OR MIT
- constant_time_eq 0.6.2: CC0-1.0 OR MIT-0 OR Apache-2.0
- coreaudio-rs 0.14.2: MIT/Apache-2.0
- cpal 0.18.2: Apache-2.0
- cpubits 0.1.1: MIT OR Apache-2.0
- cpufeatures 0.2.17: MIT OR Apache-2.0
- cpufeatures 0.3.2: MIT OR Apache-2.0
- crc32fast 1.5.6: MIT OR Apache-2.0
- crypto-common 0.1.7: MIT OR Apache-2.0
- crypto-common 0.2.2: MIT OR Apache-2.0
- ctutils 0.4.9: Apache-2.0 OR MIT
- dasp_sample 0.11.0: MIT OR Apache-2.0
- deflate64 0.1.12: MIT
- deranged 0.5.9: MIT OR Apache-2.0
- digest 0.10.7: MIT OR Apache-2.0
- digest 0.11.3: MIT OR Apache-2.0
- dispatch2 0.3.1: Zlib OR Apache-2.0 OR MIT
- displaydoc 0.2.7: MIT OR Apache-2.0
- dunce 1.0.5: CC0-1.0 OR MIT-0 OR Apache-2.0
- either 1.19.0: MIT OR Apache-2.0
- enumflags2 0.7.12: MIT OR Apache-2.0
- enumflags2_derive 0.7.12: MIT OR Apache-2.0
- equivalent 1.0.3: Apache-2.0 OR MIT
- errno 0.3.15: MIT OR Apache-2.0
- filetime 0.2.30: MIT/Apache-2.0
- find-msvc-tools 0.1.18: MIT OR Apache-2.0
- find_cuda_helper 0.2.0: MIT OR Apache-2.0
- flate2 1.1.11: MIT OR Apache-2.0
- foldhash 0.1.5: Zlib
- form_urlencoded 1.2.3: MIT OR Apache-2.0
- fs_extra 1.3.0: MIT
- futures-core 0.3.34: MIT OR Apache-2.0
- futures-task 0.3.34: MIT OR Apache-2.0
- futures-util 0.3.34: MIT OR Apache-2.0
- generic-array 0.14.7: MIT
- getrandom 0.2.17: MIT OR Apache-2.0
- getrandom 0.4.4: MIT OR Apache-2.0
- glob 0.3.4: MIT OR Apache-2.0
- hashbrown 0.15.5: MIT OR Apache-2.0
- hashbrown 0.17.2: MIT OR Apache-2.0
- hmac 0.13.0: MIT OR Apache-2.0
- http 1.6.0: MIT OR Apache-2.0
- httparse 1.10.1: MIT OR Apache-2.0
- hybrid-array 0.4.16: MIT OR Apache-2.0
- icu_collections 2.4.0: Unicode-3.0
- icu_locale_core 2.4.0: Unicode-3.0
- icu_normalizer 2.4.0: Unicode-3.0
- icu_normalizer_data 2.4.0: Unicode-3.0
- icu_properties 2.4.0: Unicode-3.0
- icu_properties_data 2.4.0: Unicode-3.0
- icu_provider 2.4.0: Unicode-3.0
- idna 1.1.0: MIT OR Apache-2.0
- idna_adapter 1.2.2: Apache-2.0 OR MIT
- indexmap 2.15.0: Apache-2.0 OR MIT
- inout 0.2.6: MIT OR Apache-2.0
- itertools 0.13.0: MIT OR Apache-2.0
- itoa 1.0.19: MIT OR Apache-2.0
- jni 0.22.5: MIT OR Apache-2.0
- jni-macros 0.22.5: MIT OR Apache-2.0
- jni-sys 0.3.1: MIT OR Apache-2.0
- jni-sys 0.4.1: MIT OR Apache-2.0
- jni-sys-macros 0.4.1: MIT OR Apache-2.0
- jobserver 0.1.36: MIT OR Apache-2.0
- js-sys 0.3.107: MIT OR Apache-2.0
- libbz2-rs-sys 0.2.8: bzip2-1.0.6
- libc 0.2.191: MIT OR Apache-2.0
- libloading 0.8.9: ISC
- linux-raw-sys 0.12.1: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- litemap 0.8.3: Unicode-3.0
- llama-cpp-2 0.1.161: MIT OR Apache-2.0
- llama-cpp-sys-2 0.1.161: MIT OR Apache-2.0
- log 0.4.35: MIT OR Apache-2.0
- lzma-rust2 0.25.0: Apache-2.0
- mach2 0.6.0: BSD-2-Clause OR MIT OR Apache-2.0
- memchr 2.8.4: Unlicense OR MIT
- minimal-lexical 0.2.1: MIT/Apache-2.0
- miniz_oxide 0.9.1: MIT OR Zlib OR Apache-2.0
- ndk 0.9.0: MIT OR Apache-2.0
- ndk-context 0.1.1: MIT OR Apache-2.0
- ndk-sys 0.6.0+11769913: MIT OR Apache-2.0
- nix 0.32.0: MIT
- nom 7.1.3: MIT
- num-conv 0.2.2: MIT OR Apache-2.0
- num-derive 0.4.2: MIT OR Apache-2.0
- num-traits 0.2.19: MIT OR Apache-2.0
- num_enum 0.7.6: BSD-3-Clause OR MIT OR Apache-2.0
- num_enum_derive 0.7.6: BSD-3-Clause OR MIT OR Apache-2.0
- objc2 0.6.5: MIT
- objc2-audio-toolbox 0.3.2: Zlib OR Apache-2.0 OR MIT
- objc2-avf-audio 0.3.2: Zlib OR Apache-2.0 OR MIT
- objc2-core-audio 0.3.2: Zlib OR Apache-2.0 OR MIT
- objc2-core-audio-types 0.3.2: Zlib OR Apache-2.0 OR MIT
- objc2-core-foundation 0.3.2: Zlib OR Apache-2.0 OR MIT
- objc2-encode 4.1.0: MIT
- objc2-foundation 0.3.2: MIT
- once_cell 1.21.4: MIT OR Apache-2.0
- pbkdf2 0.13.0: MIT OR Apache-2.0
- percent-encoding 2.3.2: MIT OR Apache-2.0
- pin-project-lite 0.2.19: Apache-2.0 OR MIT
- pkg-config 0.3.34: MIT OR Apache-2.0
- potential_utf 0.1.6: Unicode-3.0
- powerfmt 0.2.1: MIT OR Apache-2.0
- ppmd-rust 1.6.0: CC0-1.0 OR MIT-0
- prettyplease 0.2.37: MIT OR Apache-2.0
- proc-macro-crate 3.5.0: MIT OR Apache-2.0
- proc-macro2 1.0.107: MIT OR Apache-2.0
- quote 1.0.47: MIT OR Apache-2.0
- r-efi 7.2.0: MIT OR Apache-2.0 OR LGPL-2.1-or-later
- regex 1.13.2: MIT OR Apache-2.0
- regex-automata 0.4.19: MIT OR Apache-2.0
- regex-syntax 0.8.12: MIT OR Apache-2.0
- ring 0.17.14: Apache-2.0 AND ISC
- rustc-hash 2.1.5: Apache-2.0 OR MIT
- rustc_version 0.4.1: MIT OR Apache-2.0
- rustix 1.1.6: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- rustls 0.23.49: Apache-2.0 OR ISC OR MIT
- rustls-pki-types 1.16.0: MIT OR Apache-2.0
- rustls-webpki 0.103.17: ISC
- rustversion 1.0.23: MIT OR Apache-2.0
- same-file 1.0.6: Unlicense/MIT
- semver 1.0.28: MIT OR Apache-2.0
- serde 1.0.230: MIT OR Apache-2.0
- serde_core 1.0.230: MIT OR Apache-2.0
- serde_derive 1.0.230: MIT OR Apache-2.0
- serde_json 1.0.157: MIT OR Apache-2.0
- sha1 0.11.0: MIT OR Apache-2.0
- sha2 0.10.9: MIT OR Apache-2.0
- sha2 0.11.3: MIT OR Apache-2.0
- sherpa-onnx 2.0.4: Apache-2.0
- sherpa-onnx-sys 2.0.4: Apache-2.0
- shlex 1.3.0: MIT OR Apache-2.0
- shlex 2.0.1: MIT OR Apache-2.0
- simd-adler32 0.3.10: MIT
- simd_cesu8 1.2.1: Apache-2.0 OR MIT
- simdutf8 0.1.5: MIT OR Apache-2.0
- slab 0.4.12: MIT
- smallvec 1.16.6: MIT OR Apache-2.0
- stable_deref_trait 1.2.1: MIT OR Apache-2.0
- subtle 2.6.1: BSD-3-Clause
- syn 2.0.119: MIT OR Apache-2.0
- syn 3.0.10: MIT OR Apache-2.0
- synstructure 0.14.0: MIT
- tar 0.4.47: MIT OR Apache-2.0
- thiserror 1.0.69: MIT OR Apache-2.0
- thiserror 2.0.21: MIT OR Apache-2.0
- thiserror-impl 1.0.69: MIT OR Apache-2.0
- thiserror-impl 2.0.21: MIT OR Apache-2.0
- time 0.3.55: MIT OR Apache-2.0
- time-core 0.1.9: MIT OR Apache-2.0
- tinystr 0.8.5: Unicode-3.0
- toml_datetime 1.1.3+spec-1.1.0: MIT OR Apache-2.0
- toml_edit 0.25.21+spec-1.1.0: MIT OR Apache-2.0
- toml_parser 1.1.7+spec-1.1.0: MIT OR Apache-2.0
- tracing 0.1.45: MIT
- tracing-attributes 0.1.32: MIT
- tracing-core 0.1.37: MIT
- typed-path 0.13.0: MIT OR Apache-2.0
- typenum 1.20.1: MIT OR Apache-2.0
- unicode-ident 1.0.27: (MIT OR Apache-2.0) AND Unicode-3.0
- untrusted 0.9.0: ISC
- ureq 2.12.1: MIT OR Apache-2.0
- ureq 3.6.0: MIT OR Apache-2.0
- ureq-proto 0.7.2: MIT OR Apache-2.0
- url 2.5.9: MIT OR Apache-2.0
- utf8-zero 0.8.1: MIT OR Apache-2.0
- utf8_iter 1.1.0: Apache-2.0 OR MIT
- utf_types 1.0.0: Apache-2.0 OR MIT
- valuable 0.1.1: MIT
- version_check 0.9.5: MIT/Apache-2.0
- walkdir 2.5.1: Unlicense/MIT
- wasi 0.11.1+wasi-snapshot-preview1: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- wasm-bindgen 0.2.130: MIT OR Apache-2.0
- wasm-bindgen-macro 0.2.130: MIT OR Apache-2.0
- wasm-bindgen-macro-support 0.2.130: MIT OR Apache-2.0
- wasm-bindgen-shared 0.2.130: MIT OR Apache-2.0
- web-sys 0.3.107: MIT OR Apache-2.0
- webpki-roots 0.26.11: CDLA-Permissive-2.0
- webpki-roots 1.0.12: CDLA-Permissive-2.0
- whatlang 0.18.0: MIT
- whisper-rs 0.16.0: Unlicense
- whisper-rs-sys 0.15.0: Unlicense
- winapi-util 0.1.11: Unlicense OR MIT
- windows 0.62.2: MIT OR Apache-2.0
- windows-collections 0.3.2: MIT OR Apache-2.0
- windows-core 0.62.2: MIT OR Apache-2.0
- windows-future 0.3.2: MIT OR Apache-2.0
- windows-implement 0.60.2: MIT OR Apache-2.0
- windows-interface 0.59.3: MIT OR Apache-2.0
- windows-link 0.100.0: MIT OR Apache-2.0
- windows-link 0.2.1: MIT OR Apache-2.0
- windows-numerics 0.3.1: MIT OR Apache-2.0
- windows-result 0.4.1: MIT OR Apache-2.0
- windows-strings 0.5.1: MIT OR Apache-2.0
- windows-sys 0.52.0: MIT OR Apache-2.0
- windows-sys 0.61.2: MIT OR Apache-2.0
- windows-targets 0.52.6: MIT OR Apache-2.0
- windows-threading 0.2.1: MIT OR Apache-2.0
- windows_aarch64_gnullvm 0.52.6: MIT OR Apache-2.0
- windows_aarch64_msvc 0.52.6: MIT OR Apache-2.0
- windows_i686_gnu 0.52.6: MIT OR Apache-2.0
- windows_i686_gnullvm 0.52.6: MIT OR Apache-2.0
- windows_i686_msvc 0.52.6: MIT OR Apache-2.0
- windows_x86_64_gnu 0.52.6: MIT OR Apache-2.0
- windows_x86_64_gnullvm 0.52.6: MIT OR Apache-2.0
- windows_x86_64_msvc 0.52.6: MIT OR Apache-2.0
- winnow 1.0.5: MIT
- writeable 0.6.4: Unicode-3.0
- xattr 1.7.0: MIT OR Apache-2.0
- yoke 0.8.4: Unicode-3.0
- yoke-derive 0.8.4: Unicode-3.0
- zerofrom 0.1.8: Unicode-3.0
- zerofrom-derive 0.1.8: Unicode-3.0
- zeroize 1.9.2: Apache-2.0 OR MIT
- zeroize_derive 1.5.0: Apache-2.0 OR MIT
- zerotrie 0.2.5: Unicode-3.0
- zerovec 0.11.9: Unicode-3.0
- zerovec-derive 0.11.7: Unicode-3.0
- zip 9.9.0: MIT
- zlib-rs 0.6.10: Zlib
- zmij 1.0.23: MIT
- zopfli 0.8.4: Apache-2.0
- zstd 0.14.5: BSD-3-Clause
- zstd-safe 8.4.0: BSD-3-Clause
- zstd-sys 2.2.0+zstd.1.6.0: BSD-3-Clause AND BSD-2-Clause
