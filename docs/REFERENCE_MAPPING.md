# Reference mapping: nrum seq + `_nMelody_old` → nelody seq

This map records where every mode, view and machine came from, so follow-up agents can trace a
row back to its reference instead of guessing. Two references feed nelody seq:

- **nrum seq** (the drum-sequencer ancestor project): the plugin skeleton, UI design,
  parameter set, post-transform pipeline and editor/export plumbing. Its percussive lane
  concept was removed.
- **`_nMelody_old`**: the mono voice machinery that survived — the
  Fresh/Retrigger/Legato/Tie transition machine, `pitch_for`, the packed-note history ring and
  its right-to-left geometry, and the 13 original generators with the acid infrastructure
  (`AcidLine`, root-biased degree weights, accent/slide/octave flag knobs).

## Where each mode came from

The `Mode` enum in `src/modes.rs` is one list for host, generators and views. Acid starts at
index 25 because the melody modes build the non-acid half of that split.

### Category summary

| Category | Modes | Count |
|---|---|---:|
| Rhythm | Euclidean · Oscillator / Phase · L-System Grammar | 3 |
| Stochastic | Mozart Dice · Markov Walk · Probabilistic (Bernoulli) · Brownian Walk · Lévy Flight | 5 |
| Chaos / Physics | Logistic Map · Arnold Circle Map · Tent Map · Hénon Map | 4 |
| Fractal | — (reserved, currently empty) | 0 |
| Cellular | Cellular Automaton · Life-like CA | 2 |
| Geometric | Eulerian Walk · Hilbert Curve | 2 |
| Number Theory | Golomb Ruler · Xenakis Sieve · Fibonacci / Sturmian · Thue-Morse · Rudin-Shapiro · Ulam Spiral Primes | 6 |
| Music Theory | Tonnetz Walk · Arpeggiator · Walking Bass | 3 |
| Acid | Acid Random · Acid Euclid · Acid Markov · Acid Motif · Acid Shift Register | 5 |
| **Total** | | **30** |

| Index (host/display) | nelody seq mode | Group | Origin | View in nelody seq |
|---:|---|---|---|---|
| 0 | Euclidean | Rhythm | nrum seq Euclidean (per-lane rings) collapsed to one ring + contour walk by 1/φ | Necklace ring, filled hit polygon, playhead hand |
| 1 | Oscillator / Phase | Rhythm | nrum seq Oscillator re-purposed: the sampled curve IS the pitch contour | Waveform curve + step dots + contour + playhead column; Euclid places the onsets |
| 2 | L-System Grammar | Rhythm | Both (nrum seq wording, `_nMelody_old` A/B contour mapping) | A/B word strip with A=bar/B=dot, contour over it |
| 3 | Mozart Dice | Stochastic | `_nMelody_old` Dice (11-cell bank) | One cell per bar, rolled pitch as bar height; one die spans cells 0,2,…,10 and `density` is transposition jitter |
| 4 | Markov Walk | Stochastic | nrum seq Markov over the 7-degree melody graph | Graph over rest + 7 degrees, taken edges drawn; single-octave degree path, slot 0 = tonic |
| 5 | Bernoulli | Stochastic | nrum seq Bernoulli | Coin dots: hits on the contour, misses on the baseline |
| 6 | Brownian Walk | Stochastic | New wave: reflected random walk | Walk path + onset dots; Gaussian step σ = 0.01 + 0.2·density, `phase` = start position (no drift) |
| 7 | Lévy Flight | Stochastic | New wave: heavy-tailed walk | Walk path + onset dots; Pareto α = 2 − 1.5·density, min step 0.02 + 0.06·density, folded |
| 8 | Logistic Map | Chaos / Physics | `_nMelody_old` Logistic | Parabola + the orbit points; onsets are top-k peaks, pitch reads a delayed orbit sample |
| 9 | Arnold Circle Map | Chaos / Physics | `_nMelody_old` CircleMap | Phasor: outer circle, inner θ circle, unwrapped phase spiral |
| 10 | Tent Map | Chaos / Physics | New wave: piecewise-linear map | Tent map + orbit/onset dots; μ = 1 + 0.99·density, pitch reads a delayed orbit sample |
| 11 | Hénon Map | Chaos / Physics | New wave: 2-D attractor | 2-D attractor scatter; a = 1 + 0.4·density, b = 0.3, move-size onsets, y pitch |
| 12 | Cellular Automaton | Cellular | nrum seq Cellular on one ring | CA space-time rings, selected generation solid, unselected generations dim, playhead column |
| 13 | Life-like CA | Cellular | nrum seq Life mode, adapted to one melodic line | 16×8 torus grid with every cell drawn (dead dim, live solid); `pulses` = warm-up generations, `ca_rule` selects Life/HighLife/Seeds/Day & Night/Dense, `symmetry` selects the seed shape. Each step reads one column; live rows become a scale-degree slot and population drives accent |
| 14 | Eulerian Walk | Geometric | `_nMelody_old` Euler | Directed graph, Hierholzer circuit, rest vertex R |
| 15 | Hilbert Curve | Geometric | New wave: space-filling curve | 2-D Hilbert order grid/path |
| 16 | Golomb Ruler | Number Theory | `_nMelody_old` Golomb | Ruler marks with every inter-mark gap as an arc |
| 17 | Xenakis Sieve | Number Theory | nrum seq Sieve with degree-per-residue-class melody | Three residue-class rows with member dots, mask shows which survive |
| 18 | Fibonacci / Sturmian | Number Theory | nrum seq Fibonacci turned melodic | Staircase of floor((i+1)α), onsets marked |
| 19 | Thue-Morse | Number Theory | New wave: automatic sequence | Binary word strip + Nørgård infinity-series contour; onsets spread evenly over the 1s, `phase`/seed/variation slide the window |
| 20 | Rudin-Shapiro | Number Theory | New wave: automatic sequence | Binary word strip + index contour; onsets spread evenly over the 1s, `phase`/seed/variation slide the window |
| 21 | Ulam Spiral Primes | Number Theory | New wave: prime spiral | 2-D Ulam spiral with prime/hit marks; starts at integer `1 + round(64·phase) + round(64·seed) + 5·variation` |
| 22 | Tonnetz Walk | Music Theory | nrum seq Markov position filled by the melody project's Tonnetz | P/L/R lattice with visited triangles filled, walk line, note-name nodes |
| 23 | Arpeggiator | Music Theory | New wave: chord-tone arp | Diatonic piano roll (single-octave degree path): degrees 1-3-5-7 of the selected scale/tuning |
| 24 | Walking Bass | Music Theory | New wave: chord + chromatic approach | Absolute piano roll; ping-pong chord tones on even steps, chromatic approach on the weak step, `phase` = approach side |
| 25 | Acid Random | Acid | `_nMelody_old` AcidRandom | Acid piano roll |
| 26 | Acid Euclid | Acid | `_nMelody_old` AcidEuclid (nesting Euclid for flags) | Acid piano roll |
| 27 | Acid Markov | Acid | nrum seq Markov position filled by the melody project's transition chains | Acid piano roll |
| 28 | Acid Motif | Acid | `_nMelody_old` AcidMotif (mutating repeats) | Acid piano roll |
| 29 | Acid Shift Register | Acid |Both lineage: nrum seq L-System slot, `_nMelody_old` register distillation | Acid piano roll (register fields as rows) |

Everything else in nelody seq's UI is either the nrum seq design untouched (header, generate/
randomize buttons, clock row, settings slide-in, credits, scope chips, 860×840 fixed window)
or the melody-specific replacements of the two drum-only slots:

| nrum seq slot | nelody seq replacement |
|---|---|
| 8 drum-lane enable chips | Tuning row: Root NumBox, Scale chip, Octaves NumBox, NTS bend chip |
| Velocity/Lane rows and the step matrix | Acid slider row (modes 14+: Slide, Accent, Octave jump) |
| Pattern matrix card (bottom) | MIDI history card: `history-bg` / `history-grid` / `history-notes` in an 800×200 viewbox, right-to-left over `history_bars` |
| GM channel 10 / note map header line | MIDI channel 1 mono voice line |

## Mode-specific control meanings

`ui/app.slint` `pulse-label`/`density-label`/`phase-label`/`osc-label`/`ca-label` are the
presentation source of truth; `GenParams` use in each generator is the behavioural one. The
mapping highlights, for modes where the knob name is wrong in the generic sense:

| Mode | Pulses actually means | Density actually means | Phase actually means |
|---|---|---|---|
| 1 Golomb | Ruler order (1..=4 → RULERS[order]) | — | moves the mark offsets |
| 2 Logistic | Target hits | Growth r (via `logistic_r`) | Initial x |
| 5 Dice | Dice per bar (1–3) | Root bias of the roll | — |
| 7 Cellular | Which generation row plays | Cell density | Generation offset |
| 8 Markov | Walk activity | Rest probability | Leapiness (via osc_rate) |
| 9 Oscillator | Requested hits | Euclidean onset density | Sample phase (with `osc_rate` cycles) |
| 11 Sieve | Union terms (0–2) | Fraction of members kept | Residue shift |
| 14–18 acid | Note count / motif length / register width | Root bias / leapiness | Mutation / register flip |
| 19–20 Thue-Morse / Rudin-Shapiro | Target hits (spread over the 1s) | Keep fraction | Word offset |
| 21 Brownian | Target hits | Gaussian step σ = 0.01 + 0.2·density | Start position (0 = middle), no drift |
| 22 Lévy Flight | Target hits | Pareto tail α = 2 − 1.5·density and min step 0.02 + 0.06·density | Start position (0 = middle), no drift |
| 23 Tent Map | Target hits | Map μ = 1 + 0.99·density | Initial x (after a 32-step transient) |
| 24 Hénon Map | Target hits | Chaos a = 1 + 0.4·density | Initial x near the origin (64-step transient) |
| 25 Arpeggiator | Chord tones 1-3-5-7 (1–4 used) | Step gate | Direction (up/down/up-down/random) |
| 26 Walking Bass | Chord tones (1–4) | Chromatic approach chance on the weak step | Approach side (below/above/mixed) |
| 27 Hilbert Curve | Curve order (1–5) | Step gate | Quarter-turn rotation |
| 28 Ulam Primes | Target hits | Prime keep fraction (spread over the primes) | Start integer `1 + round(64·phase) + round(64·seed) + 5·variation` |
| 29 Life-like CA | Warm-up generations (0–64) | Cell density and onset gate | (unused) |
| Symmetry | Cellular/Life: seed shape (Centre/Stripes/Solid+gap/Random); L-system: grammar family (A/B/C/D/Auto) | | |
| Markov bias | Four 2-bit fields: rest, self-repeat, chord-tone/role preference and novelty leaps | | |

`GenParams::mode_data` is the Phase-5 bridge for future typed mode parameters: fixed, zero-filled
slots whose meaning belongs to the individual mode. Until a mode documents a slot, it must leave
the array untouched. The first candidate is a Brownian/Lévy step-size slot, so `density` can own
the hit count without also deciding how far the walk moves.

The acid knobs map 1:1 to `_nMelody_old`: `slide`, `accent`, `oct_jump`. They are filtered
through sharpness in the old project's "effective value" interface; here they are plain
probabilities applied per note, and the invariant that they never reshuffle the line is tested
in `sequence::tests::acid_knobs_only_add_or_remove_flags`.

## Shared interaction patterns retained from the references

- One shared pattern snapshot drives audio output, the panel preview and MIDI export.
- A Generate switch is host-mappable and bumps the persisted variation counter when it flips,
  on→off and off→on.
- Rotate and mirror are post-generator transforms over every per-step view array (including
  `slots`); `Pattern.rotation` and `Pattern.mirrored` let a panel map a display slot back to the
  generator step it drew. Slot-based contours (Rudin-Shapiro, Sieve, Eulerian) carry an explicit
  `Pattern.slots` degree, so their pitch stays on scale-degrees instead of contour bins.
- η-style deterministic randomize draws all groups in a fixed order and skips disabled scope
  bits, so enabling a group never changes what another group received. Values come from
  mode-aware palettes, so a Euclidean line randomizes to 3, 5 or 7 pulses and every mode stays
  inside its own `pulse_limit`.
- Host-visible metadata (author/GitHub credit, waveform names, mode names) is read from the Rust
  side, so the panel cannot drift from the plug-in metadata. The contact email and support link
  were removed from the plug-in; the support link lives in the README.
- All user-facing parameters are host-automatable; nothing musical lives outside the host.
