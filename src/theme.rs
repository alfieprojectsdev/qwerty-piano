//! Colours, fonts, text sizes and the small shapes used for feedback.
//!
//! Colour rules (see the UX design doc): one accent for "now/right" (blue),
//! one for "wrong" (orange), and every state also has a shape, so nothing
//! depends on telling red from green.

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Stroke, TextStyle,
};

/// "Now": the target key / current note, and a correct press.
pub const ACCENT: Color32 = Color32::from_rgb(30, 95, 215);
/// Lighter accent used to fill a target key, so its letter stays readable.
pub const ACCENT_FILL: Color32 = Color32::from_rgb(150, 192, 255);
/// "Wrong".
pub const WRONG: Color32 = Color32::from_rgb(215, 100, 0);
/// A key being held down (neutral: pressing isn't right or wrong by itself).
pub const PRESSED_WHITE: Color32 = Color32::from_gray(190);
pub const PRESSED_BLACK: Color32 = Color32::from_gray(95);
/// Notes already played in a lesson.
pub const DONE: Color32 = Color32::from_gray(140);
pub const INK: Color32 = Color32::from_gray(20);

pub const MUSIC: &str = "music";

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        MUSIC.into(),
        std::sync::Arc::new(FontData::from_static(include_bytes!("../assets/fonts/qwerty-piano-music.otf"))),
    );
    fonts.families.insert(FontFamily::Name(MUSIC.into()), vec![MUSIC.into()]);
    ctx.set_fonts(fonts);

    // Readable at practice distance: body 17 px, headings 24 px.
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(14.0)),
            (TextStyle::Body, FontId::proportional(17.0)),
            (TextStyle::Button, FontId::proportional(17.0)),
            (TextStyle::Heading, FontId::proportional(24.0)),
            (TextStyle::Monospace, FontId::monospace(16.0)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(10.0, 6.0);
        s.spacing.button_padding = egui::vec2(8.0, 4.0);
    });
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark {
    Check,
    Cross,
}

/// A check mark or a cross centred on `c`, `size` px across.
pub fn mark(p: &egui::Painter, c: Pos2, size: f32, m: Mark, color: Color32) {
    let s = size / 2.0;
    let w = (size * 0.16).max(2.0);
    let stroke = Stroke::new(w, color);
    match m {
        Mark::Check => {
            p.line_segment([Pos2::new(c.x - s * 0.8, c.y), Pos2::new(c.x - s * 0.2, c.y + s * 0.6)], stroke);
            p.line_segment([Pos2::new(c.x - s * 0.2, c.y + s * 0.6), Pos2::new(c.x + s * 0.85, c.y - s * 0.65)], stroke);
        }
        Mark::Cross => {
            p.line_segment([Pos2::new(c.x - s * 0.7, c.y - s * 0.7), Pos2::new(c.x + s * 0.7, c.y + s * 0.7)], stroke);
            p.line_segment([Pos2::new(c.x - s * 0.7, c.y + s * 0.7), Pos2::new(c.x + s * 0.7, c.y - s * 0.7)], stroke);
        }
    }
}

/// Draw a music-font glyph so that its baseline (the SMuFL origin) sits at `origin`.
pub fn music_glyph(p: &egui::Painter, origin: Pos2, glyph: char, em: f32, color: Color32) {
    let galley = p.layout_no_wrap(glyph.to_string(), FontId::new(em, FontFamily::Name(MUSIC.into())), color);
    let baseline = galley
        .rows
        .first()
        .and_then(|r| r.row.glyphs.first().map(|g| r.pos.y + g.pos.y))
        .unwrap_or(0.0);
    p.galley(Pos2::new(origin.x, origin.y - baseline), galley, color);
}

pub const G_CLEF: char = '\u{E050}';
pub const F_CLEF: char = '\u{E062}';
pub const SHARP: char = '\u{E262}';

/// WRONG darkened for text on the light staff paper (4.5:1 there).
pub const WRONG_INK: Color32 = Color32::from_rgb(170, 70, 0);

/// WCAG relative-luminance contrast ratio between two colours.
#[cfg(test)]
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn lum(c: Color32) -> f32 {
        let ch = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_letters_are_readable_on_every_key_state() {
        // text colours used on keys vs the fills they sit on (WCAG AA: 4.5)
        let dark_text = Color32::from_gray(25);
        let light_text = Color32::from_gray(240);
        for fill in [Color32::from_gray(245), PRESSED_WHITE, ACCENT_FILL] {
            assert!(contrast(dark_text, fill) >= 4.5, "{fill:?}");
        }
        for fill in [Color32::from_gray(30), PRESSED_BLACK, ACCENT] {
            assert!(contrast(light_text, fill) >= 4.5, "{fill:?}");
        }
        // shapes (note heads, marks) need 3:1 on the light staff paper
        let paper = Color32::from_gray(245);
        for c in [ACCENT, WRONG, DONE, INK] {
            assert!(contrast(c, paper) >= 3.0, "{c:?}");
        }
    }

    #[test]
    fn wrong_captions_are_readable_on_the_staff() {
        assert!(contrast(WRONG_INK, Color32::from_gray(245)) >= 4.5);
    }

    #[test]
    fn right_and_wrong_differ_in_greyscale() {
        // luminance gap so they're distinguishable without hue
        let grey = |c: Color32| 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
        assert!((grey(ACCENT) - grey(WRONG)).abs() > 30.0);
    }
}
