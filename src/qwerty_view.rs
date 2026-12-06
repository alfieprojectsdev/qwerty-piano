//! Picture of the computer keyboard, coloured by which piano key each
//! physical key plays. Used at the most scaffolded level.

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::collections::HashSet;

use crate::keymap::{is_black, note_name, offset_for};

const ROWS: [(f32, &[(Key, &str)]); 4] = [
    (0.0, &[
        (Key::Backtick, "`"), (Key::Num1, "1"), (Key::Num2, "2"), (Key::Num3, "3"), (Key::Num4, "4"),
        (Key::Num5, "5"), (Key::Num6, "6"), (Key::Num7, "7"), (Key::Num8, "8"), (Key::Num9, "9"),
        (Key::Num0, "0"), (Key::Minus, "-"), (Key::Equals, "="),
    ]),
    (1.5, &[
        (Key::Q, "Q"), (Key::W, "W"), (Key::E, "E"), (Key::R, "R"), (Key::T, "T"), (Key::Y, "Y"),
        (Key::U, "U"), (Key::I, "I"), (Key::O, "O"), (Key::P, "P"), (Key::OpenBracket, "["),
        (Key::CloseBracket, "]"),
    ]),
    (1.75, &[
        (Key::A, "A"), (Key::S, "S"), (Key::D, "D"), (Key::F, "F"), (Key::G, "G"), (Key::H, "H"),
        (Key::J, "J"), (Key::K, "K"), (Key::L, "L"), (Key::Semicolon, ";"), (Key::Quote, "'"),
    ]),
    (2.25, &[
        (Key::Z, "Z"), (Key::X, "X"), (Key::C, "C"), (Key::V, "V"), (Key::B, "B"), (Key::N, "N"),
        (Key::M, "M"), (Key::Comma, ","), (Key::Period, "."), (Key::Slash, "/"),
    ]),
];

pub fn draw(
    ui: &mut egui::Ui,
    base: u8,
    held_keys: &HashSet<Key>,
    target: Option<u8>,
    held_color: Color32,
    target_color: Color32,
) {
    let unit = (ui.available_width() / 15.0).min(46.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(unit * 15.0, unit * 4.0), Sense::hover());
    let p = ui.painter_at(rect);
    for (row, (indent, keys)) in ROWS.iter().enumerate() {
        for (i, (key, label)) in keys.iter().enumerate() {
            let r = Rect::from_min_size(
                rect.min + Vec2::new((indent + i as f32) * unit, row as f32 * unit),
                Vec2::splat(unit),
            )
            .shrink(2.0);
            let note = offset_for(*key).map(|o| base + o);
            let (fill, text) = match note {
                None => (Color32::from_gray(60), Color32::from_gray(110)),
                Some(n) if is_black(n) => (Color32::from_gray(25), Color32::from_gray(235)),
                Some(_) => (Color32::from_gray(240), Color32::from_gray(25)),
            };
            let fill = if held_keys.contains(key) {
                held_color
            } else if note.is_some() && note == target {
                target_color
            } else {
                fill
            };
            p.rect_filled(r, 4.0, fill);
            p.rect_stroke(r, 4.0, Stroke::new(1.0, Color32::from_gray(90)), StrokeKind::Inside);
            p.text(r.left_top() + Vec2::new(5.0, 3.0), Align2::LEFT_TOP, *label, FontId::proportional(13.0), text);
            if let Some(n) = note {
                p.text(
                    Pos2::new(r.right() - 4.0, r.bottom() - 3.0),
                    Align2::RIGHT_BOTTOM,
                    note_name(n),
                    FontId::proportional(10.0),
                    text,
                );
            }
        }
    }
}
