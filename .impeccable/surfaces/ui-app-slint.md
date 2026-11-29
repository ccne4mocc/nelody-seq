---
version: 1
slug: "ui-app-slint"
primary_target: "ui/app.slint"
related_targets: []
---

# nelody seq editor — surface brief

**Mode:** Operate. Desktop VST3/CLAP editor, pointer + keyboard, fixed 860×840, dark studio.
**Audience:** producers and composers routing one mono voice in a DAW; they open the window
repeatedly, audition against a playing transport, and edit steps.
**Job:** pick one of 30 algorithms, read the generated line, tune it, edit steps, export.
**Chosen world:** The Phosphor Field — a field instrument, not a dashboard and not a catalogue.

## Direction contract

THESIS: The editor is a dark measurement surface. One narrow tick rail indexes the generators,
one phase field owns the air, a rack of measured fader lines holds every parameter, and a signal
band along the foot records what the algorithm produced. The phosphor is the only saturated light
in the room; the rest is graphite, hairline rules and measured type.

OWN-WORLD: Field black (#071012), field surface (#081416), control (#0b1719), ink (#d7f4ec) and
muted ink (#7f9a9b) over 1px rules (#173034). Phosphor cyan (#6ff7d4) is the live state; signal
blue (#5aa8ff) carries slides and phase structure; signal amber (#ffc45c) carries the current-loop
outline and modulation; attention red (#ff5d45) belongs to time, manual pitch and destructive
action. 0px corners; circles only for plot nodes. Four phosphor stocks share one grammar — Cyan
(default), Amber, Ice, Magenta — and never move the control order.

STORY: The user reads the active algorithm as a poster mark, reads the phase field as the
algorithm's face, reads the last loop as a signal band along the foot, adjusts a parameter as a
measured line, and presses Generate as a field update. HISTORY is the read-only right-to-left
record; LOOP is the editable left-to-right piano roll. Both sit on one 54px piano-key gutter and
one hairline grid, and both fill the band height at every zoom.

FIRST VIEWPORT: 860×840. A 34px tick rail runs full height (01–30, active mark is a phosphor
block). A 58px two-row header carries the active generator as the 34px poster, Generate,
Randomize and Settings, with the wordmark, channel, clock, rate and HOST/FREE switch below.
The 380px work row is a 318px phase field beside a 470px parameter rack (description, formula,
scrollable two-column faders, tuning anchored at the foot). A 24px function strip, the signal
band, a 1px rule, a 34px utility footer with the two counter readouts and EXPORT MIDI, and a
20px status strip close the window. Settings can add a 94px LFO rack between the footer and the
status strip and scale the whole instrument to 60–100%.

FORM: Field instrument. The recurring silhouette is the fader line (4px rail, one 10px square
handle, an 11px label and a 13px value); its footer sibling is the counter line (9px caption over
a 22px count on one hairline). The second shape is the phase field: a square registration frame
with concentric rings and a radial plot.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.
