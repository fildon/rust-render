mod palette;

use palette::{Palette, BLACK};
use std::array;
use wasm_bindgen::prelude::*;

const MAX_ITERATIONS: u32 = 100;
/// Points further out than this, squared, have escaped. A smaller limit would
/// still give the right shape, but would leave visible bands in the colour.
const ESCAPE: f32 = 256.0;
/// How close counts as coming back to the same place
const SAME_PLACE: f32 = 1e-6;
/// How much of the complex plane fits across the shorter side of the screen
const VIEW: f32 = 3.0;

/// How many points to work on at once
const LANES: usize = 4;
type Lanes = [f32; LANES];

#[wasm_bindgen]
pub struct Renderer {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    palette: Palette,
}

#[wasm_bindgen]
impl Renderer {
    #[wasm_bindgen(constructor)]
    pub fn new(width: usize, height: usize) -> Renderer {
        Renderer {
            width,
            height,
            pixels: vec![BLACK; width * height],
            palette: Palette::new(),
        }
    }

    /// Where the pixels are in memory, so that they can be read without a copy
    pub fn pixels(&self) -> *const u32 {
        self.pixels.as_ptr()
    }

    pub fn render(&mut self, timestamp: f64) {
        let (sin, cos) = (timestamp / 5000.0).sin_cos();
        let c = (0.7885 * sin as f32, 0.7885 * cos as f32);
        let scale = VIEW / self.width.min(self.height) as f32;
        let left = (0.5 - self.width as f32 / 2.0) * scale;
        let top = (0.5 - self.height as f32 / 2.0) * scale;

        // A Julia set looks the same upside down, so work out the first half
        // of the pixels and mirror them into the second
        let last = self.pixels.len().saturating_sub(1);
        for i in (0..self.pixels.len().div_ceil(2)).step_by(LANES) {
            let (column, row) = (i % self.width, i / self.width);
            let (x, y) = if column + LANES <= self.width {
                (
                    each(|lane| left + (column + lane) as f32 * scale),
                    [top + row as f32 * scale; LANES],
                )
            } else {
                (
                    each(|lane| left + ((i + lane) % self.width) as f32 * scale),
                    each(|lane| top + ((i + lane) / self.width) as f32 * scale),
                )
            };
            for (lane, time) in escape_times(x, y, c).into_iter().enumerate() {
                // The last group can run past the middle, or off the end of a
                // tiny picture
                if i + lane <= last {
                    let shade = time.map_or(BLACK, |iterations| self.palette.shade(iterations));
                    self.pixels[i + lane] = shade;
                    self.pixels[last - i - lane] = shade;
                }
            }
        }
    }
}

/// How many iterations each point takes to escape, or None if it stays. The
/// answers have a fractional part, which is what makes the colour smooth.
///
/// Every step does the same thing to all the points, with no branches, so that
/// the compiler can turn it into instructions that handle them all at once.
fn escape_times(mut real: Lanes, mut imaginary: Lanes, c: (f32, f32)) -> [Option<f32>; LANES] {
    let mut distance2 = [0.0; LANES];
    let mut iterations = [0.0; LANES];
    // A point that comes back to where it was will never escape, so there is no
    // need to keep going. Remember a place, and move it on now and then.
    let mut remembered = (real, imaginary);
    let mut move_on_at = 8;

    for iteration in 0..MAX_ITERATIONS {
        let real2 = each(|i| real[i] * real[i]);
        let imaginary2 = each(|i| imaginary[i] * imaginary[i]);
        distance2 = each(|i| real2[i] + imaginary2[i]);
        // Points that have escaped wait where they are for the others
        let going = each(|i| if distance2[i] > ESCAPE { 0.0 } else { 1.0 });
        let next_real = each(|i| real2[i] - imaginary2[i] + c.0);
        let next_imaginary = each(|i| 2.0 * real[i] * imaginary[i] + c.1);
        real = each(|i| if going[i] > 0.0 { next_real[i] } else { real[i] });
        imaginary = each(|i| if going[i] > 0.0 { next_imaginary[i] } else { imaginary[i] });
        iterations = each(|i| iterations[i] + going[i]);

        let moved = each(|i| {
            going[i] * ((real[i] - remembered.0[i]).abs() + (imaginary[i] - remembered.1[i]).abs())
        });
        if moved[0] + moved[1] + moved[2] + moved[3] < SAME_PLACE {
            break;
        }
        if iteration == move_on_at {
            remembered = (real, imaginary);
            move_on_at *= 2;
        }
    }

    array::from_fn(|i| {
        (distance2[i] > ESCAPE).then(|| {
            let overshoot = quick_log2(distance2[i]) / quick_log2(ESCAPE);
            iterations[i] - quick_log2(overshoot)
        })
    })
}

#[inline(always)]
fn each(work: impl Fn(usize) -> f32) -> Lanes {
    [work(0), work(1), work(2), work(3)]
}

/// Within 0.01 of the true value for positive numbers, with no steps, and much
/// faster than the exact version. A float already stores the whole part.
fn quick_log2(x: f32) -> f32 {
    let bits = x.to_bits();
    let whole = (bits >> 23) as f32 - 127.0;
    let fraction = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000) - 1.0;
    whole + fraction * (1.3465 - 0.3465 * fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escape_time((x, y): (f32, f32), c: (f32, f32)) -> Option<f32> {
        escape_times([x; LANES], [y; LANES], c)[0]
    }

    #[test]
    fn points_do_not_affect_each_other() {
        // One that stays, and three that escape at different times
        let (x, y, c) = ([0.0, 1.2, 3.0, 1.01], [0.0, 0.3, 0.0, 0.0], (0.0, 0.0));
        let together = escape_times(x, y, c);
        for i in 0..LANES {
            assert_eq!(together[i], escape_time((x[i], y[i]), c));
        }
        assert_eq!(together[0], None);
        assert!(together[1..].iter().all(Option::is_some));
    }

    #[test]
    fn origin_stays_when_c_is_zero() {
        assert_eq!(escape_time((0.0, 0.0), (0.0, 0.0)), None);
        assert_eq!(escape_time((0.9, 0.0), (0.0, 0.0)), None);
        assert!(escape_time((1.1, 0.0), (0.0, 0.0)).is_some());
    }

    #[test]
    fn quick_log2_is_close() {
        for i in 1..100_000 {
            let x = i as f32 * 0.01;
            assert!((quick_log2(x) - x.log2()).abs() < 0.01, "{x}");
        }
    }

    #[test]
    fn giving_up_early_never_hides_an_escape() {
        for step in 0..60 {
            let angle = step as f32 / 60.0 * std::f32::consts::TAU;
            let c = (0.7885 * angle.sin(), 0.7885 * angle.cos());
            for i in 0..10_000 {
                let start = ((i % 100) as f32 * 0.03 - 1.5, (i / 100) as f32 * 0.03 - 1.5);
                let (mut x, mut y) = start;
                let escapes = (0..MAX_ITERATIONS).any(|_| {
                    let escaped = x * x + y * y > ESCAPE;
                    (x, y) = (x * x - y * y + c.0, 2.0 * x * y + c.1);
                    escaped
                });
                assert_eq!(escape_time(start, c).is_some(), escapes, "{start:?} {c:?}");
            }
        }
    }

    #[test]
    fn escape_time_is_smooth() {
        // Walking outwards, the count should fall steadily with no steps
        let times: Vec<f32> = (0..2000)
            .map(|i| escape_time((1.2 + i as f32 * 0.001, 0.0), (0.0, 0.0)).unwrap())
            .collect();
        for pair in times.windows(2) {
            assert!(pair[1] < pair[0] && pair[0] - pair[1] < 0.01, "{pair:?}");
        }
    }

    #[test]
    fn mirrored_half_matches_working_it_out() {
        for (width, height) in [(40, 30), (31, 47), (1, 1)] {
            let mut renderer = Renderer::new(width, height);
            renderer.render(12_345.0);
            let (sin, cos) = (12_345.0_f64 / 5000.0).sin_cos();
            let c = (0.7885 * sin as f32, 0.7885 * cos as f32);
            let scale = VIEW / width.min(height) as f32;
            for i in 0..width * height {
                let x = ((i % width) as f32 + 0.5 - width as f32 / 2.0) * scale;
                let y = ((i / width) as f32 + 0.5 - height as f32 / 2.0) * scale;
                let expected = escape_time((x, y), c)
                    .map_or(BLACK, |iterations| renderer.palette.shade(iterations));
                let [a, b] = [renderer.pixels[i], expected].map(u32::to_le_bytes);
                for channel in 0..4 {
                    assert!(a[channel].abs_diff(b[channel]) <= 6, "pixel {i}");
                }
            }
        }
    }
}
