/// The colour at each number of iterations, as red, green and blue. Gold starts
/// low enough to show in the sparsest shapes, then brightens slowly, so that
/// the densest ones keep their detail.
const STOPS: [(f32, [f32; 3]); 8] = [
    (0.0, [0.0, 0.0, 0.0]),
    (1.0, [2.0, 4.0, 22.0]),
    (4.0, [8.0, 28.0, 110.0]),
    (7.0, [38.0, 92.0, 215.0]),
    (10.5, [130.0, 140.0, 200.0]),
    (15.0, [225.0, 152.0, 58.0]),
    (28.0, [250.0, 200.0, 105.0]),
    (80.0, [255.0, 242.0, 200.0]),
];

const SHADES_PER_ITERATION: f32 = 32.0;

pub const BLACK: u32 = pack([0.0, 0.0, 0.0]);

pub struct Palette {
    shades: Vec<u32>,
}

impl Palette {
    pub fn new() -> Self {
        let (brightest, _) = STOPS[STOPS.len() - 1];
        let shades = (0..=(brightest * SHADES_PER_ITERATION) as usize)
            .map(|i| pack(blend(i as f32 / SHADES_PER_ITERATION)))
            .collect();
        Palette { shades }
    }

    /// Anything past either end gets the colour at that end
    pub fn shade(&self, iterations: f32) -> u32 {
        let index = (iterations * SHADES_PER_ITERATION) as usize;
        self.shades[index.min(self.shades.len() - 1)]
    }
}

fn blend(iterations: f32) -> [f32; 3] {
    let next = STOPS
        .iter()
        .position(|(at, _)| *at >= iterations)
        .unwrap_or(STOPS.len() - 1)
        .max(1);
    let (from, start) = STOPS[next - 1];
    let (to, end) = STOPS[next];
    let mix = (iterations - from) / (to - from);
    [0, 1, 2].map(|i| start[i] + (end[i] - start[i]) * mix)
}

/// Red, green, blue and full opacity, in the byte order that canvas expects
const fn pack([red, green, blue]: [f32; 3]) -> u32 {
    u32::from_le_bytes([red as u8, green as u8, blue as u8, 255])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channels(shade: u32) -> [i32; 3] {
        let [red, green, blue, _] = shade.to_le_bytes();
        [red as i32, green as i32, blue as i32]
    }

    #[test]
    fn never_jumps_between_neighbouring_shades() {
        let palette = Palette::new();
        for pair in palette.shades.windows(2) {
            let (a, b) = (channels(pair[0]), channels(pair[1]));
            for i in 0..3 {
                assert!((a[i] - b[i]).abs() <= 3, "{a:?} to {b:?}");
            }
        }
    }

    #[test]
    fn stays_brightest_past_the_end() {
        let palette = Palette::new();
        assert_eq!(palette.shade(80.0), palette.shade(1000.0));
        assert_eq!(channels(palette.shade(1000.0)), [255, 242, 200]);
    }

    #[test]
    fn starts_black() {
        assert_eq!(Palette::new().shade(-1.0), BLACK);
    }
}
