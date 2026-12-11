use crate::hash::{Seed, normalize_name};
use crate::options::Options;
use crate::traits::{
    Ears, EyeStyle, Fur, Head, IrisColor, Mouth, Nose, Overrides, Pattern, Reader,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub normalize: bool,
    pub mixed: bool,
    pub hue: Option<f64>,
    pub overrides: Overrides,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            normalize: true,
            mixed: false,
            hue: None,
            overrides: Overrides::new(),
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

    pub fn mixed(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    pub fn hue(mut self, degrees: f64) -> Self {
        self.hue = Some(degrees);
        self
    }

    pub fn overrides(mut self, overrides: Overrides) -> Self {
        self.overrides = overrides;
        self
    }
}

fn signature() -> Overrides {
    Overrides::new()
        .set(Fur::Midnight)
        .set(Pattern::Solid)
        .set(EyeStyle::Oval)
        .set(Mouth::None)
        .flag("whiskers", false)
        .flag("blush", false)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Miautar {
    pub(crate) digest: u64,
    pub(crate) hue: f64,
    pub(crate) fur: Fur,
    pub(crate) pattern: Pattern,
    pub(crate) pattern_side: f64,
    pub(crate) head: Head,
    pub(crate) ears: Ears,
    pub(crate) ear_height: f64,
    pub(crate) ear_spread: f64,
    pub(crate) cheek_width: f64,
    pub(crate) chin: f64,
    pub(crate) head_scale: f64,
    pub(crate) eyes: EyeStyle,
    pub(crate) eye_size: f64,
    pub(crate) eye_gap: f64,
    pub(crate) eye_y: f64,
    pub(crate) eye_lean: f64,
    pub(crate) iris: [IrisColor; 2],
    pub(crate) nose: Nose,
    pub(crate) mouth: Mouth,
    pub(crate) whiskers: bool,
    pub(crate) blush: bool,
    pub(crate) blink_period: f64,
    pub(crate) blink_delay: f64,
}

impl Miautar {
    pub fn new(name: &str) -> Self {
        Self::with_config(name, &Config::default())
    }

    pub fn with_config(name: &str, config: &Config) -> Self {
        let seed_text = if config.normalize {
            normalize_name(name)
        } else {
            name.to_string()
        };
        let seed = Seed::new(&seed_text);
        let overrides = if config.mixed {
            config.overrides.clone()
        } else {
            signature().merged(&config.overrides)
        };
        let t = Reader::new(seed, &overrides);
        let iris: IrisColor = t.pick();
        let odd = t.chance("iris.odd", 0.06);
        let second = match (odd, iris) {
            (false, _) => iris,
            (true, IrisColor::Blue) => IrisColor::Gold,
            (true, _) => IrisColor::Blue,
        };
        Self {
            digest: seed.digest(),
            hue: config.hue.filter(|h| h.is_finite()).map_or_else(
                || t.num("hue", 0.0, 360.0),
                |h| crate::math::rem_euclid(h, 360.0),
            ),
            fur: t.pick(),
            pattern: t.pick(),
            pattern_side: if t.chance("pattern.side", 0.5) {
                -1.0
            } else {
                1.0
            },
            head: t.pick(),
            ears: t.pick(),
            ear_height: t.unit("ear.height"),
            ear_spread: t.unit("ear.spread"),
            cheek_width: t.unit("cheek.width"),
            chin: t.unit("chin"),
            head_scale: t.num("head.scale", 0.95, 1.03),
            eyes: t.pick(),
            eye_size: t.unit("eye.size"),
            eye_gap: t.unit("eye.gap"),
            eye_y: t.unit("eye.y"),
            eye_lean: t.unit("eye.lean"),
            iris: [iris, second],
            nose: t.pick(),
            mouth: t.pick(),
            whiskers: t.chance("whiskers", 0.3),
            blush: t.chance("blush", 0.3),
            blink_period: t.num("blink.period", 3.5, 7.0),
            blink_delay: t.num("blink.delay", 0.0, 4.0),
        }
    }

    pub fn hue(&self) -> f64 {
        self.hue
    }

    pub fn fur(&self) -> Fur {
        self.fur
    }

    pub fn pattern(&self) -> Pattern {
        self.pattern
    }

    pub fn head(&self) -> Head {
        self.head
    }

    pub fn ears(&self) -> Ears {
        self.ears
    }

    pub fn eye_style(&self) -> EyeStyle {
        self.eyes
    }

    pub fn iris(&self) -> [IrisColor; 2] {
        self.iris
    }

    pub fn nose(&self) -> Nose {
        self.nose
    }

    pub fn mouth(&self) -> Mouth {
        self.mouth
    }

    pub fn whiskers(&self) -> bool {
        self.whiskers
    }

    pub fn blush(&self) -> bool {
        self.blush
    }

    pub fn svg(&self) -> String {
        self.render(&Options::default())
    }

    pub fn render(&self, options: &Options) -> String {
        crate::render::render(self, options)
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
        crate::png::rasterize(&self.render(options), pixels)
    }
}
