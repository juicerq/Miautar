mod color;
mod eyes;
mod geometry;
mod hash;
mod hue;
mod image;
mod math;
mod miautar;
mod options;
#[cfg(feature = "png")]
mod png;
mod relief;
mod render;
mod shape;
mod stance;

pub use color::{Color, ParseColorError};
pub use hash::normalize_name;
pub use hue::{Hue, UnknownHue};
pub use miautar::{Config, Miautar};
pub use options::{Background, Expression, Options, UnknownBackground, UnknownExpression};
#[cfg(feature = "png")]
pub use png::PngError;
pub use shape::{Shape, UnknownShape};

pub const GENERATION: u32 = 3;

pub fn svg(name: &str) -> String {
    Miautar::new(name).svg()
}

pub fn render(name: &str, options: &Options) -> String {
    Miautar::new(name).render(options)
}
