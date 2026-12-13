use crate::hash::{Seed, normalize_name};
use crate::hue::Hue;
use crate::options::Options;
use crate::shape::Shape;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub normalize: bool,
    pub shape: Option<Shape>,
    pub hue: Option<Hue>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            normalize: true,
            shape: None,
            hue: None,
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn normalize(mut self, normalize: bool) -> Self {
        self.normalize = normalize;
        self
    }

    pub fn shape(mut self, shape: Shape) -> Self {
        self.shape = Some(shape);
        self
    }

    pub fn hue(mut self, hue: Hue) -> Self {
        self.hue = Some(hue);
        self
    }
}

const SHAPE_KEY: &str = "shape.1927425";
const HUE_KEY: &str = "hue.12809051";
const SIDE_KEY: &str = "side.13";

fn pick<T: Copy>(choices: &[T], at: f64) -> T {
    choices[(at * choices.len() as f64) as usize]
}

#[derive(Debug, Clone, PartialEq)]
pub struct Miautar {
    pub(crate) digest: u64,
    pub(crate) shape: Shape,
    pub(crate) hue: Hue,
    pub(crate) side: f64,
    pub(crate) tilt: f64,
    pub(crate) phase: f64,
    pub(crate) pace: f64,
}

impl Miautar {
    pub fn new(name: &str) -> Self {
        Self::with_config(name, &Config::default())
    }

    pub fn with_config(name: &str, config: &Config) -> Self {
        let seed = if config.normalize {
            Seed::new(&normalize_name(name))
        } else {
            Seed::new(name)
        };
        let shape = config
            .shape
            .unwrap_or_else(|| pick(&Shape::ALL, seed.unit(SHAPE_KEY)));
        let side = pick(&[-1.0, 1.0], seed.unit(SIDE_KEY));
        Self {
            digest: seed.digest(),
            shape,
            hue: config
                .hue
                .unwrap_or_else(|| pick(&Hue::ALL, seed.unit(HUE_KEY))),
            side,
            tilt: -side * shape.form().lean * (4.0 + 7.0 * seed.unit("tilt")),
            phase: seed.unit("phase"),
            pace: 0.88 + 0.26 * seed.unit("pace"),
        }
    }

    pub fn shape(&self) -> Shape {
        self.shape
    }

    pub fn hue(&self) -> Hue {
        self.hue
    }

    pub fn svg(&self) -> String {
        self.render(&Options::default())
    }

    pub fn render(&self, options: &Options) -> String {
        crate::render::svg(self, options)
    }

    pub fn rig(&self, options: &Options) -> String {
        crate::render::rig(self, options)
    }

    pub fn data_uri(&self, options: &Options) -> String {
        let svg = self.render(options);
        let mut out = String::with_capacity(svg.len() + 32);
        out.push_str("data:image/svg+xml,");
        for ch in svg.chars() {
            match ch {
                '%' => out.push_str("%25"),
                '#' => out.push_str("%23"),
                '<' => out.push_str("%3C"),
                '>' => out.push_str("%3E"),
                '"' => out.push('\''),
                '\n' | '\r' => out.push(' '),
                _ => out.push(ch),
            }
        }
        out
    }

    #[cfg(feature = "png")]
    pub fn png(&self, options: &Options, pixels: u32) -> Result<Vec<u8>, crate::png::PngError> {
        let size = options.size.or(Some(pixels));
        let svg = self.render(&Options {
            size,
            ..options.clone()
        });
        crate::png::rasterize(&svg, pixels)
    }
}
