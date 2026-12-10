use std::fmt;
use std::str::FromStr;

use crate::color::Color;
use crate::expression::Expression;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Style {
    #[default]
    Glow,
    Sticker,
    Ink,
    Clay,
    Pixel,
}

impl Style {
    pub const ALL: [Style; 5] = [
        Style::Glow,
        Style::Sticker,
        Style::Ink,
        Style::Clay,
        Style::Pixel,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Style::Glow => "glow",
            Style::Sticker => "sticker",
            Style::Ink => "ink",
            Style::Clay => "clay",
            Style::Pixel => "pixel",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Background {
    None,
    #[default]
    Square,
    Rounded,
    Circle,
}

impl Background {
    pub const ALL: [Background; 4] = [
        Background::None,
        Background::Square,
        Background::Rounded,
        Background::Circle,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Background::None => "none",
            Background::Square => "square",
            Background::Rounded => "rounded",
            Background::Circle => "circle",
        }
    }
}

macro_rules! named {
    ($ty:ident, $err:ident, $what:literal) => {
        impl fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }

        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $err(pub String);

        impl fmt::Display for $err {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let names: Vec<_> = $ty::ALL.iter().map(|v| v.name()).collect();
                write!(
                    f,
                    concat!("unknown ", $what, " `{}`, expected one of: {}"),
                    self.0,
                    names.join(", ")
                )
            }
        }

        impl std::error::Error for $err {}

        impl FromStr for $ty {
            type Err = $err;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                $ty::ALL
                    .into_iter()
                    .find(|v| v.name().eq_ignore_ascii_case(s))
                    .ok_or_else(|| $err(s.to_string()))
            }
        }
    };
}

named!(Style, UnknownStyle, "style");
named!(Background, UnknownBackground, "background");

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub size: Option<u32>,
    pub style: Style,
    pub background: Background,
    pub background_color: Option<Color>,
    pub expression: Expression,
    pub title: Option<String>,
    pub animate: bool,
    pub contrast: bool,
    pub id_prefix: Option<String>,
    pub rig: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            size: None,
            style: Style::default(),
            background: Background::default(),
            background_color: None,
            expression: Expression::default(),
            title: None,
            animate: false,
            contrast: true,
            id_prefix: None,
            rig: false,
        }
    }
}

impl Options {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: u32) -> Self {
        self.size = Some(size);
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn background(mut self, background: Background) -> Self {
        self.background = background;
        self
    }

    pub fn background_color(mut self, color: Color) -> Self {
        self.background_color = Some(color);
        self
    }

    pub fn expression(mut self, expression: Expression) -> Self {
        self.expression = expression;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    pub fn contrast(mut self, contrast: bool) -> Self {
        self.contrast = contrast;
        self
    }

    pub fn id_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.id_prefix = Some(prefix.into());
        self
    }

    pub fn rig(mut self, rig: bool) -> Self {
        self.rig = rig;
        self
    }
}
