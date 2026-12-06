//! Minimal grand-staff renderer: treble + bass staves sharing one vertical
//! scale, so middle C sits on a single ledger line between them.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

/// Diatonic position: C0 = 0, D0 = 1 ... B0 = 6, C1 = 7 ...
/// Sharps are drawn on the letter below (C# sits on C with a '#').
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
pub fn ledgers(d: i32) -> Vec<i32> {
    let mut v = Vec::new();
    if d >= 40 {
        v.extend((40..=d).step_by(2));
    } else if d <= 16 {
        let mut x = 16;
        while x >= d {
            v.push(x);
            x -= 2;
        }
    } else if d == MIDDLE_C {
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
    /// free-play history
    Played,
}

pub struct StaffNote {
    pub midi: u8,
    pub state: State,
    /// text under the note (note name and/or QWERTY key), empty for none
    pub caption: String,
    /// column index; Wrong ghosts share the column of the current note
    pub col: usize,
}

const HALF: f32 = 6.0; // half a staff space, px
const COL_W: f32 = 46.0;

pub fn draw(ui: &mut egui::Ui, notes: &[StaffNote], dark: bool) {
    let top_d = 44; // highest diatonic position with room (A5 + ledgers)
    let bot_d = 14; // lowest with room (D2-ish)
    let caption_h = 34.0;
    let h = (top_d - bot_d) as f32 * HALF + caption_h;
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter_at(rect);
    let paper = if dark { Color32::from_gray(235) } else { Color32::WHITE };
    let ink = Color32::from_gray(20);
    p.rect_filled(rect, 4.0, paper);
    let y = |d: i32| rect.top() + (top_d - d) as f32 * HALF;
    let x0 = rect.left() + 70.0;
    let line = Stroke::new(1.0, ink);

    for d in TREBLE_LINES.iter().chain(BASS_LINES.iter()) {
        p.line_segment([Pos2::new(rect.left() + 10.0, y(*d)), Pos2::new(rect.right() - 10.0, y(*d))], line);
    }
    // brace-ish bar joining the staves
    p.line_segment([Pos2::new(rect.left() + 10.0, y(38)), Pos2::new(rect.left() + 10.0, y(18))], Stroke::new(2.0, ink));
    // Clefs drawn the way they started out: a big G marking the G line and an
    // F (with its two dots) marking the F line. Teaches what the clefs mean.
    p.text(Pos2::new(rect.left() + 32.0, y(32)), Align2::CENTER_CENTER, "G", FontId::proportional(30.0), ink);
    p.circle_filled(Pos2::new(rect.left() + 48.0, y(32)), 2.0, Color32::from_rgb(200, 60, 60));
    p.text(Pos2::new(rect.left() + 30.0, y(24)), Align2::CENTER_CENTER, "F", FontId::proportional(30.0), ink);
    p.circle_filled(Pos2::new(rect.left() + 44.0, y(25)), 2.0, ink);
    p.circle_filled(Pos2::new(rect.left() + 44.0, y(23)), 2.0, ink);

    for n in notes {
        let (d, sharp) = diatonic(n.midi);
        let mut cx = x0 + n.col as f32 * COL_W + COL_W / 2.0;
        if n.state == State::Wrong {
            cx += 14.0;
        }
        if cx > rect.right() - 12.0 {
            continue;
        }
        let cy = y(d);
        let color = match n.state {
            State::Done => Color32::from_rgb(40, 150, 70),
            State::Current => Color32::from_rgb(20, 90, 200),
            State::Upcoming | State::Played => ink,
            State::Wrong => Color32::from_rgba_unmultiplied(210, 50, 50, 200),
        };
        if n.state == State::Current {
            p.rect_filled(
                Rect::from_center_size(Pos2::new(cx, rect.center().y), Vec2::new(COL_W - 6.0, rect.height() - 4.0)),
                6.0,
                Color32::from_rgba_unmultiplied(120, 200, 255, 60),
            );
        }
        for l in ledgers(d) {
            p.line_segment([Pos2::new(cx - 14.0, y(l)), Pos2::new(cx + 14.0, y(l))], Stroke::new(1.2, color));
        }
        // note head: slightly tilted look via wider ellipse
        let head = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(HALF * 2.6, HALF * 1.9));
        p.add(egui::Shape::ellipse_filled(head.center(), head.size() / 2.0, color));
        // stem: up for notes below the middle line of their staff, down otherwise
        let mid = if d >= MIDDLE_C { 34 } else { 22 };
        let (sx, sy2) = if d < mid { (cx + HALF * 1.25, cy - HALF * 7.0) } else { (cx - HALF * 1.25, cy + HALF * 7.0) };
        p.line_segment([Pos2::new(sx, cy), Pos2::new(sx, sy2)], Stroke::new(1.4, color));
        if sharp {
            p.text(Pos2::new(cx - 16.0, cy), Align2::CENTER_CENTER, "#", FontId::proportional(16.0), color);
        }
        if !n.caption.is_empty() && n.state != State::Wrong {
            p.text(
                Pos2::new(cx, rect.bottom() - 4.0),
                Align2::CENTER_BOTTOM,
                &n.caption,
                FontId::proportional(12.0),
                if n.state == State::Current { color } else { Color32::from_gray(70) },
            );
        }
    }
}

/// How many note columns fit in `width`.
pub fn columns_for(width: f32) -> usize {
    (((width - 80.0) / COL_W).floor() as usize).max(4)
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
        assert_eq!(ledgers(MIDDLE_C), vec![28]);
        assert!(ledgers(30).is_empty());
        assert_eq!(ledgers(42), vec![40, 42]); // C6
        assert_eq!(ledgers(41), vec![40]); // B5
        assert!(ledgers(29).is_empty()); // D4 hangs below the treble staff
    }
}
