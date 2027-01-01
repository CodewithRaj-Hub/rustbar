//! Auto-hide model for the bar: whether it should be shown, and how far it
//! has moved out of / into the screen edge. Uses the spring from `motion`.

use crate::config::{Edge, HideMode};
use rustbar_motion::{Spring, CALM};

/// Distance from the screen edge (physical pixels) that counts as "at the edge".
pub const EDGE_GAP: i32 = 2;

/// A rectangle in physical pixels `(left, top, right, bottom)`.
pub type PRect = (i32, i32, i32, i32);

#[derive(Clone, Copy, Debug)]
pub struct Reveal {
    mode: HideMode,
    edge: Edge,
    /// 1 = fully shown, 0 = fully hidden (below/above the edge).
    spring: Spring,
    bar_h: f32,
}

impl Reveal {
    pub fn new(mode: HideMode, edge: Edge, bar_h: f32) -> Self {
        let shown = mode == HideMode::Never;
        let p = if shown { 1.0 } else { 0.0 };
        let mut spring = Spring::with(p, p, CALM.0, CALM.1);
        spring.settle();
        Reveal { mode, edge, spring, bar_h: bar_h.max(1.0) }
    }

    pub fn mode(&self) -> HideMode {
        self.mode
    }

    pub fn edge(&self) -> Edge {
        self.edge
    }

    pub fn set_mode(&mut self, mode: HideMode) {
        self.mode = mode;
    }

    pub fn set_edge(&mut self, edge: Edge) {
        self.edge = edge;
    }

    pub fn set_bar_h(&mut self, bar_h: f32) {
        self.bar_h = bar_h.max(1.0);
    }

    /// How far the bar is out of hiding: 0 (hidden) .. 1 (fully shown).
    pub fn progress(&self) -> f32 {
        self.spring.pos.clamp(0.0, 1.0)
    }

    /// Pixels the bar is still pulled out of the screen (0 when shown).
    pub fn hidden_px(&self) -> i32 {
        ((1.0 - self.progress()) * self.bar_h).round() as i32
    }

    /// True while the bar is coming out, going away, or resting hidden.
    pub fn is_animating(&self) -> bool {
        !self.spring.is_rest()
    }

    /// Should the bar be visible, given the pointer position (None when the
    /// pointer is not known), the bar rectangle and whether a window reaches
    /// the bar strip?
    pub fn wants_visible(&self, pointer: Option<(i32, i32)>, bar: PRect, window_reaches: bool) -> bool {
        let (l, t, r, b) = bar;
        let in_bar = pointer.map_or(false, |(x, y)| x >= l && x < r && y >= t && y < b);
        match self.mode {
            HideMode::Never => true,
            // Hidden only until the pointer reaches the edge, or is on the bar.
            HideMode::Always => {
                in_bar
                    || matches!(self.edge, Edge::Bottom if pointer.map_or(false, |(_, y)| y >= b - EDGE_GAP))
                    || matches!(self.edge, Edge::Top if pointer.map_or(false, |(_, y)| y <= t + EDGE_GAP))
            }
            // Shown only while a window reaches the strip, or the pointer is on it.
            HideMode::Reaching => window_reaches || in_bar,
        }
    }

    /// Move the goal and advance the spring by `dt` seconds.
    /// Returns true when the bar is still moving.
    pub fn update(&mut self, dt: f32, visible: bool) {
        let target = if visible { 1.0 } else { 0.0 };
        self.spring.retarget(target);
        self.spring.step(dt);
        // Rest at the ends so a settled bar is exactly shown or exactly hidden.
        if self.spring.is_rest() {
            self.spring.settle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: PRect = (0, 1022, 1920, 1080);

    fn settle(r: &mut Reveal, visible: bool) -> f32 {
        for _ in 0..600 {
            r.update(1.0 / 60.0, visible);
        }
        r.progress()
    }

    #[test]
    fn never_hides_means_always_shown() {
        let r = Reveal::new(HideMode::Never, Edge::Bottom, 58.0);
        assert!(r.wants_visible(None, BAR, false));
        assert!(r.wants_visible(Some((10, 10)), BAR, false));
        assert!((r.progress() - 1.0).abs() < 0.001);
        assert_eq!(r.hidden_px(), 0);
        // Asking it to hide does nothing in this mode (the caller passes wants_visible).
        assert!(r.wants_visible(Some((960, 1040)), BAR, false));
    }

    #[test]
    fn always_hides_until_the_pointer_reaches_the_edge() {
        let mut r = Reveal::new(HideMode::Always, Edge::Bottom, 58.0);
        assert!(!r.wants_visible(Some((960, 500)), BAR, false));
        assert!(r.wants_visible(Some((960, 1079)), BAR, false), "at the bottom edge");
        assert!(r.wants_visible(Some((960, 1040)), BAR, false), "on the bar itself");
        assert!(!r.wants_visible(None, BAR, true), "a reaching window does not show an always bar");
        let p = settle(&mut r, false);
        assert!(p < 0.001, "hidden at rest");
        assert_eq!(r.hidden_px(), 58);
        let p = settle(&mut r, true);
        assert!(p > 0.999, "shown after the pointer arrives");
        assert_eq!(r.hidden_px(), 0);
    }

    #[test]
    fn top_edge_uses_the_top_gap() {
        let r = Reveal::new(HideMode::Always, Edge::Top, 58.0);
        let top_bar = (0, 0, 1920, 58);
        assert!(r.wants_visible(Some((500, 0)), top_bar, false));
        assert!(r.wants_visible(Some((500, 1)), top_bar, false));
        assert!(!r.wants_visible(Some((500, 400)), top_bar, false));
    }

    #[test]
    fn reaching_shows_only_when_a_window_reaches() {
        let mut r = Reveal::new(HideMode::Reaching, Edge::Bottom, 58.0);
        assert!(!r.wants_visible(Some((960, 500)), BAR, false));
        assert!(r.wants_visible(Some((960, 500)), BAR, true));
        assert!(r.wants_visible(Some((960, 1040)), BAR, false), "on the bar");
        settle(&mut r, false);
        assert_eq!(r.hidden_px(), 58);
        settle(&mut r, true);
        assert_eq!(r.hidden_px(), 0);
    }

    #[test]
    fn motion_passes_through_middle_values() {
        let mut r = Reveal::new(HideMode::Always, Edge::Bottom, 58.0);
        settle(&mut r, false);
        r.update(1.0 / 60.0, true);
        let p = r.progress();
        assert!(p > 0.0 && p < 1.0, "in motion, got {p}");
        assert!(r.hidden_px() > 0 && r.hidden_px() < 58, "partly hidden");
        assert!(r.is_animating());
    }

    #[test]
    fn settled_bar_reports_exact_ends() {
        let mut r = Reveal::new(HideMode::Always, Edge::Bottom, 58.0);
        settle(&mut r, true);
        assert_eq!(r.progress(), 1.0);
        assert_eq!(r.hidden_px(), 0);
        assert!(!r.is_animating());
        settle(&mut r, false);
        assert_eq!(r.progress(), 0.0);
        assert_eq!(r.hidden_px(), 58);
    }

    #[test]
    fn changing_mode_or_edge_keeps_state() {
        let mut r = Reveal::new(HideMode::Always, Edge::Bottom, 58.0);
        r.set_mode(HideMode::Never);
        r.set_edge(Edge::Top);
        r.set_bar_h(44.0);
        assert_eq!(r.mode(), HideMode::Never);
        assert_eq!(r.edge(), Edge::Top);
        settle(&mut r, false);
        assert_eq!(r.hidden_px(), 44);
    }
}
