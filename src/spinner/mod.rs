//! Spinner presets and the ergonomic `Spinner` wrapper.

pub mod frames;
#[path = "spinner.rs"]
pub mod spinner_impl;
pub use spinner_impl as spinner;
