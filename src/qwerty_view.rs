//! Picture of the computer keyboard, coloured by which piano key each
//! physical key plays. Shown up to the Reading level; note names on the keys
//! only up to Assisted.

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Vec2};

use crate::keymap::{is_black, note_name, offset_for};
use crate::keys::{self, KeyLook};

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

/// Rows 2 and 3 (Q row and home row) carry every note; the number and Z rows
/// are drawn faint and short so the picture spends its height on the keys
/// that matter.
const ROW_H: [f32; 4] = [0.45, 1.0, 1.0, 0.45];
const UNITS_WIDE: f32 = 14.5;

/// Height the picture needs at a given key size.
pub fn height_for(unit: f32) -> f32 {
    ROW_H.iter().sum::<f32>() * unit
}

pub const MIN_UNIT: f32 = 42.0;

/// Largest key size that fits the space (keys between 42 and 64 px tall),
/// never wider than `width` so the picture is not clipped at the sides.
pub fn unit_for(width: f32, height: f32) -> f32 {
    (height / ROW_H.iter().sum::<f32>()).clamp(MIN_UNIT, 64.0).min(width / UNITS_WIDE)
}

pub fn draw(ui: &mut egui::Ui, base: u8, unit: f32, names: bool, look: &dyn Fn(Key, Option<u8>) -> KeyLook) {
    let size = Vec2::new(unit * UNITS_WIDE, height_for(unit));
    let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), size.y), Sense::hover());
    let rect = Rect::from_center_size(outer.center(), size);
    let p = ui.painter_at(outer);
    let letter = FontId::proportional((unit * 0.4).clamp(11.0, 24.0));
    let small = FontId::proportional((unit * 0.3).clamp(9.0, 18.0));
    // very small keys (narrow window, big zoom): letter only, so text never overlaps
    let show_names = names && unit >= 34.0;
    let mut y = rect.top();
    for (row, (indent, row_keys)) in ROWS.iter().enumerate() {
        let h = ROW_H[row] * unit;
        for (i, (key, label)) in row_keys.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(rect.left() + (indent + i as f32) * unit, y), Vec2::new(unit, h)).shrink(2.0);
            let note = offset_for(*key).map(|o| base + o);
            match note {
                None => {
                    p.rect_filled(r, 4.0, Color32::from_gray(50));
                    if h >= unit * 0.9 {
                        p.text(r.left_top() + Vec2::new(5.0, 3.0), Align2::LEFT_TOP, *label, small.clone(), Color32::from_gray(120));
                    }
                }
                Some(n) => {
                    let text = keys::paint(&p, r, is_black(n), look(*key, note), 5.0, true);
                    p.text(r.left_top() + Vec2::new(6.0, 3.0), Align2::LEFT_TOP, *label, letter.clone(), text);
                    if show_names {
                        p.text(Pos2::new(r.right() - 5.0, r.bottom() - 3.0), Align2::RIGHT_BOTTOM, note_name(n), small.clone(), text);
                    }
                }
            }
        }
        y += h;
    }
}
