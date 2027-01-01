//! Colours, theme tokens, wallpaper palettes and rectangles for Rust Bar.
//! Pure math, no OS calls, no dependencies.

pub mod color;
pub mod geom;
pub mod palette;
pub mod theme;

pub use color::Rgb;
pub use geom::Rect;
pub use theme::{Accent, Mode, Theme};
