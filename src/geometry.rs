use std::fmt::Write;

use crate::math::{hypot, round, sin_cos, to_radians};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct P {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

pub(crate) const fn p(x: f64, y: f64) -> P {
    P { x, y }
}

impl P {
    pub(crate) fn toward(self, target: P, distance: f64) -> P {
        let (dx, dy) = (target.x - self.x, target.y - self.y);
        let length = hypot(dx, dy).max(1e-9);
        p(
            self.x + dx / length * distance,
            self.y + dy / length * distance,
        )
    }

    pub(crate) fn mirror(self) -> P {
        p(100.0 - self.x, self.y)
    }

    pub(crate) fn rotate(self, center: P, degrees: f64) -> P {
        let (sin, cos) = sin_cos(to_radians(degrees));
        let (dx, dy) = (self.x - center.x, self.y - center.y);
        p(
            center.x + dx * cos - dy * sin,
            center.y + dx * sin + dy * cos,
        )
    }

    pub(crate) fn lerp(self, other: P, t: f64) -> P {
        p(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }
}

pub(crate) fn n(value: f64) -> String {
    let hundredths = round(value * 100.0);
    if hundredths == 0.0 {
        return "0".to_string();
    }
    let magnitude = hundredths.abs() as u64;
    let sign = if hundredths < 0.0 { "-" } else { "" };
    let (whole, cents) = (magnitude / 100, magnitude % 100);
    match (cents, cents % 10) {
        (0, _) => format!("{sign}{whole}"),
        (_, 0) => format!("{sign}{whole}.{}", cents / 10),
        _ => format!("{sign}{whole}.{cents:02}"),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Seg {
    M(P),
    L(P),
    Q(P, P),
    C(P, P, P),
    Z,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Path(pub(crate) Vec<Seg>);

impl Path {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    pub(crate) fn m(mut self, a: P) -> Self {
        self.0.push(Seg::M(a));
        self
    }

    pub(crate) fn l(mut self, a: P) -> Self {
        self.0.push(Seg::L(a));
        self
    }

    pub(crate) fn q(mut self, c: P, a: P) -> Self {
        self.0.push(Seg::Q(c, a));
        self
    }

    pub(crate) fn c(mut self, c1: P, c2: P, a: P) -> Self {
        self.0.push(Seg::C(c1, c2, a));
        self
    }

    pub(crate) fn z(mut self) -> Self {
        self.0.push(Seg::Z);
        self
    }

    pub(crate) fn polygon(points: &[P]) -> Self {
        let mut path = Path::new().m(points[0]);
        for point in &points[1..] {
            path = path.l(*point);
        }
        path.z()
    }

    pub(crate) fn polyline(points: &[P]) -> Self {
        let mut path = Path::new().m(points[0]);
        for point in &points[1..] {
            path = path.l(*point);
        }
        path
    }

    pub(crate) fn map(&self, f: impl Fn(P) -> P) -> Self {
        Path(
            self.0
                .iter()
                .map(|seg| match seg {
                    Seg::M(a) => Seg::M(f(*a)),
                    Seg::L(a) => Seg::L(f(*a)),
                    Seg::Q(c, a) => Seg::Q(f(*c), f(*a)),
                    Seg::C(c1, c2, a) => Seg::C(f(*c1), f(*c2), f(*a)),
                    Seg::Z => Seg::Z,
                })
                .collect(),
        )
    }

    pub(crate) fn d(&self) -> String {
        let mut out = String::new();
        let pt = |a: &P| format!("{} {}", n(a.x), n(a.y));
        for seg in &self.0 {
            match seg {
                Seg::M(a) => write!(out, "M{}", pt(a)),
                Seg::L(a) => write!(out, "L{}", pt(a)),
                Seg::Q(c, a) => write!(out, "Q{} {}", pt(c), pt(a)),
                Seg::C(c1, c2, a) => write!(out, "C{} {} {}", pt(c1), pt(c2), pt(a)),
                Seg::Z => write!(out, "Z"),
            }
            .expect("writing to a String cannot fail");
        }
        out
    }

    pub(crate) fn flatten(&self) -> Vec<(Vec<P>, bool)> {
        const STEPS: usize = 16;
        let mut contours = Vec::new();
        let mut current: Vec<P> = Vec::new();
        let mut start = p(0.0, 0.0);
        let mut cursor = start;
        for seg in &self.0 {
            match seg {
                Seg::M(a) => {
                    if current.len() > 1 {
                        contours.push((std::mem::take(&mut current), false));
                    }
                    current.clear();
                    current.push(*a);
                    start = *a;
                    cursor = *a;
                }
                Seg::L(a) => {
                    current.push(*a);
                    cursor = *a;
                }
                Seg::Q(c, a) => {
                    for i in 1..=STEPS {
                        let t = i as f64 / STEPS as f64;
                        current.push(cursor.lerp(*c, t).lerp(c.lerp(*a, t), t));
                    }
                    cursor = *a;
                }
                Seg::C(c1, c2, a) => {
                    for i in 1..=STEPS {
                        let t = i as f64 / STEPS as f64;
                        let ab = cursor.lerp(*c1, t);
                        let bc = c1.lerp(*c2, t);
                        let cd = c2.lerp(*a, t);
                        current.push(ab.lerp(bc, t).lerp(bc.lerp(cd, t), t));
                    }
                    cursor = *a;
                }
                Seg::Z => {
                    if current.len() > 1 {
                        contours.push((std::mem::take(&mut current), true));
                    }
                    cursor = start;
                }
            }
        }
        if current.len() > 1 {
            contours.push((current, false));
        }
        contours
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Prim {
    Path(Path),
    Ellipse { c: P, rx: f64, ry: f64, rot: f64 },
}

impl Prim {
    pub(crate) fn ellipse(c: P, rx: f64, ry: f64, rot: f64) -> Self {
        Prim::Ellipse { c, rx, ry, rot }
    }

    pub(crate) fn circle(c: P, r: f64) -> Self {
        Prim::Ellipse {
            c,
            rx: r,
            ry: r,
            rot: 0.0,
        }
    }

    pub(crate) fn svg(&self, attrs: &str) -> String {
        match self {
            Prim::Path(path) => format!("<path d=\"{}\"{attrs}/>", path.d()),
            Prim::Ellipse { c, rx, ry, rot } if (rx - ry).abs() < 1e-9 => {
                let _ = rot;
                format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"{attrs}/>",
                    n(c.x),
                    n(c.y),
                    n(*rx)
                )
            }
            Prim::Ellipse { c, rx, ry, rot } => {
                let transform = if rot.abs() < 1e-9 {
                    String::new()
                } else {
                    format!(" transform=\"rotate({} {} {})\"", n(*rot), n(c.x), n(c.y))
                };
                format!(
                    "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"{transform}{attrs}/>",
                    n(c.x),
                    n(c.y),
                    n(*rx),
                    n(*ry)
                )
            }
        }
    }

    pub(crate) fn contains(&self, q: P) -> bool {
        match self {
            Prim::Ellipse { c, rx, ry, rot } => {
                let local = q.rotate(*c, -rot);
                let (dx, dy) = ((local.x - c.x) / rx, (local.y - c.y) / ry);
                dx * dx + dy * dy <= 1.0
            }
            Prim::Path(path) => {
                let mut inside = false;
                for (points, _) in path.flatten() {
                    let count = points.len();
                    for i in 0..count {
                        let a = points[i];
                        let b = points[(i + 1) % count];
                        if (a.y > q.y) != (b.y > q.y)
                            && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x
                        {
                            inside = !inside;
                        }
                    }
                }
                inside
            }
        }
    }

    pub(crate) fn near(&self, q: P, half_width: f64) -> bool {
        let Prim::Path(path) = self else {
            return self.contains(q);
        };
        for (points, closed) in path.flatten() {
            let count = points.len();
            let edges = if closed { count } else { count - 1 };
            for i in 0..edges {
                if segment_distance(q, points[i], points[(i + 1) % count]) <= half_width {
                    return true;
                }
            }
        }
        false
    }
}

fn segment_distance(q: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((q.x - a.x) * dx + (q.y - a.y) * dy) / length).clamp(0.0, 1.0)
    };
    hypot(q.x - (a.x + t * dx), q.y - (a.y + t * dy))
}
