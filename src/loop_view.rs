//! Pure piano-roll geometry for the editable LOOP signal band.
//!
//! The loop is one left-to-right pass of the current pattern: step columns against pitch rows.
//! Rendering stays in path strings so a 1024-step loop never instantiates a cell per step.

use crate::edits::{HIT_OFF, HIT_ON};
use crate::sequence::MAX_STEPS;
use std::fmt::Write;

/// Probability is split into four fixed-opacity path layers in the UI.
pub const NOTE_LAYERS: usize = 4;

/// One editable step of the current loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub step: usize,
    pub note: u8,
    pub hit: bool,
    pub velocity: f32,
    pub probability: f32,
    pub hit_override: u8,
    pub edited: bool,
    pub ratchet: u8,
    /// Microtiming as a fraction of one step, 0..0.9.
    pub offset: f32,
    /// Gate/length as a fraction of one step, 0.02..1.0.
    pub length: f32,
    pub slide: bool,
    pub manual: bool,
}

/// One editable cell rectangle in the 800x200 viewbox.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub step: usize,
    pub note: u8,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Loop {
    pub bg: String,
    pub bg_bars: String,
    pub grid: String,
    pub grid_steps: String,
    pub grid_beats: String,
    pub grid_bars: String,
    /// Four probability layers, faintest first.
    pub notes: [String; NOTE_LAYERS],
    pub marks_on: String,
    pub marks_off: String,
    pub manual: String,
    pub edited: String,
    pub slides: String,
    pub hits: Vec<Hit>,
    pub lo: i32,
    pub hi: i32,
}

fn rect(s: &mut String, x0: f32, y0: f32, x1: f32, y1: f32) {
    let _ = write!(s, "M{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1} Z ", x0, y0, x1, y0, x1, y1, x0, y1);
}

fn outline(s: &mut String, x0: f32, y0: f32, x1: f32, y1: f32) {
    let _ = write!(s, "M{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1} Z ", x0, y0, x1, y0, x1, y1, x0, y1);
}

fn clamped_range(lo: i32, hi: i32) -> (i32, i32) {
    let mut lo = lo.clamp(0, 104);
    let mut hi = hi.clamp(24, 128);
    if hi - lo < 24 {
        hi = lo + 24;
    }
    if hi > 128 {
        hi = 128;
        lo = (hi - 24).max(0);
    }
    (lo, hi)
}

/// Pitch range for the loop, snapped outward to octaves with one pad and a two-octave floor.
pub fn range(notes: &[Note], pad: i32) -> (i32, i32) {
    let mut mn = None;
    let mut mx = None;
    for note in notes {
        let n = note.note as i32;
        mn = Some(mn.map_or(n, |v: i32| v.min(n)));
        mx = Some(mx.map_or(n, |v: i32| v.max(n)));
    }
    match (mn, mx) {
        (Some(mn), Some(mx)) => {
            let pad = pad.max(0);
            clamped_range(
                (mn - pad).div_euclid(12) * 12,
                ((mx + pad).div_euclid(12) + 1) * 12,
            )
        }
        _ => (48, 72),
    }
}

/// Build one loop. `length` may be fractional; `steps` columns still locate the editable cells.
pub fn build(
    notes: &[Note],
    steps: usize,
    length: f32,
    lo: i32,
    hi: i32,
    w: f32,
    h: f32,
    steps_per_beat: f32,
) -> Loop {
    let steps = steps.clamp(1, MAX_STEPS);
    let (lo, hi) = clamped_range(lo, hi);
    let rows = (hi - lo).max(1) as f32;
    let rh = h / rows;
    let cw = w / steps as f32;
    let spb = if steps_per_beat.is_finite() && steps_per_beat > 0.0 {
        steps_per_beat
    } else {
        4.0
    };
    let loop_len = if length.is_finite() {
        length.clamp(0.02, steps as f32)
    } else {
        steps as f32
    };
    let end_x = (loop_len * cw).clamp(0.0, w);

    let mut roll = Loop { lo, hi, ..Default::default() };
    for n in lo..hi {
        let y = (hi - 1 - n) as f32 * rh;
        if matches!(n.rem_euclid(12), 1 | 3 | 6 | 8 | 10) {
            rect(&mut roll.bg, 0.0, y, w, y + rh);
        }
        if n.rem_euclid(12) == 0 {
            let yb = y + rh;
            let _ = write!(roll.grid, "M0 {:.1} L{:.1} {:.1} ", yb, w, yb);
        }
    }
    let bar_steps = spb * 4.0;
    for k in 0..=steps {
        let x = k as f32 * cw;
        let beat = (k as f32).rem_euclid(spb);
        let bar = (k as f32).rem_euclid(bar_steps);
        if bar.abs() < 1e-6 {
            let _ = write!(roll.grid_bars, "M{x:.1} 0 L{x:.1} {h:.1} ");
        } else if beat.abs() < 1e-6 {
            if cw * spb >= 2.5 {
                let _ = write!(roll.grid_beats, "M{x:.1} 0 L{x:.1} {h:.1} ");
            }
        } else if cw >= 4.0 {
            let _ = write!(roll.grid_steps, "M{x:.1} 0 L{x:.1} {h:.1} ");
        }
    }
    if loop_len < steps as f32 {
        let _ = write!(roll.grid_bars, "M{end_x:.1} 0 L{end_x:.1} {h:.1} ");
    }
    for k in 0..(steps as f32 / bar_steps).ceil() as usize {
        let x0 = k as f32 * bar_steps * cw;
        if x0 >= w {
            break;
        }
        let x1 = (x0 + bar_steps * cw).min(w);
        if k % 2 == 1 {
            rect(&mut roll.bg_bars, x0, 0.0, x1, h);
        }
    }

    let onset_x = |note: &Note| ((note.step as f32) + note.offset.clamp(0.0, 0.9)) * cw;
    for note in notes {
        let n = note.note as i32;
        if !(lo..hi).contains(&n) {
            continue;
        }
        let row_top = (hi - 1 - n) as f32 * rh;
        if !note.hit {
            if note.hit_override == HIT_OFF {
                let x0 = note.step as f32 * cw;
                let x1 = (x0 + cw).min(w);
                roll.hits.push(Hit { step: note.step, note: note.note, x0, y0: row_top, x1, y1: row_top + rh });
                rect(&mut roll.marks_off, (x1 - 3.0).max(x0), row_top + 1.0, x1, row_top + 4.0);
                outline(&mut roll.edited, x0, row_top, x1, row_top + rh);
            }
            continue;
        }
        let x0 = onset_x(note).max(0.0);
        let x1 = (x0 + note.length.clamp(0.02, 1.0) * cw).min(w);
        if x1 <= x0 {
            continue;
        }
        let note_h = (note.velocity.clamp(0.0, 1.0) * (rh - 1.0)).max(3.0).min(rh);
        let top = row_top + (rh - note_h) * 0.5;
        let bottom = top + note_h;
        let layer = ((note.probability.clamp(0.0, 1.0) * NOTE_LAYERS as f32) as usize)
            .min(NOTE_LAYERS - 1);
        let segments = note.ratchet.clamp(1, 4) as usize;
        for segment in 0..segments {
            let sx0 = x0 + (x1 - x0) * segment as f32 / segments as f32;
            let sx1 = x0 + (x1 - x0) * (segment + 1) as f32 / segments as f32 - 0.8;
            let sx1 = sx1.max(sx0 + 1.0);
            rect(&mut roll.notes[layer], sx0, top, sx1, bottom);
        }
        roll.hits.push(Hit { step: note.step, note: note.note, x0, y0: top, x1, y1: bottom });
        if note.hit_override == HIT_ON {
            rect(&mut roll.marks_on, (x1 - 3.0).max(x0), (bottom - 3.0).max(top), x1, bottom);
        }
        if note.manual {
            rect(&mut roll.manual, x0, top, (x0 + 2.0).min(x1), bottom);
        }
        if note.edited {
            outline(&mut roll.edited, x0, top, x1, bottom);
        }
        if note.slide {
            let next = notes
                .iter()
                .filter(|n| n.hit && n.step > note.step)
                .min_by_key(|n| n.step)
                .or_else(|| notes.iter().find(|n| n.hit));
            if let Some(next) = next {
                let nx = onset_x(next);
                let y = top + note_h * 0.5;
                if nx > x1 {
                    let _ = write!(roll.slides, "M{x1:.1} {y:.1} L{nx:.1} {y:.1} ");
                } else if x1 < w {
                    let _ = write!(roll.slides, "M{x1:.1} {y:.1} L{w:.1} {y:.1} M0 {y:.1} L{nx:.1} {y:.1} ");
                }
            }
        }
    }

    for s in [
        &mut roll.bg,
        &mut roll.bg_bars,
        &mut roll.grid,
        &mut roll.grid_steps,
        &mut roll.grid_beats,
        &mut roll.grid_bars,
        &mut roll.marks_on,
        &mut roll.marks_off,
        &mut roll.manual,
        &mut roll.edited,
        &mut roll.slides,
    ] {
        if s.is_empty() {
            s.push_str("M0 0 ");
        }
    }
    for s in &mut roll.notes {
        if s.is_empty() {
            s.push_str("M0 0 ");
        }
    }
    roll
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(step: usize, note: u8) -> Note {
        Note {
            step,
            note,
            hit: true,
            velocity: 0.8,
            probability: 0.9,
            hit_override: 0,
            edited: false,
            ratchet: 1,
            offset: 0.0,
            length: 0.25,
            slide: false,
            manual: false,
        }
    }

    #[test]
    fn range_snaps_outward_and_keeps_two_octaves() {
        let notes = [note(0, 60), note(1, 71)];
        assert_eq!(range(&notes, 0), (60, 84));
        assert_eq!(range(&notes, 12), (48, 84));
        assert_eq!(range(&[], 12), (48, 72));
    }

    #[test]
    fn cells_encode_gate_offset_ratchet_and_probability() {
        let mut a = note(0, 60);
        a.length = 0.5;
        a.offset = 0.25;
        a.ratchet = 3;
        a.probability = 0.1;
        let mut b = note(1, 60);
        b.probability = 0.95;
        let roll = build(&[a, b], 4, 4.0, 48, 72, 800.0, 200.0, 4.0);
        assert_eq!(roll.notes[0].matches('M').count(), 3, "three ratchet segments");
        assert!(roll.notes[3].contains('M'));
        assert_eq!(roll.hits.len(), 2);
        assert!((roll.hits[0].x0 - 50.0).abs() < 0.1);
    }

    #[test]
    fn force_off_still_gets_a_hit_and_edited_outline() {
        let mut off = note(2, 64);
        off.hit = false;
        off.hit_override = HIT_OFF;
        off.edited = true;
        let roll = build(&[off], 4, 4.0, 48, 72, 800.0, 200.0, 4.0);
        assert_eq!(roll.hits.len(), 1);
        assert!(roll.marks_off.starts_with('M'));
        assert!(roll.edited.starts_with('M'));
    }

    #[test]
    fn manual_pitch_and_slide_have_their_own_paths() {
        let mut a = note(0, 60);
        a.manual = true;
        a.slide = true;
        let b = note(2, 67);
        let roll = build(&[a, b], 4, 4.0, 48, 72, 800.0, 200.0, 4.0);
        assert!(roll.manual.starts_with('M'));
        assert!(roll.slides.starts_with('M'));
    }

    #[test]
    fn fractional_loop_draws_an_end_line_and_stays_finite() {
        let roll = build(&[note(0, 60)], 8, 6.5, 48, 72, 800.0, 200.0, 4.0);
        assert!(roll.grid_bars.matches('M').count() >= 2);
        assert!(!roll.bg.contains("NaN"));
        assert!(roll.hits.iter().all(|h| h.x0.is_finite() && h.y1.is_finite()));
    }
}
