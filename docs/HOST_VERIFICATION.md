# Host verification

This file records what has actually been exercised. A host is **verified** only when the
checklist in `RELEASE_CHECKLIST.md` has been run against the current build on that host/API/OS
combination. Everything else is **untested**, even when the plug-in bundles and scans.

## Build under test

- Version: 1.0.7
- Bundles: `target/bundled/nelody-seq.clap`, `target/bundled/nelody-seq.vst3`
- Build command: `cargo xtask bundle nelody-seq --release`
- Date: 2026-11-30

`cargo test`, `clap-validator` and `ldd -r` were re-run for 1.0.7. The manual host rows were last
run by hand against the 1.0.6 bundles on 2026-11-29: Windows 11 with the MinGW build and CachyOS
Linux with the native build. They were not repeated for 1.0.7. The `Build` workflow uploads an
MSVC build instead, which has still not been loaded on real Windows.

## Automated checks

| Check | Result | Notes |
|---|---|---|
| `cargo test --lib` | **pass** | 223 passed, 3 ignored (2026-11-30, Rust 1.99). |
| Carla CLAP discovery | **pass (1.0.6)** | `carla-discovery-native CLAP target/bundled/nelody-seq.clap` reports name `nelody seq`, label `com.nelodyseq.nelodyseq`, category `utility`, 75 input parameters and one MIDI out. Not re-run for 1.0.7. |
| Carla VST3 discovery | **pass (1.0.6)** | `carla-discovery-native VST3 target/bundled/nelody-seq.vst3` reports name `nelody seq`, label, maker, category `synth` and 75 input parameters. Requires the pinned nice-plug fork that defers activation until `setupProcessing()`. Not re-run for 1.0.7. |
| CLAP validator | **pass** | `clap-validator 0.4.1`: **33 passed, 0 failed, 11 skipped** (2026-11-30, 1.0.7 bundle). The pinned nice-plug fork bounds malformed state lengths and rescans parameter values after a state load. |
| Shared-library resolution | **pass** | `ldd -r` on the `.clap` and VST3 `.so`: no unresolved symbols or missing libraries (2026-11-30, 1.0.7 bundle). Hard dependencies are libc/libm/libgcc/libfontconfig plus their transitive libraries. |
| VST3 validator | not run | `pluginval` is not installed on the test machine. |

Category note: Carla reports `utility` for CLAP (`note-effect`) and `synth` for VST3
(`Instrument|Tools`). This is intentional. VST3 has no note-effect category, and the SDK defines
`Instrument` as "effect used as instrument (sound generator), not as insert"; Carla's SYNTH bucket
includes generators. Do not switch the VST3 category to `Fx` without a host re-test: an insert
category can change MIDI routing.

## Manual host matrix

| Host | Version | OS | API | Status | Notes |
|---|---|---|---|---|---|
| REAPER | 7.83 | CachyOS Linux x86_64 | CLAP | **verified on 2026-11-29** | Manual pass on the v1.0.6 native bundle. |
| REAPER | 7.83 | CachyOS Linux x86_64 | VST3 | **verified on 2026-11-29** | Manual pass on the v1.0.6 native bundle. |
| Bitwig Studio | installed | CachyOS Linux x86_64 | CLAP | **verified on 2026-11-29** | Manual pass on the v1.0.6 native bundle. |
| Bitwig Studio | installed | CachyOS Linux x86_64 | VST3 | **verified on 2026-11-29** | Manual pass on the v1.0.6 native bundle. |
| Ardour | installed | CachyOS Linux x86_64 | VST3 | **verified on 2026-11-29** | Manual pass on the v1.0.6 native bundle; Ardour does not host CLAP. |
| Carla | installed | Linux x86_64 | CLAP | untested | Discovery passes; load/editor/MIDI not exercised. |
| Carla | installed | Linux x86_64 | VST3 | untested | Discovery passes; host load/editor/MIDI not exercised. |
| REAPER | 7.83 | Windows 11 x64 (MinGW) | CLAP | **verified on 2026-11-29** | Manual pass on the v1.0.6 cross-compiled bundle. |
| REAPER | 7.83 | Windows 11 x64 (MinGW) | VST3 | **verified on 2026-11-29** | Manual pass on the v1.0.6 cross-compiled bundle. |
| Bitwig Studio | installed | Windows 11 x64 (MinGW) | CLAP | **verified on 2026-11-29** | Manual pass on the v1.0.6 cross-compiled bundle. |
| Bitwig Studio | installed | Windows 11 x64 (MinGW) | VST3 | **verified on 2026-11-29** | Manual pass on the v1.0.6 cross-compiled bundle. |
| macOS | — | macOS | CLAP/VST3 | untested | No macOS build has been produced or loaded. |

## Manual checklist per host/API

Run every row in `RELEASE_CHECKLIST.md` and record `pass`, `fail` or `n/a` with a note. Do not
promote a row to **verified** from a scan alone.

The `Build` workflow runs tests on Linux and Windows on pushes to `main` and pull requests, and
builds Linux and Windows artifacts on `v*` tags or manual dispatch. The MinGW bundle is verified on
real Windows 11; MSVC artifacts are still unverified, and macOS is not configured.
