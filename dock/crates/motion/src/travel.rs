// Lưu Ly Desktop 3.4 · modified 2026-12-30. See LUULY.md.
//! Lưu Ly 3.4. Analytic ramps used by both DirectComposition and interruption sampling.
/// Cubic from an initial position to a stationary target. Time is seconds.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    pub start: f32,
    pub end: f32,
    pub duration: f32,
}
impl Ramp {
    pub fn coefficients(self) -> [f32; 4] {
        let d = self.end - self.start;
        let t = self.duration.max(0.001);
        // A short initial push followed by a longer deceleration.
        [self.start, 1.65 * d / t, -0.30 * d / (t * t), -0.35 * d / (t * t * t)]
    }
    pub fn at(self, t: f32) -> f32 {
        if t >= self.duration {
            return self.end;
        }
        if t <= 0. || !t.is_finite() {
            return self.start;
        }
        let [a, b, c, d] = self.coefficients();
        a + t * (b + t * (c + t * d))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interruption_starts_at_the_last_visible_position() {
        for i in 0..=100 {
            let t = i as f32 / 100.;
            let old = Ramp { start: 1800., end: 45., duration: 0.32 };
            let new = Ramp { start: old.at(t), end: 1800., duration: 0.19 };
            assert_eq!(old.at(t), new.at(0.));
            assert_eq!(new.at(0.4), 1800.);
        }
    }
    #[test]
    fn no_overshoot_or_terminal_speed() {
        for time in [0.06, 0.16, 0.29, 0.4] {
            let a = Ramp { start: 0., end: 1., duration: time };
            let [_, b, c, d] = a.coefficients();
            assert!((b + 2. * c * time + 3. * d * time * time).abs() < 0.0001);
            for frame in 1..=120 {
                let t = time * frame as f32 / 120.;
                assert!(a.at(t) + 1e-6 >= a.at(t - time / 120.));
                assert!((0.0..=1.0).contains(&a.at(t)));
            }
        }
    }
}
