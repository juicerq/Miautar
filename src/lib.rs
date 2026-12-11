mod color;
mod expression;
mod figure;
mod geometry;
mod hash;
mod math;
mod miautar;
mod options;
mod palette;
mod pixel;
#[cfg(feature = "png")]
mod png;
mod render;
mod silhouette;
mod traits;

pub use color::{Color, ParseColorError};
pub use expression::{Expression, UnknownExpression};
pub use hash::normalize_name;
pub use miautar::{Config, Miautar};
pub use options::{Background, Options, Style, UnknownBackground, UnknownStyle};
#[cfg(feature = "png")]
pub use png::PngError;
pub use traits::{
    Ears, EyeStyle, Fur, Head, IrisColor, Mouth, Nose, Overrides, Pattern, TRAIT_KEYS, Trait,
    UnknownVariant, named_position, variant_names,
};

pub const GENERATION: u32 = 2;

pub fn svg(name: &str) -> String {
    Miautar::new(name).svg()
}

pub fn render(name: &str, options: &Options) -> String {
    Miautar::new(name).render(options)
}
