# Product

<!-- impeccable:product-schema 1 -->

## Platform

native

Desktop audio plug-in: VST3 + CLAP with an embedded Slint editor; Linux primary, Windows experimental.

## Users

Producers, composers and sound designers working inside a DAW who want a generated melodic line
rather than a drum pattern: people writing ambient, techno, IDM, experimental and microtonal music,
and people teaching themselves theory or generative composition. They reach for the plug-in when a
track needs a mono synth line that is not hand-drawn, and they keep it on the track while they
arrange, automate and export it.

## Product Purpose

nelody seq generates deterministic melodic MIDI over one mono voice on MIDI channel 1. It exists so
a melodic idea can be recalled, automated, edited and exported with the same result every time, and
so the algorithm that produced it is visible while it plays. Success is a line the user keeps, not
a preset they audition.

## Positioning

Thirty bounded generators and a microtonal tuning model drive one history record and a dedicated
piano-roll loop editor. The preview, the MIDI export and the audio scheduler all pass through the same
`sequence::generate()` + `pitch_for()` path, so what is drawn is what is heard and what is saved.
No neighbouring desktop sequencer exposes this many named algorithms, non-12-TET pitch as pitch
bend, and an editable event history in a single editor.

## Operating Context

- Hosted in a DAW as a VST3 or CLAP MIDI effect; routed to a downstream mono synth, so the plug-in
  emits notes and produces no sound of its own.
- The editor is an 860x840 logical-pixel canvas supplied by the host, scaled 60–100% in Settings,
  opened and closed repeatedly on a dark studio screen, often at 1x on a laptop.
- Both hands are usually on the DAW: transport, a MIDI keyboard, automation lanes. Keyboard access
  and quick reads matter more than dense pointer work.
- A loop is usually short (1-64 steps, up to 256); the line is auditioned against a playing
  transport, then edited step by step or exported as a `.mid`.
- Tuning is set before a take: root pitch class, scale or just-intonation table, EDO up to 72,
  root cents and the NTS pitch-bend toggle.
- Four LFOs are available behind the global **LFO RACK** setting, off by default. The rack and
  modulation matrix show when it is enabled; saved links stay in the project and resume, while
  the off state gates their modulation.

## Capabilities and Constraints

- 30 generators: 25 melodic plus 5 acid lines. Every generator is deterministic for a given
  parameter snapshot and seed, and must support 1 through 256 steps.
- One mono voice: legato, retrigger, slide and accent; every NoteOn has a bounded NoteOff path.
- The history band is the record; the LOOP piano roll is the editor: hit/rest, probability, accent,
  ratchet, microtiming, gate length and absolute pitch overrides; undo/redo; persisted in project
  state.
- MIDI export uses the same generator and pitch path as playback with base parameter values;
  runtime LFO modulation is not baked into the export.
- Real-time safety binds the audio thread: no allocation, file or network I/O, mutex or GUI work.
  The UI may not be required for the plug-in to keep producing correct MIDI.
- The editor canvas is 860x840 at 100%; the host supplies the frame and Settings scales the whole
  editor to 60–100%. There is no free-form resize, no webview and no font asset ships with the
  plug-in.
- Keyboard operation is complete (Tab/Shift+Tab, Space/Enter, G/R/S/Esc). Screen-reader support is
  a decided, unscheduled gap; roles and labels are declared but the vendored backend emits no
  accessibility tree.
- Parameters are host-visible and automatable; shipped `#[id]` names are a stable contract.
- The design must keep working across the four built-in phosphor stocks; the default is Cyan
  (the `forest` enum id, kept stable for existing projects).

## Brand Commitments

- Name: nelody seq. It is the melodic sibling of nrum seq; the two share an architecture, an
  editor layout family and a tonal language, and are described as two instruments in one rack.
- Instrument first: this is a tool for making music, not a dashboard, a game or a synth panel.
- The user's own words: "algorithm-first", "deterministic", "one mono voice", "heavy LLM coding,
  architecture human-planned & tested". Keep the product's dry, technical, slightly playful voice;
  do not add marketing claims.
- Four phosphor themes ship: Cyan (default), Amber, Ice and Magenta. Theme identity is a product
  feature, not a skin; the theme IDs stay stable even when display names change.

## Evidence on Hand

- `README.md`, `docs/ARCHITECTURE.md`, `docs/REFERENCE_MAPPING.md`, `docs/ACCESSIBILITY.md`,
  `docs/CHANGELOG.md`.
- 30 working generators in `src/sequence/`, view geometry in `src/view.rs`, history rendering in
  `src/history.rs`, tuning in `src/tuning.rs`.
- `ui/app.slint` (the shipped editor), `assets/nelody-seq.gif` (stale demo), `assets/og.png`.
- A headless software-renderer test (`write_ui_frames`, ignored) that can produce real frames.
- No user research, testimonials, benchmarks or customer claims exist; do not invent them.
- A redesign brief was given on 2026-11-29: replace the visual world of the whole editor, on a new
  branch, preserving every parameter, callback and host behaviour.

## Product Principles

1. The melody is the object. Every surface either produces it, records it, edits it, or gets out of
   the way.
2. Determinism is visible. The same snapshot must look, sound and export the same; the UI never
   invents a second rendering path.
3. An instrument confirms by touch. State lands immediately; motion is reserved for generation.
4. One voice, one path. A single mono line is easier to read than a matrix, and the editor should
   commit to that singularity.
5. The algorithm is part of the instrument. If the user cannot see why a note exists, the view has
   failed, not the user.

## Accessibility & Inclusion

Keyboard operation and a visible focus ring are required and already shipped. Screen readers are
unsupported by the current backend (documented decision). Every state must also be legible without
colour alone, and the UI must remain readable at 1x on a laptop.
