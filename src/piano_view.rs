//! On-screen piano for the notes the keyboard currently reaches.

use std::collections::HashMap;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Vec2};

use crate::keymap::{is_black, labels_for, note_name, SPAN};
use crate::keys::{self, KeyLook};

pub const MIN_HEIGHT: f32 = 110.0;

pub fn draw(ui: &mut egui::Ui, base: u8, height: f32, labels: bool, look: &dyn Fn(u8) -> KeyLook) {
    let lo = base;
    let hi = base + SPAN;
    let whites: Vec<u8> = (lo..=hi).filter(|n| !is_black(*n)).collect();
    let wh = height.max(MIN_HEIGHT);
    let ww = (ui.available_width() / whites.len() as f32).min(wh / 3.2).min(80.0);
    let size = Vec2::new(ww * whites.len() as f32, wh);
    let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), wh), Sense::hover());
    let rect = Rect::from_center_size(outer.center(), size);
    let p = ui.painter_at(outer);
    let letter = FontId::proportional((ww * 0.42).clamp(16.0, 24.0));
    let name = FontId::proportional((ww * 0.3).clamp(13.0, 16.0));

    let mut x_of = HashMap::new();
    for (i, n) in whites.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + Vec2::new(i as f32 * ww, 0.0), Vec2::new(ww, wh)).shrink(1.0);
        x_of.insert(*n, r.left());
        let text = keys::paint(&p, r, false, look(*n), 4.0, false);
        let mut y = r.bottom() - 8.0 - if n % 12 == 0 { name.size + 4.0 } else { 0.0 };
        if labels {
            for l in labels_for(n - lo) {
                p.text(Pos2::new(r.center().x, y), Align2::CENTER_BOTTOM, l, letter.clone(), text);
                y -= letter.size + 2.0;
            }
        }
        // C is the landmark: label every C with its octave number
        if n % 12 == 0 {
            p.text(Pos2::new(r.center().x, r.bottom() - 6.0), Align2::CENTER_BOTTOM, note_name(*n), name.clone(), Color32::from_gray(70));
        }
    }
    let bw = ww * 0.62;
    let bh = wh * 0.6;
    for n in (lo..=hi).filter(|n| is_black(*n)) {
        let Some(x) = x_of.get(&(n + 1)) else { continue };
        let r = Rect::from_min_size(Pos2::new(x - bw / 2.0, rect.top()), Vec2::new(bw, bh));
        let text = keys::paint(&p, r, true, look(n), 4.0, false);
        if labels {
            for l in labels_for(n - lo) {
                p.text(Pos2::new(r.center().x, r.bottom() - 6.0), Align2::CENTER_BOTTOM, l, letter.clone(), text);
            }
        }
    }
}
