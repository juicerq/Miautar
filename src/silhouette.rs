use crate::geometry::{P, Path, p};
use crate::math::{atan2, hypot, sin_cos, to_degrees, to_radians};
use crate::miautar::Miautar;
use crate::traits::{Ears, Head};

const CX: f64 = 50.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Curve {
    a: P,
    c1: P,
    c2: P,
    b: P,
    line: bool,
}

impl Curve {
    fn line(a: P, b: P) -> Self {
        Self {
            a,
            c1: a.lerp(b, 1.0 / 3.0),
            c2: a.lerp(b, 2.0 / 3.0),
            b,
            line: true,
        }
    }

    fn cubic(a: P, c1: P, c2: P, b: P) -> Self {
        Self {
            a,
            c1,
            c2,
            b,
            line: false,
        }
    }

    fn quad(a: P, c: P, b: P) -> Self {
        Self::cubic(a, a.lerp(c, 2.0 / 3.0), b.lerp(c, 2.0 / 3.0), b)
    }

    fn split(&self, t: f64) -> (Self, Self) {
        let ab = self.a.lerp(self.c1, t);
        let bc = self.c1.lerp(self.c2, t);
        let cd = self.c2.lerp(self.b, t);
        let abc = ab.lerp(bc, t);
        let bcd = bc.lerp(cd, t);
        let mid = abc.lerp(bcd, t);
        (
            Self {
                a: self.a,
                c1: ab,
                c2: abc,
                b: mid,
                line: self.line,
            },
            Self {
                a: mid,
                c1: bcd,
                c2: cd,
                b: self.b,
                line: self.line,
            },
        )
    }

    fn at(&self, t: f64) -> P {
        self.split(t).0.b
    }

    fn tangent(&self, t: f64) -> P {
        let u = 1.0 - t;
        let dx = 3.0
            * (u * u * (self.c1.x - self.a.x)
                + 2.0 * u * t * (self.c2.x - self.c1.x)
                + t * t * (self.b.x - self.c2.x));
        let dy = 3.0
            * (u * u * (self.c1.y - self.a.y)
                + 2.0 * u * t * (self.c2.y - self.c1.y)
                + t * t * (self.b.y - self.c2.y));
        let length = hypot(dx, dy);
        if length < 1e-9 {
            return direction(self.a, self.b);
        }
        p(dx / length, dy / length)
    }

    fn reversed(&self) -> Self {
        Self {
            a: self.b,
            c1: self.c2,
            c2: self.c1,
            b: self.a,
            line: self.line,
        }
    }

    fn mirrored(&self) -> Self {
        Self {
            a: self.a.mirror(),
            c1: self.c1.mirror(),
            c2: self.c2.mirror(),
            b: self.b.mirror(),
            line: self.line,
        }
    }
}

fn direction(from: P, to: P) -> P {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let length = hypot(dx, dy).max(1e-9);
    p(dx / length, dy / length)
}

fn along(from: P, unit: P, distance: f64) -> P {
    p(from.x + unit.x * distance, from.y + unit.y * distance)
}

fn trace(path: Path, curves: &[Curve]) -> Path {
    curves.iter().fold(path, |path, curve| {
        if curve.line {
            path.l(curve.b)
        } else {
            path.c(curve.c1, curve.c2, curve.b)
        }
    })
}

fn mirror_back(curves: &[Curve]) -> Vec<Curve> {
    curves
        .iter()
        .rev()
        .map(|curve| curve.reversed().mirrored())
        .collect()
}

fn closed(left: &[Curve]) -> Path {
    let mut all = left.to_vec();
    all.extend(mirror_back(left));
    trace(Path::new().m(left[0].a), &all).z()
}

#[derive(Clone, Copy)]
struct Corner {
    at: P,
    round: f64,
    k: f64,
}

const fn corner(x: f64, y: f64, round: f64, k: f64) -> Corner {
    Corner {
        at: p(x, y),
        round,
        k,
    }
}

const fn sharp(x: f64, y: f64) -> Corner {
    corner(x, y, 0.0, 0.0)
}

const ELLIPSE: f64 = 0.5523;

struct Plan {
    corners: Vec<Corner>,
    cy: f64,
    ear_at: f64,
    ear_span: f64,
    ear_length: f64,
    ear_lean: f64,
}

fn plan(head: Head) -> Plan {
    let ear = |corners: Vec<Corner>, cy: f64, at: f64, span: f64, length: f64, lean: f64| Plan {
        corners,
        cy,
        ear_at: at,
        ear_span: span,
        ear_length: length,
        ear_lean: lean,
    };
    match head {
        Head::Classic => ear(
            vec![
                sharp(CX, 28.0),
                corner(16.0, 28.0, 1.0, 0.58),
                sharp(16.0, 60.0),
                corner(22.0, 90.0, 1.0, 0.55),
                sharp(CX, 90.0),
            ],
            60.0,
            28.0,
            30.0,
            19.0,
            12.0,
        ),
        Head::Round => ear(
            vec![
                sharp(CX, 22.5),
                corner(14.5, 22.5, 1.0, ELLIPSE),
                sharp(14.5, 58.0),
                corner(14.5, 93.5, 1.0, ELLIPSE),
                sharp(CX, 93.5),
            ],
            58.0,
            25.0,
            25.0,
            18.0,
            8.0,
        ),
        Head::Square => ear(
            vec![
                sharp(CX, 27.0),
                corner(15.0, 27.0, 0.45, 0.62),
                sharp(15.0, 58.0),
                corner(15.0, 91.0, 0.45, 0.62),
                sharp(CX, 91.0),
            ],
            58.0,
            29.0,
            27.0,
            21.0,
            6.0,
        ),
        Head::Wedge => ear(
            vec![
                sharp(CX, 28.0),
                corner(13.0, 28.0, 1.0, 0.6),
                corner(13.0, 50.0, 0.5, 0.55),
                corner(41.0, 95.0, 1.0, 0.5),
                sharp(CX, 95.0),
            ],
            50.0,
            26.0,
            32.0,
            23.0,
            14.0,
        ),
        Head::Loaf => ear(
            vec![
                sharp(CX, 37.0),
                corner(7.0, 37.0, 1.0, 0.6),
                sharp(7.0, 62.0),
                corner(8.0, 90.0, 1.0, 0.58),
                sharp(CX, 90.0),
            ],
            62.0,
            38.0,
            26.0,
            18.0,
            14.0,
        ),
        Head::Egg => ear(
            vec![
                sharp(CX, 21.0),
                corner(21.0, 21.0, 1.0, 0.58),
                sharp(21.0, 57.0),
                corner(24.0, 95.0, 1.0, 0.56),
                sharp(CX, 95.0),
            ],
            57.0,
            20.0,
            26.0,
            18.0,
            6.0,
        ),
        Head::Diamond => ear(
            vec![
                corner(CX, 23.0, 0.3, 0.5),
                corner(9.0, 62.0, 0.55, 0.55),
                corner(CX, 96.0, 0.3, 0.5),
            ],
            60.0,
            30.0,
            26.0,
            20.0,
            10.0,
        ),
        Head::Octagon => ear(
            vec![
                sharp(CX, 24.0),
                corner(30.0, 24.0, 0.35, 0.55),
                corner(15.0, 40.0, 0.35, 0.55),
                corner(15.0, 74.0, 0.35, 0.55),
                corner(30.0, 92.0, 0.35, 0.55),
                sharp(CX, 92.0),
            ],
            58.0,
            30.0,
            22.0,
            18.0,
            6.0,
        ),
        Head::Trapezoid => ear(
            vec![
                sharp(CX, 26.0),
                corner(10.0, 26.0, 0.3, 0.55),
                corner(26.0, 92.0, 0.3, 0.55),
                sharp(CX, 92.0),
            ],
            58.0,
            37.0,
            22.0,
            22.0,
            8.0,
        ),
    }
}

fn rounded(corners: &[Corner]) -> Vec<Curve> {
    let n = corners.len();
    let neighbor = |i: usize, forward: bool| -> Corner {
        match (i, forward) {
            (0, false) => Corner {
                at: corners[1].at.mirror(),
                ..corners[1]
            },
            (i, true) if i == n - 1 => Corner {
                at: corners[n - 2].at.mirror(),
                ..corners[n - 2]
            },
            (i, false) => corners[i - 1],
            (i, true) => corners[i + 1],
        }
    };
    let reach = |i: usize, forward: bool| -> f64 {
        let other = neighbor(i, forward);
        let at = corners[i].at;
        let length = hypot(other.at.x - at.x, other.at.y - at.y);
        let share = if other.round > 0.0 { 0.5 } else { 1.0 };
        corners[i].round * length * share
    };
    let fillets: Vec<(P, P, Option<Curve>)> = (0..n)
        .map(|i| {
            let c = corners[i];
            if c.round <= 0.0 {
                return (c.at, c.at, None);
            }
            let entry = c.at.toward(neighbor(i, false).at, reach(i, false));
            let exit = c.at.toward(neighbor(i, true).at, reach(i, true));
            let curve = Curve::cubic(entry, entry.lerp(c.at, c.k), exit.lerp(c.at, c.k), exit);
            (entry, exit, Some(curve))
        })
        .collect();
    let mut out = Vec::new();
    for i in 0..n {
        let (_, exit, fillet) = fillets[i];
        if let Some(curve) = fillet {
            if i == 0 {
                out.push(curve.split(0.5).1);
            } else if i == n - 1 {
                out.push(curve.split(0.5).0);
            } else {
                out.push(curve);
            }
        }
        if i + 1 < n {
            let to = fillets[i + 1].0;
            if hypot(to.x - exit.x, to.y - exit.y) > 1e-6 {
                out.push(Curve::line(exit, to));
            }
        }
    }
    out
}

fn angle(q: P, cy: f64) -> f64 {
    atan2(CX - q.x, cy - q.y)
}

fn locate(curves: &[Curve], cy: f64, target: f64) -> (usize, f64) {
    for (i, curve) in curves.iter().enumerate() {
        if angle(curve.b, cy) >= target {
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..40 {
                let mid = (lo + hi) / 2.0;
                if angle(curve.at(mid), cy) < target {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return (i, (lo + hi) / 2.0);
        }
    }
    (curves.len() - 1, 1.0)
}

pub(crate) struct Silhouette {
    pub(crate) head: Path,
    pub(crate) skull: Path,
    pub(crate) skull_outline: Path,
    pub(crate) ear: Path,
    pub(crate) ear_outline: Path,
    pub(crate) pivot: P,
    pub(crate) inner_pivot: P,
    pub(crate) tip: P,
    pub(crate) top_y: f64,
    pub(crate) chin_y: f64,
    pub(crate) cheek_w: f64,
    pub(crate) widths: Vec<f64>,
}

pub(crate) fn silhouette(m: &Miautar) -> Silhouette {
    let plan = plan(m.head);
    let widen = 1.0 + 0.1 * (m.cheek_width - 0.5);
    let bottom = plan.corners[plan.corners.len() - 1].at.y;
    let chin = 3.0 * (m.chin - 0.5);
    let corners: Vec<Corner> = plan
        .corners
        .iter()
        .map(|c| {
            let drop = if c.at.y > plan.cy {
                chin * (c.at.y - plan.cy) / (bottom - plan.cy)
            } else {
                0.0
            };
            Corner {
                at: p(CX + (c.at.x - CX) * widen, c.at.y + drop),
                ..*c
            }
        })
        .collect();
    let half = rounded(&corners);
    let cy = plan.cy;
    let at = plan.ear_at + 6.0 * (m.ear_spread - 0.5);
    let (i_in, t_in) = locate(&half, cy, to_radians(at));
    let (i_out, t_out) = locate(&half, cy, to_radians(at + plan.ear_span));
    let base_in = half[i_in].at(t_in);
    let base_out = half[i_out].at(t_out);
    let mid = base_in.lerp(base_out, 0.5);
    let theta = to_radians(0.5 * to_degrees(angle(mid, cy)) + plan.ear_lean);
    let (sin, cos) = sin_cos(theta);
    let length = plan.ear_length + 5.0 * (m.ear_height - 0.5);
    let tip = p(mid.x - sin * length, mid.y - cos * length);
    let radius = match m.ears {
        Ears::Pointy => 2.4,
        Ears::Soft => 6.0,
    };
    let a = tip.toward(base_in, radius);
    let b = tip.toward(base_out, radius);
    let reach_in = 0.35 * hypot(tip.x - base_in.x, tip.y - base_in.y);
    let inner = Curve::cubic(
        base_in,
        along(base_in, half[i_in].tangent(t_in), reach_in * 0.5),
        along(a, direction(tip, base_in), reach_in),
        a,
    );
    let point = Curve::quad(a, tip, b);
    let reach_out = 0.45 * hypot(base_out.x - b.x, base_out.y - b.y);
    let outer = Curve::cubic(
        b,
        along(b, direction(tip, b), reach_out),
        along(base_out, half[i_out].tangent(t_out), -reach_out),
        base_out,
    );

    let mut crown: Vec<Curve> = half[..i_in].to_vec();
    crown.push(half[i_in].split(t_in).0);
    let mut body = vec![half[i_out].split(t_out).1];
    body.extend_from_slice(&half[i_out + 1..]);
    let mut left = crown.clone();
    left.extend_from_slice(&[inner, point, outer]);
    left.extend_from_slice(&body);
    let head = closed(&left);
    let (inner_low, inner_high) = inner.split(0.45);
    let (outer_high, outer_low) = outer.split(0.55);
    let (grip_in, grip_out) = (inner_low.b, outer_high.b);
    let mut raised = crown.clone();
    raised.push(inner_low);
    raised.push(Curve::line(grip_in, grip_out));
    raised.push(outer_low);
    raised.extend_from_slice(&body);
    let skull = closed(&raised);

    let mut around = vec![outer_low];
    around.extend_from_slice(&body);
    let back = mirror_back(&around);
    around.extend(back);
    let mut crest = crown.clone();
    crest.push(inner_low);
    let mut over = mirror_back(&crest);
    over.extend(crest);
    let skull_outline = trace(
        trace(Path::new().m(grip_out), &around).m(grip_in.mirror()),
        &over,
    );

    let center = p(CX, cy);
    let ear_edge = [inner_high, point, outer_high];
    let sink = |grip: P| {
        let (edge, inward) = (direction(tip, grip), direction(grip, center));
        along(
            grip,
            direction(p(0.0, 0.0), p(edge.x + inward.x, edge.y + inward.y)),
            8.0,
        )
    };
    let (sink_in, sink_out) = (sink(grip_in), sink(grip_out));
    let root = grip_in.lerp(grip_out, 0.5).toward(center, 12.0);
    let ear = trace(Path::new().m(grip_in), &ear_edge)
        .l(sink_out)
        .l(root)
        .l(sink_in)
        .z();
    let ear_outline = trace(Path::new().m(grip_in), &ear_edge);
    let foot = grip_out.lerp(grip_in, 0.3);
    let heel = grip_out.lerp(grip_in, 0.85);

    let points: Vec<P> = half
        .iter()
        .flat_map(|curve| (0..32).map(move |k| curve.at(k as f64 / 32.0)))
        .chain([half[half.len() - 1].b])
        .collect();
    let widths: Vec<f64> = (0..=100)
        .map(|row| {
            let y = row as f64;
            points
                .windows(2)
                .filter(|pair| (pair[0].y - y) * (pair[1].y - y) <= 0.0 && pair[0].y != pair[1].y)
                .map(|pair| {
                    let t = (y - pair[0].y) / (pair[1].y - pair[0].y);
                    CX - (pair[0].x + (pair[1].x - pair[0].x) * t)
                })
                .fold(0.0, f64::max)
        })
        .collect();
    let cheek_w = widths[58..=66].iter().copied().fold(0.0, f64::max);

    Silhouette {
        head,
        skull,
        skull_outline,
        ear,
        ear_outline,
        pivot: p(foot.x, foot.y + 2.0),
        inner_pivot: p(heel.x, heel.y + 2.0),
        tip,
        top_y: half[0].a.y,
        chin_y: half[half.len() - 1].b.y,
        cheek_w,
        widths,
    }
}
