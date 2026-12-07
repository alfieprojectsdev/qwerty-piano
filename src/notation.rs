//! Staff renderer. Treble staff by default; the bass staff (grand staff) is
//! only drawn when a note below middle C needs it. Both share one vertical
//! scale, so middle C sits on a single ledger line between them.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

use crate::theme::{self, Mark};

/// Diatonic position: C0 = 0, D0 = 1 ... B0 = 6, C1 = 7 ...
/// Sharps are drawn on the letter below (C# sits on C with a sharp sign).
pub fn diatonic(midi: u8) -> (i32, bool) {
    const LETTER: [(i32, bool); 12] = [
        (0, false), (0, true), (1, false), (1, true), (2, false), (3, false),
        (3, true), (4, false), (4, true), (5, false), (5, true), (6, false),
    ];
    let octave = midi as i32 / 12 - 1;
    let (l, sharp) = LETTER[(midi % 12) as usize];
    (octave * 7 + l, sharp)
}

const TREBLE_LINES: [i32; 5] = [30, 32, 34, 36, 38]; // E4 G4 B4 D5 F5
const BASS_LINES: [i32; 5] = [18, 20, 22, 24, 26]; // G2 B2 D3 F3 A3
const MIDDLE_C: i32 = 28;

/// Ledger lines needed for a note at diatonic position `d`.
/// With `bass` false (treble only) everything below the treble staff gets ledgers.
pub fn ledgers(d: i32, bass: bool) -> Vec<i32> {
    let mut v = Vec::new();
    if d >= 40 {
        v.extend((40..=d).step_by(2));
    } else if !bass && d <= 28 {
        let mut x = 28;
        while x >= d {
            v.push(x);
            x -= 2;
        }
    } else if bass && d <= 16 {
        let mut x = 16;
        while x >= d {
            v.push(x);
            x -= 2;
        }
    } else if bass && d == MIDDLE_C {
        v.push(MIDDLE_C);
    }
    v
}

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Done,
    Current,
    Upcoming,
    /// a wrongly played note shown as a ghost next to the current one
    Wrong,
    /// free-play history, and right-first-time notes on the Results screen
    Played,
    /// Results screen: a note missed on the first press (orange caption)
    Missed,
}

pub struct StaffNote {
    pub midi: u8,
    pub state: State,
    /// text under the note (note name and/or QWERTY key), empty for none
    pub caption: String,
    /// column index; Wrong ghosts share the column of the current note
    pub col: usize,
}

/// Does this set of notes need the bass staff?
pub fn needs_bass(notes: &[u8]) -> bool {
    notes.iter().any(|n| *n < 60)
}

pub struct Layout {
    half: f32,
    top_d: i32,
    bot_d: i32,
    caption_h: f32,
}

impl Layout {
    /// Fit the staff into `height` px. `bass` adds the bass staff; `range` is
    /// the (lowest, highest) note shown, so ledger notes above the treble
    /// staff and below the bass staff stay visible.
    pub fn fit(height: f32, bass: bool, captions: bool, range: Option<(u8, u8)>) -> Layout {
        // room up to C6 (two ledger lines) by default, more if a note needs it
        let top_d = range.map(|(_, hi)| diatonic(hi).0 + 2).unwrap_or(0).max(42);
        // room down to C2 on the grand staff, more if a note needs it
        let bot_d = if bass { range.map(|(lo, _)| diatonic(lo).0 - 2).unwrap_or(14).min(14) } else { 24 };
        let caption_h = if captions { 28.0 } else { 6.0 };
        let half = ((height - caption_h) / (top_d - bot_d) as f32).clamp(4.0, 16.0);
        Layout { half, top_d, bot_d, caption_h }
    }

    pub fn height(&self) -> f32 {
        (self.top_d - self.bot_d) as f32 * self.half + self.caption_h
    }

    pub fn col_w(&self) -> f32 {
        // wide enough for a caption like "C#4 W" without touching its neighbours
        let min = if self.caption_h > 10.0 { 60.0 } else { 0.0 };
        (self.half * 8.0).max(min)
    }

    fn clef_w(&self) -> f32 {
        self.half * 9.0
    }

    /// How many note columns fit in `width`.
    pub fn columns(&self, width: f32) -> usize {
        (((width - self.clef_w() - 10.0) / self.col_w()).floor() as usize).max(4)
    }
}

pub fn draw(ui: &mut egui::Ui, notes: &[StaffNote], lay: &Layout, bass: bool) {
    let half = lay.half;
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, lay.height()), Sense::hover());
    let p = ui.painter_at(rect);
    // Printed music is ink on paper; keep the staff light in every theme.
    p.rect_filled(rect, 4.0, Color32::from_gray(245));
    let ink = theme::INK;
    let y = |d: i32| rect.top() + (lay.top_d - d) as f32 * half + half;
    let left = rect.left() + 8.0;
    let x0 = left + lay.clef_w();
    let line = Stroke::new(1.2, ink);

    let lines: Vec<i32> = if bass {
        TREBLE_LINES.iter().chain(BASS_LINES.iter()).copied().collect()
    } else {
        TREBLE_LINES.to_vec()
    };
    for d in &lines {
        p.line_segment([Pos2::new(left, y(*d)), Pos2::new(rect.right() - 8.0, y(*d))], line);
    }
    let bottom_line = if bass { 18 } else { 30 };
    p.line_segment([Pos2::new(left, y(38)), Pos2::new(left, y(bottom_line))], Stroke::new(2.0, ink));
    // Clefs: SMuFL glyph origins sit on the line they name (G line, F line).
    // A SMuFL em is 4 staff spaces = 8 half-spaces.
    theme::music_glyph(&p, Pos2::new(left + half * 1.2, y(32)), theme::G_CLEF, half * 8.0, ink);
    if bass {
        theme::music_glyph(&p, Pos2::new(left + half * 1.2, y(24)), theme::F_CLEF, half * 8.0, ink);
    }

    for n in notes {
        let (d, sharp) = diatonic(n.midi);
        let mut cx = x0 + n.col as f32 * lay.col_w() + lay.col_w() / 2.0;
        if n.state == State::Wrong {
            cx += half * 2.6;
        }
        if cx > rect.right() - 12.0 {
            continue;
        }
        // A wrong note outside the staff's range is pinned to the edge with an
        // arrow, rather than resizing the staff mid-run.
        // Pinned notes sit a step inside the edge so the arrow clears the captions.
        let lo_y = y(lay.bot_d + 2);
        let hi_y = y(lay.top_d - 1);
        let raw_y = y(d);
        let pinned = n.state == State::Wrong && (raw_y > lo_y || raw_y < hi_y);
        let cy = if pinned { raw_y.clamp(hi_y, lo_y) } else { raw_y };
        let color = match n.state {
            State::Done => theme::DONE,
            State::Current => theme::ACCENT,
            State::Upcoming | State::Played | State::Missed => ink,
            State::Wrong => theme::WRONG,
        };
        let scale = if n.state == State::Current { 1.5 } else { 1.0 };
        if n.state == State::Current {
            p.rect_filled(
                Rect::from_center_size(Pos2::new(cx, rect.center().y), Vec2::new(lay.col_w() - 4.0, rect.height() - 4.0)),
                6.0,
                Color32::from_rgba_unmultiplied(30, 95, 215, 28),
            );
        }
        let lw = half * 2.4 * scale;
        for l in ledgers(d, bass).into_iter().filter(|_| !pinned) {
            p.line_segment([Pos2::new(cx - lw, y(l)), Pos2::new(cx + lw, y(l))], Stroke::new(1.4, color));
        }
        let radius = Vec2::new(half * 1.3, half * 0.95) * scale;
        p.add(egui::Shape::ellipse_filled(Pos2::new(cx, cy), radius, color));
        // stem: up for notes below the middle line of their staff, down otherwise
        let mid = if d >= MIDDLE_C || !bass { 34 } else { 22 };
        let (sx, sy2) = if d < mid {
            (cx + radius.x - 0.7, cy - half * 7.0)
        } else {
            (cx - radius.x + 0.7, cy + half * 7.0)
        };
        p.line_segment([Pos2::new(sx, cy), Pos2::new(sx, sy2)], Stroke::new(1.5, color));
        if sharp {
            theme::music_glyph(&p, Pos2::new(cx - radius.x - half * 2.4, cy), theme::SHARP, half * 8.0, color);
        }
        if n.state == State::Wrong {
            // shape as well as colour: a cross through the wrong note
            theme::mark(&p, Pos2::new(cx, cy), half * 3.2, Mark::Cross, theme::WRONG);
            if pinned {
                // arrow pointing the way the real note lies
                let dir = if raw_y > lo_y { 1.0 } else { -1.0 };
                let tip = Pos2::new(cx + half * 2.8, cy + dir * half * 2.4);
                let base_y = cy + dir * half * 0.6;
                p.add(egui::Shape::convex_polygon(
                    vec![tip, Pos2::new(tip.x - half, base_y), Pos2::new(tip.x + half, base_y)],
                    theme::WRONG,
                    Stroke::NONE,
                ));
            }
        }
        if !n.caption.is_empty() && n.state != State::Wrong {
            p.text(
                Pos2::new(cx, rect.bottom() - 4.0),
                Align2::CENTER_BOTTOM,
                &n.caption,
                FontId::proportional(if n.state == State::Current { 18.0 } else { 16.0 }),
                match n.state {
                    State::Current => theme::ACCENT,
                    State::Missed => theme::WRONG_INK,
                    _ => Color32::from_gray(45),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions() {
        assert_eq!(diatonic(60), (MIDDLE_C, false)); // C4
        assert_eq!(diatonic(64), (30, false)); // E4 bottom treble line
        assert_eq!(diatonic(77), (38, false)); // F5 top treble line
        assert_eq!(diatonic(43), (18, false)); // G2 bottom bass line
        assert_eq!(diatonic(61), (28, true)); // C#4
    }

    #[test]
    fn ledger_lines() {
        assert_eq!(ledgers(MIDDLE_C, true), vec![28]);
        assert_eq!(ledgers(MIDDLE_C, false), vec![28]);
        assert!(ledgers(30, false).is_empty());
        assert_eq!(ledgers(42, false), vec![40, 42]); // C6
        assert_eq!(ledgers(41, true), vec![40]); // B5
        assert!(ledgers(29, true).is_empty()); // D4 hangs below the treble staff
        assert_eq!(ledgers(26, false), vec![28, 26]); // A3 without a bass staff
    }

    #[test]
    fn fit_respects_height() {
        let l = Layout::fit(200.0, false, true, None);
        assert!(l.height() <= 200.0 + 0.01);
        let g = Layout::fit(200.0, true, true, None);
        assert!(g.half < l.half); // grand staff packs tighter in the same height
        // F6 (d=45) gets room above the staff
        let hi = Layout::fit(200.0, false, true, Some((60, 89)));
        assert_eq!(hi.top_d, 47);
        assert!(hi.height() <= 200.0 + 0.01);
        // C1 (d=7) gets room below the bass staff
        let lo = Layout::fit(290.0, true, true, Some((24, 72)));
        assert_eq!(lo.bot_d, 5);
    }
}
