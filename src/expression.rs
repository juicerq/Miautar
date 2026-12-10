use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Expression {
    #[default]
    Idle,
    Happy,
    Sad,
    Angry,
    Surprised,
    Wink,
    Sleepy,
    Love,
    Smug,
    Shy,
    Blep,
    Dizzy,
}

impl Expression {
    pub const ALL: [Expression; 12] = [
        Expression::Idle,
        Expression::Happy,
        Expression::Sad,
        Expression::Angry,
        Expression::Surprised,
        Expression::Wink,
        Expression::Sleepy,
        Expression::Love,
        Expression::Smug,
        Expression::Shy,
        Expression::Blep,
        Expression::Dizzy,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Expression::Idle => "idle",
            Expression::Happy => "happy",
            Expression::Sad => "sad",
            Expression::Angry => "angry",
            Expression::Surprised => "surprised",
            Expression::Wink => "wink",
            Expression::Sleepy => "sleepy",
            Expression::Love => "love",
            Expression::Smug => "smug",
            Expression::Shy => "shy",
            Expression::Blep => "blep",
            Expression::Dizzy => "dizzy",
        }
    }

    pub(crate) fn pose(self) -> Pose {
        let idle = Pose::default();
        match self {
            Expression::Idle => idle,
            Expression::Happy => Pose {
                eyes: [EyeMode::Happy; 2],
                mouth: Some(MouthShape::OpenSmile),
                ..idle
            },
            Expression::Sad => Pose {
                scale: 0.92,
                dy: 1.2,
                lid: Some((0.3, -0.5)),
                gaze: (0.0, 0.35),
                mouth: Some(MouthShape::Frown),
                prop: Prop::Tear,
                ..idle
            },
            Expression::Angry => Pose {
                lid: Some((0.4, 0.65)),
                pupil: 0.85,
                mouth: Some(MouthShape::Hiss),
                prop: Prop::Vein,
                ..idle
            },
            Expression::Surprised => Pose {
                scale: 1.12,
                dy: -1.2,
                pupil: 0.7,
                mouth: Some(MouthShape::O),
                ..idle
            },
            Expression::Wink => Pose {
                eyes: [EyeMode::Open, EyeMode::Happy],
                mouth: Some(MouthShape::Blep),
                ..idle
            },
            Expression::Sleepy => Pose {
                lid: Some((0.58, 0.0)),
                gaze: (0.0, 0.4),
                mouth: Some(MouthShape::Cat),
                prop: Prop::Zz,
                ..idle
            },
            Expression::Love => Pose {
                eyes: [EyeMode::Heart; 2],
                blush: Some(0.6),
                mouth: Some(MouthShape::Cat),
                ..idle
            },
            Expression::Smug => Pose {
                lid: Some((0.48, -0.15)),
                gaze: (0.45, 0.0),
                mouth: Some(MouthShape::Smirk),
                ..idle
            },
            Expression::Shy => Pose {
                scale: 0.9,
                dy: 0.8,
                gaze: (-0.4, 0.4),
                blush: Some(0.7),
                mouth: Some(MouthShape::Cat),
                ..idle
            },
            Expression::Blep => Pose {
                mouth: Some(MouthShape::Blep),
                ..idle
            },
            Expression::Dizzy => Pose {
                eyes: [EyeMode::Spiral; 2],
                mouth: Some(MouthShape::Wavy),
                ..idle
            },
        }
    }
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownExpression(pub String);

impl fmt::Display for UnknownExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<_> = Expression::ALL.iter().map(|e| e.name()).collect();
        write!(
            f,
            "unknown expression `{}`, expected one of: {}",
            self.0,
            names.join(", ")
        )
    }
}

impl std::error::Error for UnknownExpression {}

impl FromStr for Expression {
    type Err = UnknownExpression;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Expression::ALL
            .into_iter()
            .find(|e| e.name().eq_ignore_ascii_case(s))
            .ok_or_else(|| UnknownExpression(s.to_string()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EyeMode {
    Open,
    Happy,
    Heart,
    Spiral,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MouthShape {
    None,
    Cat,
    Smile,
    OpenSmile,
    Frown,
    O,
    Smirk,
    Hiss,
    Wavy,
    Blep,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Prop {
    None,
    Tear,
    Vein,
    Zz,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pose {
    pub(crate) eyes: [EyeMode; 2],
    pub(crate) scale: f64,
    pub(crate) dy: f64,
    pub(crate) lid: Option<(f64, f64)>,
    pub(crate) gaze: (f64, f64),
    pub(crate) pupil: f64,
    pub(crate) mouth: Option<MouthShape>,
    pub(crate) blush: Option<f64>,
    pub(crate) prop: Prop,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            eyes: [EyeMode::Open; 2],
            scale: 1.0,
            dy: 0.0,
            lid: None,
            gaze: (0.0, 0.0),
            pupil: 1.0,
            mouth: None,
            blush: None,
            prop: Prop::None,
        }
    }
}
