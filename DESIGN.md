---
name: nelody seq
description: Algorithmic MIDI melody in a phosphor field
colors:
  phosphor-amber: "#ffb44f"
  phosphor-ice: "#0b6b63"
  phosphor-magenta: "#ff6bd6"
  phosphor-cyan: "#6ff7d4"
  signal-blue: "#5aa8ff"
  signal-yellow: "#ffc45c"
  attention-red: "#ff5d45"
  field-black: "#071012"
  field-surface: "#081416"
  field-control: "#0b1719"
  field-hover: "#13272a"
  ink: "#d7f4ec"
  ink-muted: "#7f9a9b"
  rule: "#173034"
  cell-off: "#06100f"
  on-phosphor: "#071012"
typography:
  poster:
    fontFamily: "system-ui, sans-serif"
    fontSize: "34px"
    fontWeight: 300
    letterSpacing: "2.4px"
  mode:
    fontFamily: "system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 300
    letterSpacing: "0.18em"
  title:
    fontFamily: "system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 700
  body:
    fontFamily: "system-ui, sans-serif"
    fontSize: "11px"
    fontWeight: 400
  help:
    fontFamily: "system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
  math:
    fontFamily: "system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
  slider-label:
    fontFamily: "system-ui, sans-serif"
    fontSize: "11px"
    fontWeight: 400
  slider-value:
    fontFamily: "system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
  value:
    fontFamily: "system-ui, sans-serif"
    fontSize: "11px"
    fontWeight: 400
  caption:
    fontFamily: "system-ui, sans-serif"
    fontSize: "10px"
    fontWeight: 400
  label:
    fontFamily: "system-ui, sans-serif"
    fontSize: "9px"
    fontWeight: 400
    letterSpacing: "0.08em"
rounded:
  none: "0px"
spacing:
  hairline: "1px"
  tight: "3px"
  row: "6px"
  panel: "8px"
  group: "14px"
  gutter: "16px"
components:
  action-generate:
    backgroundColor: "transparent"
    textColor: "{colors.phosphor-cyan}"
    rounded: "{rounded.none}"
    typography: "{typography.label}"
    width: "180px"
    height: "30px"
  action-secondary:
    backgroundColor: "transparent"
    textColor: "{colors.ink-muted}"
    rounded: "{rounded.none}"
    typography: "{typography.label}"
    width: "104px"
    height: "30px"
  fader-row:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
    typography: "{typography.value}"
    height: "27px"
  header-field:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
    typography: "{typography.label}"
    height: "20px"
  tuning-field:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
    typography: "{typography.value}"
    height: "28px"
  function-key:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
    typography: "{typography.label}"
    height: "24px"
  counter-readout:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
    typography: "{typography.value}"
    height: "32px"
  rail-tick:
    backgroundColor: "{colors.field-black}"
    textColor: "{colors.ink-muted}"
    rounded: "{rounded.none}"
    typography: "{typography.label}"
    width: "34px"
    height: "17px"
  signal-band:
    backgroundColor: "{colors.field-surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.none}"
---

# Design System: nelody seq

## Overview

**Creative North Star: "The Phosphor Field"**

nelody seq is a field instrument, not a dashboard and not a catalogue. The window is a dark
measurement surface: a narrow tick rail on the left, one live phase field, a rack of measured
parameter faders, and a signal band along the foot that records what the algorithm produced. The
phosphor is the only saturated light in the room; the rest is graphite, hairline rules and measured
type.

The fixed 860×840 instrument is divided by work, not by cards: a 34px generator tick rail, a 58px
two-row header, a 318px phase field beside a 470px parameter rack, a 24px function strip, the
signal band and a 34px utility footer over one status strip. The field owns the air. The rack is
deliberately dense; it is read down the column like an instrument panel, not scanned like a
dashboard.

**Key Characteristics:**

- Cyan field, cyan phosphor, one attention red, one signal amber.
- A 34px tick rail of thirty generator marks; the active mark is a phosphor block.
- One large phase field, one two-column scrollable fader rack, one persistence band.
- 0px corners; circles only for plot nodes.
- Four phosphor stocks: Cyan (default), Amber, Ice, Magenta.

## Colors

### Primary

- **Phosphor Cyan** (`#6ff7d4`): the default signal, active rail mark, fader fill and handle, notes
  in the history band. It is the instrument's live state.
- **Signal Blue** (`#5aa8ff`): slide connectors, the phase fill and secondary signal structures.
- **Signal Amber** (`#ffc45c`): the current-loop outline and modulation bands.
- **Attention Red** (`#ff5d45`): the playhead, current step, manual pitch, GATE snap and destructive
  action. It is the only hot colour in the room.

### Neutral — Cyan stock

- **Field Black** (`#071012`): the window ground.
- **Field Surface** (`#081416`): the phase field and signal band.
- **Field Control** (`#0b1719`) / **Field Hover** (`#13272a`): controls and hover.
- **Ink** (`#d7f4ec`) and **Ink Muted** (`#7f9a9b`): values and labels.
- **Rule** (`#173034`): 1px divisions.
- **Cell Off** (`#06100f`): the loop ground.
- **On Phosphor** (`#071012`): only text on a phosphor fill.

### The Four Phosphor Stocks

- **Cyan** (`forest` id, default): #071012 field, #6ff7d4 phosphor, #5aa8ff line, #ffc45c loop.
- **Amber** (`aurora`): #100b07 field, #ffb44f phosphor, #7ca8ff line, #ffd68a loop.
- **Ice** (`neon`): #e8f4f2 field, #0b6b63 phosphor, #1d43d8 line, #8a5e00 loop.
- **Magenta** (`lava`): #0d0710 field, #ff6bd6 phosphor, #7ca8ff line, #ffc45c loop.

### Named Rules

**The One Phosphor Rule.** The active generator, the live note, the current step and the played
value share one phosphor per stock. Red is never decoration; it marks time or a hand edit.

**The Measured Line Rule.** A parameter is a line with a value and one handle, not a slider card.
The line is the instrument; the value is the reading.

## Typography

**Display Font:** system UI sans (no font ships; the family deliberately falls back)

**Character:** one workhorse face at a few named jobs. The generator name is the one poster-size
reading in the window. Values are tabular; labels are small, tracked and muted. Hierarchy comes
from scale and tone, never from a second family.

### Hierarchy

- **Poster** (300, 34px, 2.4px tracking): the active generator name only.
- **Title** (700, 14px): settings headings and panel titles.
- **Help** (400, 14px): the generator description, inset 6px from the top.
- **Math** (400, 12px, italic): the live formula line.
- **Slider label** (400, 11px): the parameter name above each fader.
- **Slider value** (400, 13px): the parameter readout at the fader's right edge.
- **Counter** (300, 22px, left): the two utility-footer counts only.
- **Body** (400, 11px): settings prose and support copy.
- **Value** (400, 11px): readouts and menu rows.
- **Caption** (400, 10px): legends and group labels.
- **Label** (400, 9px, 0.08em): fader labels, tuning labels, rail numbers, status.

### Named Rules

**The Engraved Caps Rule.** Small text is set with positive tracking and muted ink, never made
bold. A 9px label is a printed annotation; a 9px shout is a layout failure. A primary action is the
exception: the 9px EXPORT MIDI label is 700, because it is a command, not an annotation.

**The Tabular Rule.** Every changing value is set in tabular figures and aligned left under its
label, so the rack reads down the column.

## Layout

A fixed 860×840 logical-pixel window. The host supplies the frame; there are no breakpoints and no
responsive reflow. A 34px tick rail runs the full height at the left. The content column is inset
16px from the rail and 14px from the right edge. Top to bottom: a 58px header, a 1px rule, 6px of
air, a 380px work row, a 24px function strip, 4px of air, the signal band (about 292px at the
default window), a 1px rule, a 34px utility footer, an optional 94px LFO rack and a 20px status
strip.

The header holds the active mode as the poster on its first row, with the Generate, Randomize and
Settings actions right-aligned. The second row carries the wordmark, channel and track on the left
and the clock with its rate and HOST/FREE switch on the right. The work row is one 318px phase
field beside a 470px parameter rack. The field is the only airy region; the rack holds the
description, the live formula, a scrollable two-column fader grid and the tuning block anchored at
its foot.

The function strip spans the content width: INVERT, MIRROR, EDIT, HISTORY, UNDO, REDO, CLR ALL,
SNAP (GATE only), the zoom cluster, FIT, V−/V+, and FOLLOW, left to right. The signal band beneath
is pure plot: a 54px piano-key gutter and a hairline grid with phosphor event bars and a red
playhead. HISTORY reads right-to-left; LOOP reads left-to-right. The utility footer below the band
holds the RANDOMIZE AFTER and REGENERATE AFTER counter readouts, the scope key and EXPORT MIDI,
above the description row.

Spacing rhythm: 4px between fader columns, 6px between controls, 8–14px between groups, 16px at the
content edge. The rail is a tick ladder; no card holds a card.

## Elevation & Depth

The editor is flat at rest. There is no shadow on the window, banner, field, rack, band or footer.
Depth is carried by the tonal field ladder (black → surface → control → hover) and by 1px rules.
Overlays are the only lifted surfaces: the mode menu, the scale/rate lists, the scope popover, the
waveform picker and the Settings drawer carry one soft shadow and a 1px rule.

### Shadow Vocabulary

- **Popover** (`drop-shadow-blur: 12px; drop-shadow-color: #00000066; drop-shadow-offset-y: 3px`):
  anchored menus and the waveform picker.
- **Drawer** (`drop-shadow-blur: 16px; drop-shadow-color: #00000066; drop-shadow-offset-y: 4px`):
  the Settings drawer.
- **Scrim** (`#00000066`): the dimming layer under modal surfaces.

### Named Rules

**The Flat-At-Rest Rule.** No working surface carries a shadow. An overlay may float; a field may
not.

**The One Bloom Rule.** Motion has one authored moment: Generate answers with a phosphor flash
across the field, 70ms in and 450ms out. Menus snap; drawings tween their nodes 120ms. Nothing else
eases.

## Shapes

Every working surface is square: 0px radius on rows, bands, buttons, chips, fields and menus.
Circles belong only to plot nodes. The recurring silhouette is the **fader line**: a 4px rail, a
phosphor fill, one 10px square handle, an 11px label and a 13px value on one line. Its footer
sibling is the **counter line**: a 9px caption over a 22px count on one hairline. The second shape
is the **phase field**: a square registration frame with concentric rings and a radial plot.

## Components

### Buttons

- **Generate:** 180×30, 1px phosphor outline, transparent ground, 9px tracked label and a 31×24
  phosphor block with the drawn arrow. Hover fills phosphor with on-phosphor text. Exactly one.
- **Secondary:** 104×30, 1px rule, muted label; hover raises the label to ink and adds the
  control-hover ground. No fill, no coloured border.
- **Function key:** 24px high, rectangular, icon-only or short labelled; active toggles fill with
  the stock phosphor and on-phosphor ink.
- **Export:** 104×24, the Generate grammar at function-key height: 1px phosphor outline, 9px/700
  tracked label and a 24×20 phosphor key with the download mark at the right. Hover fills phosphor
  with on-phosphor text.
- **Scope key:** 24×24 square, 1px rule border, control ground, drawn scope mark; open inverts to
  signal blue.
- **Focus:** 1px inset red ring; the phosphor fill already supplies the primary contrast.

### Fader rows (signature)

A parameter is 27px high: an 11px tracked label at the left and a 13px value at the right on the
top line, then a 4px rail at the foot with a 10px square handle. The filled section and the handle
use the stock phosphor. The whole row is the drag surface; double-click opens the inline numeric
editor with a red 1px border. A modulation band, if linked, sits as a 4px amber band under the rail.

### Counter readout (signature)

The two utility-footer counts are 32px high. A 9px tracked muted label sits at the top left; the
count is 22px/300 ink, left-aligned under it; one 1px rule closes the foot. There is no fill and no
handle. The whole readout is the drag surface; the wheel steps, double-click types, Enter commits
and Esc reverts. A linked LFO turns the rule segment amber and draws a 2px attention-red tick at the
current value. The scope key and EXPORT MIDI sit on the same 24px line.

### Fields / Tuning

Tuning is a single row of outlined fields at the bottom of the rack: note-name ROOT, a wide SCALE
chip, EDO when the scale table needs it, OCT, the NTS toggle and its paired BEND range. Each field
is 28px high with a 9px muted label over an 11px ink value; active toggles invert to a phosphor
fill. The randomize-after and regenerate-after counters live in the utility footer as counter
readouts (above). The field editor is a red 1px outline; wheel nudges, click types, Enter commits,
Esc reverts.

### Generator tick rail (signature)

A 34px full-height column of thirty 17px marks. The numbers follow the same grouped order as the
selector — 01 Euclidean, 02 Oscillator / Phase, 03 L-System Grammar — so the index and the menu
never disagree. The active row is a phosphor block with on-phosphor text; the rest are muted
numbers on hairlines. It is a pointer index, not the keyboard path: hover names the mode in the
status strip, click selects it, the wheel steps it, and the banner retains the accessible route.

### Mode menu

A grouped list under the banner. Group headers carry a 3×9 phosphor tick instead of a family code;
the active mode is a phosphor row with on-phosphor text. The list is 460×664 and does not scroll;
headers are 18px, rows 24px.

### Signal band (signature)

The history and loop editor, about 292px tall. Ground is the field surface; the grid is hairline at
step, beat and bar weights. **HISTORY** is the read-only record: phosphor bars whose width is gate
and brightness is velocity, a signal-amber current-loop outline, blue slides, a red manual-pitch
tick and a red 2px playhead. **LOOP** is the editable piano roll: one left-to-right pass, phosphor
event bars whose height is velocity and opacity is probability, ratchet segments, red edited
outlines, a red 2px playhead and a red cursor ring. The left 54px gutter is a piano keyboard that
tracks the same pitch rows; the transform, history and zoom controls sit in the function strip above
the band, and RANDOMIZE AFTER, REGENERATE AFTER and EXPORT MIDI sit in the footer below it as counter
readouts. The mode menu is a 3×3 grid of modes only; UNDO, REDO, CLR ALL, FOLLOW and the GATE snap
live in the strip.

### Settings drawer

A 300px panel sliding from the right over a `#00000066` scrim. One column, 12px padding, 8px between
sections; fields are outlined readouts with a 9px label and an 11px value; the close button is a 1px
outline at the top right. The four phosphor stocks are a flat selector; the active stock is a
phosphor block.

## Do's and Don'ts

### Do:

- **Do** keep the four stocks as phosphor changes on one field system; the control order never moves.
- **Do** keep one phase field, one fader rack and one signal band as the three objects that justify
  the layout.
- **Do** put every parameter on a measured line with a label, value and handle.
- **Do** use phosphor for state and red for time, hand edits and destructive action.
- **Do** keep the 860×840 frame, the 34px rail, the 318/470 work split and the piano-key gutter.
- **Do** draw icons as 1px paths; the caret is the only typographic glyph in a control.
- **Do** keep the 9px functional floor; abbreviate before going smaller.

### Don't:

- **Don't** reintroduce cards, rounded panels, decorative gradients, glows, glass or faux print stock.
- **Don't** use a coloured border or a filled chip as decoration; colour must mean signal or time.
- **Don't** replace the per-mode phase geometry with a generic polygon or a stock chart.
- **Don't** add a play button, transport or second timeline; the host owns transport.
- **Don't** make the rail a full-width toolbar; it is an index, not a control surface.
- **Don't** let a popup open at a chip's width when its content is longer.
