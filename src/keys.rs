//! Shared look for a key (piano key or QWERTY key) in each state.

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind};

use crate::theme::{self, Mark};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct KeyLook {
    pub pressed: bool,
    pub target: bool,
    /// feedback mark and how much of it is left (1.0 = fresh, 0.0 = gone)
    pub flash: Option<(Mark, f32)>,
}

/// Paint a key's body and state; returns the colour to draw its text in.
/// `corner_mark` puts the check/cross in the top-right corner (for small keys
/// whose letters fill the middle) instead of across the upper key.
pub fn paint(p: &Painter, r: Rect, black: bool, look: KeyLook, rounding: f32, corner_mark: bool) -> Color32 {
    let (mut fill, mut text) = if black {
        (Color32::from_gray(30), Color32::from_gray(240))
    } else {
        (Color32::from_gray(245), Color32::from_gray(25))
    };
    if look.target {
        if black {
            fill = theme::ACCENT;
            text = Color32::WHITE;
        } else {
            fill = theme::ACCENT_FILL;
        }
    }
    if look.pressed {
        fill = if black { theme::PRESSED_BLACK } else { theme::PRESSED_WHITE };
        text = if black { Color32::from_gray(240) } else { Color32::from_gray(25) };
    }
    p.rect_filled(r, rounding, fill);
    let outline = if look.target {
        Stroke::new(3.0, theme::ACCENT)
    } else {
        Stroke::new(1.0, Color32::from_gray(80))
    };
    p.rect_stroke(r, rounding, outline, StrokeKind::Inside);
    if let Some((m, left)) = look.flash {
        let c = if m == Mark::Check { theme::ACCENT } else { theme::WRONG };
        let a = (left.clamp(0.0, 1.0) * 255.0) as u8;
        let c = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a);
        p.rect_stroke(r, rounding, Stroke::new(4.0, c), StrokeKind::Inside);
        let (size, centre) = if corner_mark {
            let size = r.width().min(r.height()) * 0.36;
            (size, Pos2::new(r.right() - size * 0.75, r.top() + size * 0.75))
        } else {
            let size = r.width().min(r.height()) * 0.5;
            (size, Pos2::new(r.center().x, r.top() + r.height() * 0.3))
        };
        theme::mark(p, centre, size, m, c);
    }
    text
}
