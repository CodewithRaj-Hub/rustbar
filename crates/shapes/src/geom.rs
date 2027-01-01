//! Small rectangle helpers in logical pixels.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }

    /// Shrink on every side by `d` (negative grows).
    pub fn inset(&self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, (self.w - 2.0 * d).max(0.0), (self.h - 2.0 * d).max(0.0))
    }

    /// Move to a new place, same size.
    pub fn at(&self, x: f32, y: f32) -> Rect {
        Rect::new(x, y, self.w, self.h)
    }

    /// Intersection of two rectangles; empty when they do not touch.
    pub fn intersect(&self, other: Rect) -> Rect {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let r = self.right().min(other.right());
        let b = self.bottom().min(other.bottom());
        Rect::new(x, y, (r - x).max(0.0), (b - y).max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_and_contains() {
        let r = Rect::new(10.0, 20.0, 100.0, 40.0);
        assert_eq!((r.right(), r.bottom()), (110.0, 60.0));
        assert!(r.contains(10.0, 20.0));
        assert!(!r.contains(110.0, 20.0), "right edge is outside");
        assert!(!r.contains(10.0, 60.0), "bottom edge is outside");
    }

    #[test]
    fn inset_and_empty() {
        let r = Rect::new(0.0, 0.0, 100.0, 50.0).inset(10.0);
        assert_eq!(r, Rect::new(10.0, 10.0, 80.0, 30.0));
        assert!(Rect::new(0.0, 0.0, 0.0, 5.0).is_empty());
        assert!(Rect::new(0.0, 0.0, 10.0, 10.0).inset(20.0).is_empty());
    }

    #[test]
    fn intersect() {
        let a = Rect::new(0.0, 0.0, 50.0, 50.0);
        let b = Rect::new(30.0, 30.0, 50.0, 50.0);
        assert_eq!(a.intersect(b), Rect::new(30.0, 30.0, 20.0, 20.0));
        assert!(a.intersect(Rect::new(100.0, 100.0, 5.0, 5.0)).is_empty());
    }
}
