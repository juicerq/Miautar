use crate::geometry::n;
use crate::hue::Hue;
use crate::miautar::Miautar;
use crate::options::Expression;
use crate::stance::Scale;

const SMILE: &str = "M-6.2 2.8Q0 -5.6 6.2 2.8";

struct Eye {
    path: String,
    turn: f64,
    stroke: Option<f64>,
}

impl Eye {
    fn new(expression: Expression, small: bool) -> Self {
        let filled = |path| Self {
            path,
            turn: 0.0,
            stroke: None,
        };
        let width = if small { 9.2 } else { 9.0 };
        match expression {
            Expression::Idle => filled(oval(width, 14.0, 0.0)),
            Expression::Thinking => filled(oval(width, 9.6, 2.0)),
            Expression::Listening => filled(oval(12.0, 17.6, -1.0)),
            Expression::Happy => Self {
                path: SMILE.to_string(),
                turn: 0.0,
                stroke: Some(if small { 5.0 } else { 3.8 }),
            },
            Expression::Sad => Self {
                path: "M-3 1H3".to_string(),
                turn: 20.0,
                stroke: Some(if small { 5.6 } else { 5.2 }),
            },
        }
    }

    fn drawn(&self, color: &str, style: &str) -> String {
        let path = &self.path;
        match self.stroke {
            None => format!("<path d=\"{path}\" fill=\"{color}\"{style}/>"),
            Some(width) => format!(
                "<path d=\"{path}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\" stroke-linecap=\"round\"{style}/>",
                n(width)
            ),
        }
    }
}

fn oval(width: f64, height: f64, y: f64) -> String {
    const ROUNDNESS: f64 = 0.575;
    let (a, b) = (width / 2.0, height / 2.0);
    let (top, bottom) = (n(y - b), n(y + b));
    let (high, low) = (n(y - b * ROUNDNESS), n(y + b * ROUNDNESS));
    let (left, right, middle, inner) = (n(-a), n(a), n(y), n(a * ROUNDNESS));
    format!(
        "M{left} {middle}C{left} {high} -{inner} {top} 0 {top}S{right} {high} {right} {middle}S{inner} {bottom} 0 {bottom}S{left} {low} {left} {middle}Z"
    )
}

fn relief(hue: Hue, expression: Expression) -> String {
    if expression == Expression::Sad {
        "#141218".to_string()
    } else {
        hue.relief().hex()
    }
}

pub(crate) fn draw(m: &Miautar, scale: Scale, expression: Expression) -> String {
    const FAR: f64 = 0.92;
    let form = m.shape.form();
    let eye = Eye::new(expression, scale.small);
    let gap = if scale.small { 10.0 } else { 11.5 };
    let mut figure = eye.drawn(&m.hue.ink().hex(), "");
    if !scale.small {
        let below = " opacity=\".5\" transform=\"translate(0 1.3)\"";
        figure = eye.drawn(&relief(m.hue, expression), below) + &figure;
    }
    let sides = [-1.0, 1.0].map(|side| {
        let size = if side == m.side && expression != Expression::Sad {
            FAR
        } else {
            1.0
        };
        format!(
            "<g transform=\"translate({} 0) scale({size}) rotate({})\">{figure}</g>",
            n(side * gap),
            n(side * eye.turn)
        )
    });
    let (x, y) = anchor(m, scale);
    format!(
        "<g transform=\"translate({} {}) scale({})\">{}</g>",
        n(x),
        n(y),
        n(scale.eyes * form.face_scale),
        sides.concat()
    )
}

pub(crate) fn anchor(m: &Miautar, scale: Scale) -> (f64, f64) {
    let face = m.shape.form().face;
    let turned = if scale.small { 0.03 } else { 0.1 };
    (
        (face.x + turned * m.side) * crate::shape::RADIUS,
        (face.y - 0.06) * crate::shape::RADIUS,
    )
}
