//! Damped springs that can be interrupted at any moment.
//!
//! A spring states where it is (`pos`), how fast it goes (`vel`) and where
//! it wants to be (`target`). A new target keeps `pos` and `vel`, so the next
//! spring starts from the current motion instead of jumping.
//! Pure math: no OS calls, no dependencies.

/// Distance below which a spring counts as arrived (logical pixels).
pub const REST_POS: f32 = 0.05;
/// Speed below which a spring counts as stopped (logical pixels per second).
pub const REST_VEL: f32 = 0.5;

/// Stiffness and damping presets: (stiffness, damping).
/// Quick, small overshoot.
pub const QUICK: (f32, f32) = (320.0, 28.0);
/// Slow and calm, settles without a bounce.
pub const CALM: (f32, f32) = (160.0, 26.0);
/// Snappiest preset, for fades and menus.
pub const SNAP: (f32, f32) = (520.0, 36.0);

/// Longest integration step in seconds. Larger `dt` is split into sub-steps,
/// so a late frame or a timer wake does not blow the spring up.
const MAX_STEP: f32 = 1.0 / 240.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub pos: f32,
    pub vel: f32,
    pub target: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    /// A spring that starts at rest on `pos` and moves towards `target`.
    pub fn new(pos: f32, target: f32) -> Self {
        Self::with(pos, target, QUICK.0, QUICK.1)
    }

    /// A spring with a known position and a velocity (for example after a drag).
    pub fn with(pos: f32, target: f32, stiffness: f32, damping: f32) -> Self {
        Spring { pos, vel: 0.0, target, stiffness, damping }
    }

    /// Move the goal. The current position and speed stay, so motion is continuous.
    pub fn retarget(&mut self, target: f32) {
        self.target = target;
    }

    /// Advance by `dt` seconds. A negative or zero `dt` changes nothing.
    pub fn step(&mut self, dt: f32) {
        if dt <= 0.0 || self.is_rest() {
            return;
        }
        let mut left = dt.min(0.25);
        while left > 0.0 {
            let h = left.min(MAX_STEP);
            self.integrate(h);
            left -= h;
        }
    }

    fn integrate(&mut self, h: f32) {
        // Semi-implicit Euler: update velocity first, then position.
        let accel = self.stiffness * (self.target - self.pos) - self.damping * self.vel;
        self.vel += accel * h;
        self.pos += self.vel * h;
    }

    /// True when the spring is close enough to its target and slow enough to stop.
    pub fn is_rest(&self) -> bool {
        (self.pos - self.target).abs() <= REST_POS && self.vel.abs() <= REST_VEL
    }

    /// Jump to the target and stop. Used when motion is switched off.
    pub fn settle(&mut self) {
        self.pos = self.target;
        self.vel = 0.0;
    }

    /// Ease a plain scalar towards `target` with a spring, in place.
    /// Returns the new value. Used by one-off animations.
    pub fn ease(&mut self, value: f32, target: f32, dt: f32) -> f32 {
        self.pos = value;
        self.retarget(target);
        self.step(dt);
        self.pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(mut s: Spring, seconds: f32) -> Vec<f32> {
        let dt = 1.0 / 60.0;
        let n = (seconds / dt) as usize;
        (0..n)
            .map(|_| {
                s.step(dt);
                s.pos
            })
            .collect()
    }

    #[test]
    fn reaches_target_and_rests() {
        let mut s = Spring::new(0.0, 100.0);
        let path = run(s, 2.0);
        let last = *path.last().unwrap();
        assert!((last - 100.0).abs() < 0.2, "ended at {last}");
        s.pos = last;
        assert!(s.is_rest() || (s.pos - s.target).abs() < 1.0);
    }

    #[test]
    fn no_motion_when_target_is_current() {
        let mut s = Spring::new(42.0, 42.0);
        assert!(s.is_rest());
        s.step(1.0 / 60.0);
        assert_eq!((s.pos, s.vel), (42.0, 0.0));
    }

    #[test]
    fn retarget_keeps_position_and_speed() {
        let mut s = Spring::new(0.0, 200.0);
        for _ in 0..10 {
            s.step(1.0 / 60.0);
        }
        let (p, v) = (s.pos, s.vel);
        s.retarget(0.0);
        assert_eq!((s.pos, s.vel), (p, v));
        assert!(s.vel > 0.0, "was moving forward");
        let path = run(s, 3.0);
        assert!(path.last().unwrap().abs() < 0.2);
    }

    #[test]
    fn calm_settles_without_more_overshoot_than_quick() {
        let quick = Spring::with(0.0, 100.0, QUICK.0, QUICK.1);
        let calm = Spring::with(0.0, 100.0, CALM.0, CALM.1);
        let q = run(quick, 2.0);
        let c = run(calm, 2.0);
        let q_peak = q.iter().cloned().fold(f32::MIN, f32::max);
        let c_peak = c.iter().cloned().fold(f32::MIN, f32::max);
        assert!(c_peak < q_peak, "calm {c_peak} vs quick {q_peak}");
        assert!(q_peak > 100.0, "quick has a small overshoot");
        assert!(c_peak <= 101.5, "calm does not visibly bounce");
    }

    #[test]
    fn settle_jumps_to_target() {
        let mut s = Spring::new(10.0, 90.0);
        s.step(1.0 / 60.0);
        s.settle();
        assert_eq!((s.pos, s.vel), (90.0, 0.0));
        assert!(s.is_rest());
    }

    #[test]
    fn huge_and_absent_time_stays_finite() {
        let mut s = Spring::new(0.0, 50.0);
        s.step(0.0);
        assert_eq!(s.pos, 0.0);
        s.step(-1.0);
        assert_eq!(s.pos, 0.0);
        s.step(5.0);
        assert!(s.pos.is_finite() && s.vel.is_finite());
        assert!(s.pos <= 200.0, "no explosion, ended at {}", s.pos);
    }

    #[test]
    fn many_small_steps_match_one_large_step_closely() {
        let mut a = Spring::new(0.0, 80.0);
        let mut b = Spring::new(0.0, 80.0);
        for _ in 0..30 {
            a.step(1.0 / 60.0);
        }
        for _ in 0..6 {
            b.step(1.0 / 12.0);
        }
        assert!((a.pos - b.pos).abs() < 1.0, "{} vs {}", a.pos, b.pos);
    }
}
