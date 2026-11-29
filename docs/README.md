# Documentation index

Start with the architecture and the mode map; the rest is reference material, release process or
research.

## Core contracts

| Document | Contents |
|---|---|
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Runtime layers, scheduler, pitch contracts, state and UI contracts |
| [`REFERENCE_MAPPING.md`](REFERENCE_MAPPING.md) | Where every mode, view and control came from |
| [`LFO_SYSTEM.md`](LFO_SYSTEM.md) | LFO signal model, targets, links, drag interaction and persistence |

## Release and verification

| Document | Contents |
|---|---|
| [`HOST_VERIFICATION.md`](HOST_VERIFICATION.md) | What has actually been tested, and what is still untested |
| [`RELEASE_CHECKLIST.md`](RELEASE_CHECKLIST.md) | Build, validator and host smoke-test checklist |
| [`CHANGELOG.md`](CHANGELOG.md) | Release notes |

## Research and backlog

| Document | Contents |
|---|---|
| [`RESEARCH_FRACTAL_GEOMETRIC_CELLULAR.md`](RESEARCH_FRACTAL_GEOMETRIC_CELLULAR.md) | Future fractal, geometric and cellular candidates |
| [`WISHLIST.md`](WISHLIST.md) | Unordered ideas; not a roadmap |

The superseded `MODES_RESEARCH.md` implementation plan was removed in 1.0.0; its shipped behaviour
is documented in `REFERENCE_MAPPING.md` and `ARCHITECTURE.md`. Historical detail lives in Git
history.

## Demo capture

`assets/` holds the README GIF. It is rendered headlessly from the real Slint UI, not screen-captured:

```sh
cargo test --lib write_mode_gif_frames -- --ignored --nocapture   # writes PPM frames to the temp dir
magick -delay 10 -loop 0 <tmp>/nelody-seq-gif/frame-*.ppm -layers Optimize assets/nelody-seq.gif
```

The mode-tour test walks the display order in the Cyan theme with a curated parameter snapshot per
generator, draws each mode twice (start and mid-loop) and writes the frames. Keep the frame count and
delay so the loop closes cleanly.

## Shared UI

`ui/shared.slint` holds the control and data definitions both products must agree on: `TipTouch`,
`HoverTip`, `FocusRing`, the modulation globals and their view structs, `Opt` and `ModeRow`.
`ui/app.slint` imports it and re-exports it, so Rust bindings stay generated from one file.

The file is copied verbatim into both repositories. `the_shared_ui_matches_its_pinned_hash`
fails when it changes, so the order is: edit, run the test, copy to the sibling repository, then
update the pin in both tests.
