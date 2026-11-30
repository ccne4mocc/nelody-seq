# Changelog

## 1.0.7 — Playback parity and release hygiene

- Ratchet gates now use their own substep spacing (`0.9 / ratchet` of a step) in the scheduler,
  matching MIDI export; the previous 1/12-step cap made playback much shorter than the file.
- A pitch-bend recentre at the end of a one-loop export now follows the final slide tail instead
  of resetting while the last note is still sounding.
- The release workflow waits for the Linux/Windows test jobs and the MSRV check before bundling,
  so a failed test cannot publish a release.
- Global settings are written through a unique temporary file and renamed into place, preventing
  two open editors from leaving a truncated `settings.json`.
- MIDI export filenames include the process id and nanosecond timestamp, so two instances cannot
  overwrite each other's file.
- The vendored editor backend no longer writes a debug line to the temp directory on every frame.
- Documentation and repository cleanup: corrected the resize/scale contract, settings list, Acid
  index and verification notes; untracked the local `.impeccable/` design-tool state; replaced
  personal test-fixture paths with neutral names.

## 1.0.6 — Mode order

- **Host mode order.** The Generation Mode enum now follows the grouped side-list order: 01
  Euclidean through 30 Acid Shift Register. The mode labels, mode help and hardcoded indices follow
  it. Stable `#[id]` values keep saved projects compatible; existing mode automation lanes store
  normalised values, so they remap to the new order — re-save automation that must keep a specific
  mode.
- The two utility-footer counts align their caption and numeral on one 12px line. DESIGN.md
  documents the counter line, the scope key and the EXPORT MIDI key, and the still test renders a
  linked modulation counter.

## 1.0.5 — Live LFO rack and view scaling

- The LFO rack and modulation matrix return as an optional 94px rack above the status strip,
  switched from Settings; the editor grows by the rack height instead of overlaying the signal
  band.
- The editor can be scaled to 60, 70, 80, 90 or 100% from Settings. The window resizes with the
  scale, and the vendored Slint baseview patch maps the new logical size back to the host.
- Wheel events now use the pointer position, so the mode banner and tick rail receive their own
  scroll events; the rail steps modes on wheel and the LFO refresh follows the host clock.

## 1.0.4 — The Phase Field

- **Header and selector ordering.** The randomize-after and regenerate-after fields moved into the
  utility footer below the roll, matching nrum's button and function placement. The generator tick
  rail numbers the same grouped order as the selector, so 01 Euclidean, 02 Oscillator / Phase and
  03 L-System Grammar line up. The active mode is now the 34px poster mark; the meta line carries
  `NELODY SEQ`, the track and the clock, and Cyan is the fresh default theme. Hover copy names each
  control and its effect.
- **Header and function strip.** `GENERATE`, `RANDOMIZE` and `SETTINGS` sit in the header's first
  row; the meta row carries the channel, clock, rate and HOST/FREE switch. `INVERT`, `MIRROR`,
  `EDIT`, `HISTORY`, `UNDO`, `REDO`, `CLR ALL`, the GATE snap, zoom, FIT, V−/V+ and `FOLLOW` share
  a 24px function strip above the roll. The generator tick rail steps through the mode list on the
  wheel.
- **LOOP editor.** `EDIT` opens a dedicated left-to-right piano-roll matrix instead of editing the
  history tape. It exposes the full nrum-style tool set — HIT, PROB, ACC, CLR, RAT, TIME, GATE and
  PITCH — with a keyboard step/pitch cursor and a 3×3 mode popup; undo/redo, clear-all, follow and
  gate snap live in the strip. Cycle cells show velocity as height, probability as opacity, ratchets
  as segments, offsets as position, manual pitch as a red tick and edits as red outlines. `HISTORY`
  remains the read-only right-to-left record. The grid is pure path geometry with a per-pattern
  cache, so a 1024-step loop does not allocate a cell per step or rebuild at 30 fps.
- **Editor redesign: Phase Field.** The editor is now a phosphor field instrument: a 34px tick rail
  of thirty generator marks, a 58px poster banner, a 318px phase field beside a 470px two-column
  fader rack, a 24px function strip, the signal band and a 34px utility footer over the status row.
  Faders are 27px measured lines with 4px rails and square handles; the tuning block stays anchored
  at the foot of the rack and the parameter grid scrolls above it.
- **Tall rack and full-height roll.** The editor grows to 860×840, the work row to 380px, and the
  signal band to about 292px. Every acid, Markov and oscillator fader row is visible without
  scrolling, the phase drawing gains a 12px inset, and the roll viewbox fills the band height
  beside the piano keys at every zoom.
- **Tuning row.** ROOT shows a note name, SCALE takes the free width, EDO appears only when active,
  and the NTS toggle is paired with a BEND range field. Wheel-down now steps every value field and
  the tick rail down/previous, so the whole editor uses one wheel direction.
- **Piano-key gutter.** The roll and history now carry a 54px piano keyboard on the left, so pitch
  rows can be read by eye; C labels mark each octave.
- The four themes are four phosphor stocks — Cyan (default), Amber, Ice and Magenta — with stable
  `#[id]` values. The display names changed; the control order did not.
- The mode list uses a phosphor tick for its group header, and the scale dropdown opens wide
  enough to read a scale name.
- A new ignored `write_ui_stills` test renders the default, menu, settings, edit, popup and
  four-theme states for design review; `write_ui_frames` still produces the README animation. The
  README demo GIF and the social preview card were refreshed from the new editor.
- Pitch editing is absolute: `PITCH` in LOOP draws a note, transposes it vertically and rests it
  on right-click. The override lives in the persisted edit overlay (`PITCH_AUTO` follows the
  generator), survives Generate/rotate/mirror and reaches the scheduler, export and both signal
  views. A manual note bypasses scale and tuning cents; `CLR`/`CLR ALL` restore it.
- The HISTORY range now includes the current loop, not only recorded events, so a fresh editor
  cannot clip the ghost; a 2px red tick marks a manually pitched note in the record.
- Text fields now support the system clipboard: Ctrl+C/Ctrl+V/Ctrl+X/select-all work in the
  parameter editors and the MIDI export folder, and clicking the editor claims keyboard focus in
  parented host windows so pasted text arrives.
- Settings can open the system folder picker for the MIDI export folder (`zenity`/`kdialog` on
  Linux, PowerShell's folder dialog on Windows). The field still accepts typed and pasted paths.
- Windows accepts `C:/Users/...` and `C:\Users\...` in the export folder, stores the native
  separator, and opens the written folder instead of Explorer's Documents fallback.

## 1.0.3 — UI polish

- The LFO rack and modulation matrix are hidden pending a rework of that UI. The LFO parameters,
  links and audio path are unchanged, and existing project links keep modulating.
- Sketch and Lava palette values were corrected so composed text pairs pass WCAG AA: Sketch's
  first and third accents and its muted text are darker, Lava's third accent is lighter. A unit
  test now checks the pairs the UI actually composes.
- The UI is operable by keyboard: Tab and Shift+Tab move focus, the focused control draws a ring,
  and Space or Enter activates it. `G`, `R`, `S` and `Esc` are window shortcuts, ignored while a
  text field has focus.
- Screen readers remain unsupported because the vendored backend exposes no accessibility tree;
  see `docs/ACCESSIBILITY.md`.
- Type sizes lost their 7-8px floor: dense labels are now 9px and buttons, headers and settings
  copy 10px. Edit, zoom and numeric controls are at least 24x24.
- The history roll's three velocity layers are brighter, so the quietest one clears 3:1 against
  the roll background in every theme.
- The tuning strip drops the `SCALE` label while EDO is active, so the scale name stays readable.
- A focused control shows its hint in the status strip, so the instructions no longer require a
  mouse.
- The history roll draws a playhead at the newest edge, and note heights have a floor so wide
  pitch ranges and short windows still read as notes.
- Generate has one authored bloom animation, and a closed Settings drawer leaves the tab order.
- The history roll and the drawing are linked by a signal x-ray: a step highlights the matching
  drawing mark, and a drawing mark highlights its history cell.
- Added `DESIGN.md` to document the visual system.

## 1.0.2 — MIDI export folder fix

- MIDI export defaults to a writable per-user folder (`~/Music/nelody-seq`, or
  `%USERPROFILE%\Music\nelody-seq` on Windows) instead of the host process working directory. The
  folder is editable in Settings and stored in the user settings file; custom saved folders are
  preserved, a saved value that only repeats the legacy working directory is treated as unset, and
  a folder that cannot be written falls back to the per-user default and then the system temp
  folder.

## 1.0.1 — Documentation release

Documentation and packaging only; plug-in behaviour is unchanged from 1.0.0.

### Changed

- README: added a Download section with Linux and Windows install paths, a Motivation section
  and a link to the new website.
- Added `assets/og.png` social preview card.
- Added `.github/FUNDING.yml` for Buy Me a Coffee.
- Updated the host-identity note to refer to the 1.0.x line.

## 1.0.0 — Initial release

First release under the v1.0.0 version line. It includes all work previously tagged
v1.2.0–v1.3.1; those tags and releases were withdrawn. The entries below are kept for
provenance.

## 1.3.1 — Documentation cleanup

### Changed

- Consolidated the docs tree under a single index: architecture, reference mapping, LFO system,
  verification, release checklist and changelog are the canonical current documents.
- Removed the superseded `MODES_RESEARCH.md` implementation plan. Its shipped behaviour is covered
  by `REFERENCE_MAPPING.md` and `ARCHITECTURE.md`; historical detail stays in Git history.
- Trimmed the fractal/geometric/cellular research to a future backlog; Life-like CA is marked
  implemented (mode 29).
- Refreshed host-verification counts and the Windows workflow status.
- Split CI into tests and a tag-driven `Bundles` workflow that builds Linux/Windows artifacts and
  attaches them to the matching GitHub release.
- Updated the workflow actions to Node 24-compatible major versions and pinned Linux runners to
  Ubuntu 24.04.
- Replaced the README support text with a Buy Me A Coffee banner and removed the single-project
  derivation claim.

## 1.3.0 — Editor, Life mode and release cleanup

### Added

- Editable MIDI history roll: per-step hit/rest, probability, accent, ratchet, microtiming and
  **gate length** overrides, with grid snapping, editor-local undo/redo and persistence through
  the `edit_overlay` sidecar. The scheduler, MIDI export and current-loop ghost all read the same
  `EditView`.
- Simplified editing: one default `NOTES` mode taps a step to toggle its hit and drags to resize
  its length. `ADV` reveals probability, accent, ratchet, timing and clear modes.
- Automatic live following: the roll follows the clock when running and freezes automatically
  while an edit mode is active, so notes stay under the pointer. With the clock stopped, drag or
  wheel pans the history for inspection. The manual LIVE/HOLD toggle is gone.
- Roll zoom (`+`, `−`, `FIT`) with horizontal/vertical viewport indicators.
- `MIRROR` and `INVERT` are now compact horizontal buttons stacked under `EDIT` in the left
  gutter, sharing its size and styling; the rotated SVG label assets are gone.
- Musical time grid: step, beat and bar lines, alternating bar shading, and pitch-row C lines.
- Note visuals: width shows gate/length, brightness shows velocity/accent, and slide notes get a
  connector. Velocity is layered into soft/mid/hard paths for cheap per-note shading.
- Thin bottom status strip: hover descriptions, edit status and export status now live there;
  the header keeps only the title/transport row.
- Current-loop ghost now preserves rests (notes are keyed by their real step index instead of
  being compacted).
- Built-in starting points (Acid, Arp, Bass, Dice, Ambient) that write ordinary host parameters.
- Markov transition-bias fields (rest, repeat, chord-tone/role, novelty), selectable L-system
  grammar families, and Cellular initial-state policies.
- Life-like 2-D cellular automaton mode (index 29): a 16×8 torus read as one melodic line, with
  Life/HighLife/Seeds/Day & Night/Dense rule families and selectable seed shapes.
- CI workflow for Linux, macOS and Windows, plus a release checklist and host-verification matrix.
- Carla CLAP/VST3 discovery and `clap-validator` results recorded for the refreshed local bundles.
- Pinned nice-plug fork now bounds malformed state lengths, rescans parameters after state load,
  and tolerates VST3 activation before `setupProcessing()`.

### Changed

- The fresh default palette is now **Forest**; stored global themes and project parameters still
  override it.
- The roll editor calls the note duration **gate** everywhere and uses a 1/4, 1/2, 3/4 or 1-step
  gate snap instead of 1/16–1/2 step.
- Step and beat grid lines adapt to pixel spacing and use theme text colours, so dense rolls stay
  readable. Entering edit mode zooms in until a step is large enough to target, and the viewport
  anchors to the newest edge while following or editing.
- The roll's `−`, `+` and `FIT` controls moved from the top-right corner to the left gutter,
  below NOTE/MIRROR/INVERT.
- The plug-in credits and CLAP metadata now expose only the author and GitHub profile. The
  contact email and Buy Me a Coffee link moved out of the plug-in; the support link lives in the
  README.
- README rewritten as a quick-start overview; architecture, verification and research details
  stay in `docs/`.

### Fixed

- Reloading the editor now applies the persisted/global theme on the first update tick instead
  of leaving the Slint default palette on screen.
- `CLR ALL` now also clears per-step gate-length overrides.
- The roll's vertical scrollbar now has its own 14 px gutter outside the note-edit TouchArea,
  so dragging it pans vertically in NOTES/ADV edit mode; the wheel also works over the bar.
- Editor spawn diagnostics are only written when technical logging is enabled.
- The MIDI roll's current-pattern ghost now scrolls with the recorded history from a fresh editor
  open. Before the first processed block there is no scheduler beat anchor, so the editor falls
  back to wall-clock phase instead of freezing the ghost at beat zero; click mapping uses the
  same fallback.
- `clap-validator` state-reproducibility and `state-invalid-random` failures caused by the
  framework's state loading; the suite now runs 33 passed, 0 failed, 11 skipped.
- Carla VST3 discovery now completes instead of failing at `IComponent::setActive(true)`.
- Transport-aware scheduler harness, a process allocation guard and a long-run bound test.
- Default ceiling is 256 steps instead of 64. Selecting a mode raises the loop and ceiling to
  that mode's functionality floor when needed.
- LFO depth 100% now modulates the full parameter range; depth runs 0–200%, and
  unipolar-negative polarity was added.

## 1.2.0 — LFO subsystem

See the release notes for the four-LFO rack, drag links, modulation matrix, three-state polarity,
pitch-bend-range RPN 0, 13 extra scale tables, and the MIDI history pattern overlay.
- The README demo GIF is regenerated from the real UI: an ignored test renders the window
  headlessly frame by frame. See `docs/README.md` for the command.
- GENERATE is the only accent-filled action in the header; RANDOMIZE is a secondary button.
- The shared control set (`TipTouch`, `HoverTip`, `FocusRing`, the modulation globals and their
  view structs) now lives in `ui/shared.slint`, with a pinned hash so the two products cannot
  drift silently.
- The roll has a pitch ruler in its left gutter; labels follow the zoom and pan, and are hidden
  where the edit buttons cover the gutter.
- Reduced motion is a new user-global setting. It stops the drawing tweens, the register flash and
  the settings/matrix slides.
- Controls declare accessibility roles and labels (button, slider, spinbox, with values and
  increment/decrement actions) so a future backend tree is correct from day one. Screen readers
  remain a decided gap; see `docs/ACCESSIBILITY.md`.
