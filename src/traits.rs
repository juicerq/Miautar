use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::hash::Seed;

mod sealed {
    pub trait Sealed {}
}

pub trait Trait: sealed::Sealed + Copy + PartialEq + fmt::Debug + 'static {
    const KEY: &'static str;
    const BANDS: &'static [(Self, f64)];
    const NAMES: &'static [&'static str];

    fn position(self) -> f64 {
        let mut lower = 0.0;
        for &(value, upper) in Self::BANDS {
            if value == self {
                return (lower + upper) / 2.0;
            }
            lower = upper;
        }
        0.0
    }

    fn from_position(position: f64) -> Self {
        Self::BANDS
            .iter()
            .find(|(_, upper)| position < *upper)
            .unwrap_or(&Self::BANDS[Self::BANDS.len() - 1])
            .0
    }

    fn variants() -> Vec<Self> {
        Self::BANDS.iter().map(|(value, _)| *value).collect()
    }

    fn name(self) -> &'static str {
        let index = Self::BANDS
            .iter()
            .position(|(value, _)| *value == self)
            .unwrap_or(0);
        Self::NAMES[index]
    }

    fn from_name(name: &str) -> Option<Self> {
        let index = Self::NAMES
            .iter()
            .position(|n| n.eq_ignore_ascii_case(name))?;
        Some(Self::BANDS[index].0)
    }
}

macro_rules! banded {
    ($(#[$meta:meta])* $name:ident, $key:literal, { $($variant:ident = $label:literal : $edge:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl sealed::Sealed for $name {}

        impl Trait for $name {
            const KEY: &'static str = $key;
            const BANDS: &'static [(Self, f64)] = &[$(($name::$variant, $edge)),+];
            const NAMES: &'static [&'static str] = &[$($label),+];
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }

        impl FromStr for $name {
            type Err = UnknownVariant;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::from_name(s).ok_or_else(|| UnknownVariant {
                    key: $key,
                    value: s.to_string(),
                    expected: Self::NAMES,
                })
            }
        }
    };
}

banded!(Fur, "fur", {
    Midnight = "midnight": 0.18,
    Charcoal = "charcoal": 0.27,
    Cocoa = "cocoa": 0.37,
    Ginger = "ginger": 0.55,
    Cream = "cream": 0.68,
    Silver = "silver": 0.79,
    Snow = "snow": 0.89,
    Lilac = "lilac": 1.0,
});

banded!(Pattern, "pattern", {
    Solid = "solid": 0.20,
    Tabby = "tabby": 0.36,
    Tiger = "tiger": 0.48,
    Spots = "spots": 0.60,
    Tuxedo = "tuxedo": 0.72,
    Blaze = "blaze": 0.82,
    Patch = "patch": 0.92,
    Points = "points": 1.0,
});

impl Pattern {
    pub(crate) fn solid_in_ink(self) -> bool {
        matches!(self, Pattern::Tuxedo | Pattern::Blaze)
    }

    pub(crate) fn inked(self) -> bool {
        matches!(self, Pattern::Tabby | Pattern::Tiger | Pattern::Spots)
    }

    pub(crate) fn whitens_muzzle(self) -> bool {
        matches!(self, Pattern::Tuxedo | Pattern::Blaze)
    }
}

banded!(Ears, "ears", {
    Pointy = "pointy": 0.78,
    Soft = "soft": 1.0,
});

banded!(Head, "head", {
    Classic = "classic": 0.11,
    Round = "round": 0.22,
    Square = "square": 0.33,
    Wedge = "wedge": 0.44,
    Loaf = "loaf": 0.55,
    Egg = "egg": 0.66,
    Diamond = "diamond": 0.77,
    Octagon = "octagon": 0.88,
    Trapezoid = "trapezoid": 1.0,
});

banded!(EyeStyle, "eyes", {
    Oval = "oval": 0.40,
    Round = "round": 0.55,
    Pupil = "pupil": 0.72,
    Iris = "iris": 0.90,
    Bean = "bean": 1.0,
});

banded!(IrisColor, "iris", {
    Gold = "gold": 0.35,
    Green = "green": 0.60,
    Amber = "amber": 0.80,
    Blue = "blue": 1.0,
});

banded!(Nose, "nose", {
    Triangle = "triangle": 0.55,
    Heart = "heart": 0.70,
    Round = "round": 0.88,
    Button = "button": 1.0,
});

banded!(Mouth, "mouth", {
    None = "none": 0.55,
    Cat = "cat": 0.85,
    Smile = "smile": 1.0,
});

impl Fur {
    pub fn is_light(self) -> bool {
        matches!(
            self,
            Fur::Ginger | Fur::Cream | Fur::Silver | Fur::Snow | Fur::Lilac
        )
    }
}

impl IrisColor {
    pub(crate) fn hue(self) -> f64 {
        match self {
            IrisColor::Gold => 92.0,
            IrisColor::Green => 140.0,
            IrisColor::Amber => 62.0,
            IrisColor::Blue => 235.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownVariant {
    pub key: &'static str,
    pub value: String,
    pub expected: &'static [&'static str],
}

impl fmt::Display for UnknownVariant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unknown {} `{}`, expected one of: {}",
            self.key,
            self.value,
            self.expected.join(", ")
        )
    }
}

impl std::error::Error for UnknownVariant {}

pub const TRAIT_KEYS: &[&str] = &[
    "hue",
    "fur",
    "pattern",
    "pattern.side",
    "head",
    "ears",
    "ear.height",
    "ear.spread",
    "cheek.width",
    "chin",
    "head.scale",
    "eyes",
    "eye.size",
    "eye.gap",
    "eye.y",
    "eye.lean",
    "iris",
    "iris.odd",
    "nose",
    "mouth",
    "whiskers",
    "blush",
    "blink.period",
    "blink.delay",
];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Overrides(BTreeMap<String, Vec<f64>>);

impl Overrides {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pin(mut self, key: impl Into<String>, position: f64) -> Self {
        self.0.insert(key.into(), vec![position]);
        self
    }

    pub fn narrow(
        mut self,
        key: impl Into<String>,
        positions: impl IntoIterator<Item = f64>,
    ) -> Self {
        self.0.insert(key.into(), positions.into_iter().collect());
        self
    }

    pub fn set<T: Trait>(self, value: T) -> Self {
        self.pin(T::KEY, value.position())
    }

    pub fn any_of<T: Trait>(self, values: impl IntoIterator<Item = T>) -> Self {
        self.narrow(T::KEY, values.into_iter().map(Trait::position))
    }

    pub fn flag(self, key: impl Into<String>, on: bool) -> Self {
        self.pin(key, if on { 0.0 } else { 0.999_999 })
    }

    pub fn parse(self, key: &str, value: &str) -> Result<Self, String> {
        let mut positions = Vec::new();
        for part in value
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            let position = match part.parse::<f64>() {
                Ok(number) if number.is_finite() => number,
                _ => named_position(key, part).ok_or_else(|| {
                    let expected = variant_names(key)
                        .map(|names| names.join(", "))
                        .unwrap_or_else(|| "a number from 0 to 1".to_string());
                    format!("invalid value `{part}` for trait `{key}`, expected {expected}")
                })?,
            };
            positions.push(position);
        }
        Ok(self.narrow(key, positions))
    }

    pub fn positions(&self, key: &str) -> Option<&[f64]> {
        self.0.get(key).map(Vec::as_slice)
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    pub fn unknown_keys(&self) -> Vec<&str> {
        self.keys()
            .filter(|key| !TRAIT_KEYS.contains(key))
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn merged(mut self, over: &Overrides) -> Self {
        for (key, values) in &over.0 {
            self.0.insert(key.clone(), values.clone());
        }
        self
    }
}

pub fn variant_names(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        Fur::KEY => Fur::NAMES,
        Pattern::KEY => Pattern::NAMES,
        Head::KEY => Head::NAMES,
        Ears::KEY => Ears::NAMES,
        EyeStyle::KEY => EyeStyle::NAMES,
        IrisColor::KEY => IrisColor::NAMES,
        Nose::KEY => Nose::NAMES,
        Mouth::KEY => Mouth::NAMES,
        "whiskers" | "blush" | "iris.odd" => &["yes", "no"],
        _ => return None,
    })
}

pub fn named_position(key: &str, name: &str) -> Option<f64> {
    fn of<T: Trait>(name: &str) -> Option<f64> {
        T::from_name(name).map(Trait::position)
    }
    match key {
        Fur::KEY => of::<Fur>(name),
        Pattern::KEY => of::<Pattern>(name),
        Head::KEY => of::<Head>(name),
        Ears::KEY => of::<Ears>(name),
        EyeStyle::KEY => of::<EyeStyle>(name),
        IrisColor::KEY => of::<IrisColor>(name),
        Nose::KEY => of::<Nose>(name),
        Mouth::KEY => of::<Mouth>(name),
        "whiskers" | "blush" | "iris.odd" => match name.to_ascii_lowercase().as_str() {
            "yes" | "on" | "true" => Some(0.0),
            "no" | "off" | "false" => Some(0.999_999),
            _ => None,
        },
        _ => None,
    }
}

fn clamp_position(value: f64) -> f64 {
    if value.is_nan() || value <= 0.0 {
        0.0
    } else if value >= 1.0 {
        0.999_999
    } else {
        value
    }
}

pub(crate) struct Reader<'a> {
    seed: Seed,
    overrides: &'a Overrides,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(seed: Seed, overrides: &'a Overrides) -> Self {
        Self { seed, overrides }
    }

    pub(crate) fn unit(&self, key: &str) -> f64 {
        let hashed = self.seed.unit(key);
        match self.overrides.positions(key) {
            Some(list) if !list.is_empty() => {
                let index = ((hashed * list.len() as f64) as usize).min(list.len() - 1);
                clamp_position(list[index])
            }
            _ => hashed,
        }
    }

    pub(crate) fn num(&self, key: &str, min: f64, max: f64) -> f64 {
        min + self.unit(key) * (max - min)
    }

    pub(crate) fn chance(&self, key: &str, probability: f64) -> bool {
        self.unit(key) < probability
    }

    pub(crate) fn pick<T: Trait>(&self) -> T {
        T::from_position(self.unit(T::KEY))
    }
}
