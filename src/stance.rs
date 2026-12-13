use crate::geometry::{P, n, p};
use crate::math::{sin_cos, to_radians};
use crate::miautar::Miautar;
use crate::options::Expression;

const SMALL_BELOW: u32 = 40;
const MEDIUM_BELOW: u32 = 60;
const LARGE_FROM: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Scale {
    pub(crate) small: bool,
    pub(crate) eyes: f64,
    extent: f64,
    pub(crate) foot: f64,
}

impl Scale {
    pub(crate) fn of(size: Option<u32>) -> Self {
        let size = size.unwrap_or(u32::MAX);
        let small = size < SMALL_BELOW;
        Self {
            small,
            eyes: match size {
                ..MEDIUM_BELOW => 1.62,
                MEDIUM_BELOW..LARGE_FROM => 1.3,
                LARGE_FROM.. => 1.2,
            },
            extent: if small { 91.0 } else { 84.0 },
            foot: if small { 96.0 } else { 92.0 },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stance {
    x: f64,
    y: f64,
    stretch: P,
    turn: f64,
}

impl Stance {
    pub(crate) fn new(m: &Miautar, scale: Scale, expression: Expression) -> Self {
        let tilt = if scale.small { m.tilt * 0.7 } else { m.tilt };
        let (turn, stretch, shift) = match (expression, scale.small) {
            (Expression::Idle | Expression::Happy, _) => (tilt, p(1.0, 1.0), p(0.0, 0.0)),
            (Expression::Thinking, _) => (tilt, p(0.78, 0.78), p(0.0, 0.0)),
            (Expression::Listening, false) => (tilt * -0.25, p(0.84, 0.84), p(-5.0, 0.0)),
            (Expression::Listening, true) => (tilt * -0.25, p(0.8, 0.8), p(-9.0, 0.0)),
            (Expression::Sad, false) => (m.side * 5.0, p(1.06, 0.76), p(0.0, 2.0)),
            (Expression::Sad, true) => (m.side * 5.0, p(1.0, 0.8), p(0.0, 0.0)),
        };
        let reach = |turn: f64| {
            let (sin, cos) = sin_cos(to_radians(turn));
            m.shape.form().outline.iter().fold(
                [f64::MAX, f64::MIN, f64::MAX, f64::MIN],
                |[left, right, top, bottom], at| {
                    let x = at.x * cos - at.y * sin;
                    let y = at.x * sin + at.y * cos;
                    [left.min(x), right.max(x), top.min(y), bottom.max(y)]
                },
            )
        };
        let [left, right, top, bottom] = reach(tilt);
        let fit = scale.extent / (right - left).max(bottom - top);
        let foot = if scale.small {
            (100.0 + (bottom - top) * fit) / 2.0
        } else {
            scale.foot
        };
        let stretch = p(stretch.x * fit, stretch.y * fit);
        let [left, right, _, bottom] = reach(turn);
        Self {
            x: shift.x - (left + right) / 2.0 * stretch.x,
            y: foot + shift.y - 50.0 - bottom * stretch.y,
            stretch,
            turn,
        }
    }

    pub(crate) fn svg(self) -> String {
        format!(
            "translate({} {}) scale({:.4} {:.4}) rotate({})",
            n(50.0 + self.x),
            n(50.0 + self.y),
            self.stretch.x,
            self.stretch.y,
            n(self.turn)
        )
    }

    pub(crate) fn css(self) -> String {
        format!(
            "translate({}%,{}%) scale({:.4},{:.4}) rotate({}deg)",
            n(self.x),
            n(self.y),
            self.stretch.x,
            self.stretch.y,
            n(self.turn)
        )
    }
}
