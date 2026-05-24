//! Styling, ANSI color, and themes for progress indicators.

pub mod color;
#[path = "style.rs"]
pub mod style_impl;
pub use style_impl as style;
pub mod theme;
