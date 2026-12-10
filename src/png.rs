use std::fmt;

#[derive(Debug)]
pub enum PngError {
    Parse(String),
    Size(u32),
    Encode(String),
}

impl fmt::Display for PngError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PngError::Parse(reason) => write!(f, "could not parse the generated SVG: {reason}"),
            PngError::Size(size) => write!(f, "cannot rasterize at {size}px"),
            PngError::Encode(reason) => write!(f, "could not encode PNG: {reason}"),
        }
    }
}

impl std::error::Error for PngError {}

pub(crate) fn rasterize(svg: &str, pixels: u32) -> Result<Vec<u8>, PngError> {
    let tree = resvg::usvg::Tree::from_str(
        svg,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .map_err(|e| PngError::Parse(e.to_string()))?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(pixels, pixels).ok_or(PngError::Size(pixels))?;
    let size = tree.size();
    let transform = resvg::tiny_skia::Transform::from_scale(
        pixels as f32 / size.width(),
        pixels as f32 / size.height(),
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap
        .encode_png()
        .map_err(|e| PngError::Encode(e.to_string()))
}
