use std::fmt;
use std::str::FromStr;

use crate::math::{atan2, cbrt, hypot, pow, rem_euclid, sin_cos, to_degrees, to_radians};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Oklch {
    pub(crate) l: f64,
    pub(crate) c: f64,
    pub(crate) h: f64,
}

impl Oklch {
    pub(crate) const fn new(l: f64, c: f64, h: f64) -> Self {
        Self { l, c, h }
    }

    fn to_linear(self) -> [f64; 3] {
        let (sin, cos) = sin_cos(to_radians(self.h));
        let a = self.c * cos;
        let b = self.c * sin;
        let l_ = self.l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
        let m_ = self.l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
        let s_ = self.l - 0.089_484_177_5 * a - 1.291_485_548 * b;
        let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
        [
            4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3,
            -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3,
            -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701 * s3,
        ]
    }

    fn resolve(self) -> [f64; 3] {
        let in_gamut = |rgb: &[f64; 3]| rgb.iter().all(|v| (-1e-4..=1.0 + 1e-4).contains(v));
        let mut rgb = self.to_linear();
        if !in_gamut(&rgb) {
            let (mut low, mut high) = (0.0, self.c);
            for _ in 0..14 {
                let mid = (low + high) / 2.0;
                if in_gamut(&Oklch { c: mid, ..self }.to_linear()) {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            rgb = Oklch { c: low, ..self }.to_linear();
        }
        rgb.map(|v| v.clamp(0.0, 1.0))
    }

    pub(crate) fn luminance(self) -> f64 {
        let [r, g, b] = self.resolve();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    pub(crate) fn hex(self) -> String {
        let [r, g, b] = self.resolve().map(encode);
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    pub(crate) fn with_l(self, l: f64) -> Self {
        Self {
            l: l.clamp(0.0, 1.0),
            ..self
        }
    }

    pub(crate) fn mix(self, other: Oklch, t: f64) -> Self {
        let (ax, ay) = polar_to_ab(self);
        let (bx, by) = polar_to_ab(other);
        let x = ax + (bx - ax) * t;
        let y = ay + (by - ay) * t;
        Self {
            l: self.l + (other.l - self.l) * t,
            c: hypot(x, y),
            h: rem_euclid(to_degrees(atan2(y, x)), 360.0),
        }
    }
}

fn polar_to_ab(color: Oklch) -> (f64, f64) {
    let (sin, cos) = sin_cos(to_radians(color.h));
    (color.c * cos, color.c * sin)
}

fn encode(linear: f64) -> u8 {
    let s = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * pow(linear, 1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn decode(channel: u8) -> f64 {
    let s = f64::from(channel) / 255.0;
    if s <= 0.040_45 {
        s / 12.92
    } else {
        pow((s + 0.055) / 1.055, 2.4)
    }
}

pub(crate) fn contrast(a: Oklch, b: Oklch) -> f64 {
    let (x, y) = (a.luminance(), b.luminance());
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

pub(crate) fn min_contrast(fg: Oklch, surfaces: &[Oklch]) -> f64 {
    surfaces
        .iter()
        .map(|surface| contrast(fg, *surface))
        .fold(f64::INFINITY, f64::min)
}

pub(crate) fn ensure_contrast(fg: Oklch, surfaces: &[Oklch], min: f64) -> Oklch {
    if surfaces.is_empty() || min_contrast(fg, surfaces) >= min {
        return fg;
    }
    let average = surfaces.iter().map(|s| s.l).sum::<f64>() / surfaces.len() as f64;
    let lean = if fg.l >= average { 1.0 } else { -1.0 };
    for direction in [lean, -lean] {
        let mut probe = fg;
        for _ in 0..60 {
            probe = probe.with_l(probe.l + direction * 0.01);
            if min_contrast(probe, surfaces) >= min {
                return probe;
            }
            if probe.l <= 0.0 || probe.l >= 1.0 {
                break;
            }
        }
    }
    let black = Oklch::new(0.0, 0.0, fg.h);
    let white = Oklch::new(1.0, 0.0, fg.h);
    if min_contrast(black, surfaces) >= min_contrast(white, surfaces) {
        black
    } else {
        white
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let digits = hex.strip_prefix('#').unwrap_or(hex);
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let expanded: String = match digits.len() {
            3 => digits.chars().flat_map(|c| [c, c]).collect(),
            6 => digits.to_string(),
            _ => return None,
        };
        let value = u32::from_str_radix(&expanded, 16).ok()?;
        Some(Self::rgb(
            (value >> 16) as u8,
            (value >> 8) as u8,
            value as u8,
        ))
    }

    pub fn to_hex(self) -> String {
        self.to_string()
    }

    pub(crate) fn to_oklch(self) -> Oklch {
        let (r, g, b) = (decode(self.r), decode(self.g), decode(self.b));
        let l = cbrt(0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b);
        let m = cbrt(0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b);
        let s = cbrt(0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b);
        let a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
        let bb = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;
        Oklch {
            l: 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
            c: hypot(a, bb),
            h: rem_euclid(to_degrees(atan2(bb, a)), 360.0),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseColorError(pub String);

impl fmt::Display for ParseColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid color `{}`: expected #rgb or #rrggbb", self.0)
    }
}

impl std::error::Error for ParseColorError {}

impl FromStr for Color {
    type Err = ParseColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_hex(s).ok_or_else(|| ParseColorError(s.to_string()))
    }
}
