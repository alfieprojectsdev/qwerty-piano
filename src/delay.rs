//! The delay check: the app plays a steady click and the learner taps along.
//! The typical gap between each click being made and the tap that answers it
//! is the delay to allow for on that sound device.
//!
//! What it measures is the whole loop: the sound device and earphones, the
//! keyboard, and the learner's own habit of tapping a little early or late.
//! That is the number a timing score has to allow for. Wired earphones
//! usually come out near zero; Bluetooth earphones add 150 to 300 ms.

use std::time::{Duration, Instant};

pub const CLICKS: u32 = 12;
/// The first clicks are for finding the beat; they don't count.
pub const WARMUP: usize = 4;
/// One click a second. A tap is matched to the nearest click, so the slower
/// the clicks, the bigger the delay that can be measured (up to half of this).
pub const EVERY: Duration = Duration::from_millis(1000);
/// Least number of counted clicks that need a tap.
pub const MIN_COUNTED: usize = 5;
/// If the taps wander more than this around their middle value, the result
/// isn't trustworthy.
pub const MAX_SPREAD_MS: f32 = 60.0;
/// Above this the delay is easy to hear.
pub const NOTICEABLE_MS: f32 = 120.0;

pub struct Check {
    pub device: String,
    pub beats: Vec<Instant>,
    pub taps: Vec<Instant>,
    pub result: Option<Result<f32, String>>,
    pub started: Instant,
}

impl Check {
    pub fn new(device: String) -> Check {
        Check { device, beats: Vec::new(), taps: Vec::new(), result: None, started: Instant::now() }
    }

    /// The clicks should long be over but haven't all arrived: the sound
    /// stalled without reporting an error.
    pub fn stalled(&self, now: Instant) -> bool {
        (self.beats.len() as u32) < CLICKS && now > self.started + EVERY * (CLICKS + 3)
    }

    /// All clicks played, and the time for answering the last one is over.
    pub fn clicks_done(&self, now: Instant) -> bool {
        self.beats.len() as u32 >= CLICKS && self.beats.last().is_some_and(|b| now > *b + EVERY / 2)
    }
}

fn signed_ms(a: Instant, b: Instant) -> f32 {
    if a >= b {
        a.duration_since(b).as_secs_f32() * 1000.0
    } else {
        -(b.duration_since(a).as_secs_f32() * 1000.0)
    }
}

fn median(v: &mut [f32]) -> f32 {
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// The delay in ms (tap minus click), or a plain reason it couldn't be measured.
pub fn measure(beats: &[Instant], taps: &[Instant]) -> Result<f32, String> {
    let half = EVERY.as_secs_f32() * 500.0;
    let counted = beats.len().saturating_sub(WARMUP);
    let mut offsets: Vec<f32> = beats
        .iter()
        .skip(WARMUP)
        .filter_map(|&b| {
            taps.iter().map(|&t| signed_ms(t, b)).filter(|d| d.abs() < half).min_by(|x, y| x.abs().total_cmp(&y.abs()))
        })
        .collect();
    if offsets.len() < MIN_COUNTED {
        return Err(format!(
            "Only {} of the {counted} counted clicks had a tap near them. Tap once on every click.",
            offsets.len()
        ));
    }
    let mid = median(&mut offsets);
    let mut dev: Vec<f32> = offsets.iter().map(|o| (o - mid).abs()).collect();
    let spread = median(&mut dev);
    if spread > MAX_SPREAD_MS {
        return Err(format!(
            "The taps were too uneven to measure (they wandered by about {spread:.0} ms). \
             Try again and keep a steady beat, like clapping along to a song."
        ));
    }
    Ok(mid)
}

/// The delay as shown: tapping slightly early can make it negative, which
/// would only confuse, so it shows as 0.
pub fn shown(ms: f32) -> u32 {
    ms.max(0.0).round() as u32
}

/// What the delay means for practice, in plain words.
pub fn verdict(ms: f32) -> &'static str {
    if ms > NOTICEABLE_MS {
        "That delay is easy to hear. It's fine for the note-reading lessons, which don't score timing. \
         For lessons about keeping a steady beat, wired earphones will be better."
    } else if ms > 60.0 {
        "You may notice it in quick passages, but it's fine for these lessons."
    } else {
        "That's small. You won't notice it."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t0: Instant, ms: i64) -> Instant {
        // every test keeps its times after t0, so this never goes before it
        if ms >= 0 { t0 + Duration::from_millis(ms as u64) } else { t0 - Duration::from_millis((-ms) as u64) }
    }

    fn beats(t0: Instant) -> Vec<Instant> {
        (0..CLICKS as i64).map(|i| at(t0, 1000 + i * 1000)).collect()
    }

    #[test]
    fn steady_taps_give_their_delay() {
        let t0 = Instant::now();
        let b = beats(t0);
        let jitter = [5, -8, 12, 0, -3, 7, -10, 4, 2, -6, 9, -1];
        let taps: Vec<Instant> = (0..CLICKS as usize).map(|i| at(t0, 1000 + i as i64 * 1000 + 220 + jitter[i])).collect();
        let ms = measure(&b, &taps).unwrap();
        assert!((ms - 222.0).abs() < 10.0, "{ms}");
    }

    #[test]
    fn early_taps_are_negative_but_show_as_zero() {
        let t0 = Instant::now();
        let b = beats(t0);
        let taps: Vec<Instant> = b.iter().map(|&x| at(x, 0) - Duration::from_millis(20)).collect();
        let ms = measure(&b, &taps).unwrap();
        assert!((ms + 20.0).abs() < 1.0, "{ms}");
        assert_eq!(shown(ms), 0);
    }

    #[test]
    fn warmup_taps_and_extra_taps_are_ignored() {
        let t0 = Instant::now();
        let b = beats(t0);
        // wild taps during the warm-up, steady ones after
        let mut taps: Vec<Instant> = b.iter().take(WARMUP).map(|&x| x + Duration::from_millis(450)).collect();
        taps.extend(b.iter().skip(WARMUP).map(|&x| x + Duration::from_millis(30)));
        let ms = measure(&b, &taps).unwrap();
        assert!((ms - 30.0).abs() < 1.0, "{ms}");
    }

    #[test]
    fn too_few_taps_is_an_error() {
        let t0 = Instant::now();
        let b = beats(t0);
        let taps: Vec<Instant> = b.iter().skip(WARMUP).take(3).map(|&x| x + Duration::from_millis(30)).collect();
        assert!(measure(&b, &taps).unwrap_err().starts_with("Only 3 of the 8"));
    }

    #[test]
    fn uneven_taps_are_an_error() {
        let t0 = Instant::now();
        let b = beats(t0);
        let offs = [0, 300, -250, 200, -300, 100, -150, 250];
        let taps: Vec<Instant> = b.iter().skip(WARMUP).zip(offs).map(|(&x, o)| at(x, o)).collect();
        assert!(measure(&b, &taps).unwrap_err().contains("uneven"));
    }

    #[test]
    fn done_only_after_the_last_answer_window() {
        let t0 = Instant::now();
        let mut c = Check::new("x".into());
        c.beats = beats(t0);
        let last = *c.beats.last().unwrap();
        assert!(!c.clicks_done(last + Duration::from_millis(100)));
        assert!(c.clicks_done(last + Duration::from_millis(600)));
    }
}
