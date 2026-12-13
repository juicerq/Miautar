use std::sync::OnceLock;

use crate::geometry::{P, p};
use crate::math::{PI, TAU, atan2, exp, hypot, ln, pow, sin_cos, sqrt};
use crate::options::named;

named!(Shape, UnknownShape, "shape", {
    Flower = "flower",
    Square = "square",
    Hexagon = "hexagon",
    Bubble = "bubble",
    Star = "star",
    Triangle = "triangle",
    Clover = "clover",
    Gear = "gear",
    Plus = "plus",
    Arch = "arch",
    Diamond = "diamond",
    Drop = "drop",
});

pub(crate) const RADIUS: f64 = 50.0;

#[derive(Debug)]
pub(crate) struct Form {
    pub(crate) outline: Vec<P>,
    reach: f64,
    pub(crate) face: P,
    pub(crate) face_scale: f64,
    pub(crate) puff: f64,
    pub(crate) lean: f64,
}

impl Form {
    fn new(outline: Vec<P>, face: P, puff: f64) -> Self {
        Self {
            outline,
            reach: 1.0,
            face,
            face_scale: 1.0,
            puff,
            lean: 1.0,
        }
    }
}

impl Shape {
    pub(crate) fn form(self) -> &'static Form {
        static FORMS: [OnceLock<Form>; Shape::ALL.len()] =
            [const { OnceLock::new() }; Shape::ALL.len()];
        FORMS[self as usize].get_or_init(|| self.build())
    }

    fn build(self) -> Form {
        let form = match self {
            Shape::Flower => Form::new(lobes(6, 0.6, 0.4, PI / 2.0, 0.045), p(0.0, -0.04), 3.1),
            Shape::Square => Form {
                reach: 0.92,
                ..Form::new(superellipse(4.6), p(0.0, -0.06), 3.6)
            },
            Shape::Hexagon => Form::new(rounded(&ring(6, |_| 1.0), &[0.34]), p(0.0, -0.06), 3.4),
            Shape::Bubble => Form {
                lean: 0.5,
                ..Form::new(polar(bubble), p(0.07, -0.08), 2.3)
            },
            Shape::Star => {
                let points = ring(10, |i| if i % 2 == 0 { 1.0 } else { 0.58 });
                Form {
                    face_scale: 0.84,
                    ..Form::new(rounded(&points, &[0.3, 0.2]), p(0.0, 0.04), 2.5)
                }
            }
            Shape::Triangle => Form {
                face_scale: 0.92,
                ..Form::new(rounded(&ring(3, |_| 1.0), &[0.62]), p(0.0, 0.16), 2.8)
            },
            Shape::Clover => Form {
                reach: 0.97,
                ..Form::new(lobes(4, 0.5, 0.46, PI / 4.0, 0.05), p(0.0, -0.02), 2.8)
            },
            Shape::Gear => Form::new(lobes(9, 0.8, 0.24, -PI / 2.0, 0.035), p(0.0, -0.05), 3.2),
            Shape::Plus => Form::new(rounded(&PLUS, &[0.34, 0.34, 0.22]), p(0.0, -0.02), 2.8),
            Shape::Arch => Form {
                reach: 0.96,
                ..Form::new(
                    rounded(&ARCH, &[0.34, 0.95, 0.95, 0.34]),
                    p(0.0, -0.16),
                    3.0,
                )
            },
            Shape::Diamond => Form::new(rounded(&ring(4, |_| 1.0), &[0.5]), p(0.0, -0.04), 2.9),
            Shape::Drop => Form {
                face_scale: 0.84,
                ..Form::new(polar(drop), p(0.0, 0.2), 2.4)
            },
        };
        Form {
            outline: fitted(&form.outline, form.reach * RADIUS),
            ..form
        }
    }
}

const ARCH: [P; 4] = [
    p(-0.82, 0.95),
    p(-0.82, -0.95),
    p(0.82, -0.95),
    p(0.82, 0.95),
];
const ARM: f64 = 0.4;
const PLUS: [P; 12] = [
    p(-ARM, -1.0),
    p(ARM, -1.0),
    p(ARM, -ARM),
    p(1.0, -ARM),
    p(1.0, ARM),
    p(ARM, ARM),
    p(ARM, 1.0),
    p(-ARM, 1.0),
    p(-ARM, ARM),
    p(-1.0, ARM),
    p(-1.0, -ARM),
    p(-ARM, -ARM),
];

const STEPS: usize = 240;

fn polar(radius: impl Fn(f64) -> f64) -> Vec<P> {
    (0..STEPS)
        .map(|i| {
            let angle = i as f64 / STEPS as f64 * TAU;
            let (sin, cos) = sin_cos(angle);
            let r = radius(angle);
            p(r * cos, r * sin)
        })
        .collect()
}

fn wrapped(angle: f64) -> f64 {
    let (sin, cos) = sin_cos(angle);
    atan2(sin, cos)
}

fn lobes(count: usize, distance: f64, radius: f64, phase: f64, soft: f64) -> Vec<P> {
    polar(|angle| {
        let mut sum = exp(distance * 0.9 / soft);
        for i in 0..count {
            let (sin, cos) = sin_cos(angle - phase - i as f64 / count as f64 * TAU);
            let inside = radius * radius - distance * sin * distance * sin;
            if inside > 0.0 && cos > 0.0 {
                sum += exp((distance * cos + sqrt(inside)) / soft);
            }
        }
        soft * ln(sum)
    })
}

fn superellipse(power: f64) -> Vec<P> {
    polar(|angle| {
        let (sin, cos) = sin_cos(angle);
        1.0 / pow(pow(cos.abs(), power) + pow(sin.abs(), power), 1.0 / power)
    })
}

fn bubble(angle: f64) -> f64 {
    let a = wrapped(angle - PI * 0.79);
    let t = a / if a > 0.0 { 0.13 } else { 0.24 };
    1.0 + 0.34 * exp(-t * t)
}

fn drop(angle: f64) -> f64 {
    0.86 + 0.5 * exp(-pow((wrapped(angle + PI / 2.0) / 0.62).abs(), 1.55))
}

fn ring(count: usize, radius: impl Fn(usize) -> f64) -> Vec<P> {
    (0..count)
        .map(|i| {
            let (sin, cos) = sin_cos(i as f64 / count as f64 * TAU - PI / 2.0);
            p(radius(i) * cos, radius(i) * sin)
        })
        .collect()
}

fn rounded(corners: &[P], cuts: &[f64]) -> Vec<P> {
    const WEIGHT: f64 = 0.82;
    let count = corners.len();
    let mut points = Vec::with_capacity(count * 17);
    for (i, here) in corners.iter().enumerate() {
        let toward = |other: P| {
            let (dx, dy) = (other.x - here.x, other.y - here.y);
            let length = hypot(dx, dy);
            let step = cuts[i % cuts.len()].min(length / 2.0) / length;
            p(here.x + dx * step, here.y + dy * step)
        };
        let from = toward(corners[(i + count - 1) % count]);
        let to = toward(corners[(i + 1) % count]);
        for k in 0..=16 {
            let t = k as f64 / 16.0;
            let (a, b, c) = ((1.0 - t) * (1.0 - t), 2.0 * WEIGHT * (1.0 - t) * t, t * t);
            let total = a + b + c;
            points.push(p(
                (a * from.x + b * here.x + c * to.x) / total,
                (a * from.y + b * here.y + c * to.y) / total,
            ));
        }
    }
    points
}

fn fitted(points: &[P], reach: f64) -> Vec<P> {
    let span = |axis: fn(&P) -> f64| {
        let low = points.iter().map(axis).fold(f64::INFINITY, f64::min);
        let high = points.iter().map(axis).fold(f64::NEG_INFINITY, f64::max);
        ((low + high) / 2.0, (high - low) / 2.0)
    };
    let ((cx, rx), (cy, ry)) = (span(|p| p.x), span(|p| p.y));
    let scale = reach / rx.max(ry);
    points
        .iter()
        .map(|point| p((point.x - cx) * scale, (point.y - cy) * scale))
        .collect()
}
