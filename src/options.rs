use crate::color::Color;

macro_rules! named {
    ($name:ident, $error:ident, $what:literal, { $($variant:ident = $label:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: [$name; [$($label),+].len()] = [$($name::$variant),+];

            pub fn name(self) -> &'static str {
                match self {
                    $($name::$variant => $label),+
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.name())
            }
        }

        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $error(pub String);

        impl std::fmt::Display for $error {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(
                    f,
                    concat!("unknown ", $what, " `{}`, expected one of: {}"),
                    self.0,
                    [$($label),+].join(", ")
                )
            }
        }

        impl std::error::Error for $error {}

        impl std::str::FromStr for $name {
            type Err = $error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                $name::ALL
                    .into_iter()
                    .find(|v| v.name().eq_ignore_ascii_case(s))
                    .ok_or_else(|| $error(s.to_string()))
            }
        }
    };
}
pub(crate) use named;

named!(Background, UnknownBackground, "background", {
    None = "none",
    Square = "square",
    Rounded = "rounded",
    Circle = "circle",
});

named!(Expression, UnknownExpression, "expression", {
    Idle = "idle",
    Thinking = "thinking",
    Listening = "listening",
    Happy = "happy",
    Sad = "sad",
});

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub size: Option<u32>,
    pub background: Background,
    pub background_color: Option<Color>,
    pub expression: Expression,
    pub title: Option<String>,
    pub animate: bool,
    pub id_prefix: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            size: None,
            background: Background::Square,
            background_color: None,
            expression: Expression::Idle,
            title: None,
            animate: false,
            id_prefix: None,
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

    pub fn id_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.id_prefix = Some(prefix.into());
        self
    }
}
