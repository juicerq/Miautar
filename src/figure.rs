use crate::expression::{Expression, EyeMode, MouthShape, Pose, Prop};
use crate::geometry::{P, Path, Prim, p};
use crate::math::{PI, hypot, sin_cos};
use crate::miautar::Miautar;
use crate::silhouette::silhouette;
use crate::traits::{EyeStyle, Mouth, Nose, Pattern};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Role {
    Blush,
    Whisker,
    Eye,
    Glint,
    Sclera,
    ScleraRim,
    Pupil,
    Iris(usize),
    IrisRim,
    Slit,
    Highlight,
    EyeArc,
    Heart,
    Nose,
    MouthLine,
    MouthInside,
    Tongue,
    Fang,
    Tear,
    Vein,
    Zz,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Draw {
    Fill,
    Stroke(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Item {
    pub(crate) role: Role,
    pub(crate) prim: Prim,
    pub(crate) draw: Draw,
}

impl Item {
    fn fill(role: Role, prim: Prim) -> Self {
        Self {
            role,
            prim,
            draw: Draw::Fill,
        }
    }

    fn stroke(role: Role, prim: Prim, width: f64) -> Self {
        Self {
            role,
            prim,
            draw: Draw::Stroke(width),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Rig {
    pub(crate) skull: Path,
    pub(crate) ears: [Path; 2],
    pub(crate) pivots: [P; 2],
    pub(crate) inner_pivots: [P; 2],
    pub(crate) skull_outline: Path,
    pub(crate) ear_outlines: [Path; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Figure {
    pub(crate) head: Path,
    pub(crate) rig: Rig,
    pub(crate) markings: Vec<Prim>,
    pub(crate) behind: Vec<Item>,
    pub(crate) eyes: [Vec<Item>; 2],
    pub(crate) lids: [Option<Path>; 2],
    pub(crate) front: Vec<Item>,
    pub(crate) blush: Option<f64>,
    pub(crate) blinkable: bool,
}

const CX: f64 = 50.0;
struct Face {
    top_y: f64,
    widths: Vec<f64>,
    cheek_w: f64,
    chin_y: f64,
    eye_y: f64,
    gap: f64,
    tip: P,
    ear_x: f64,
    pixel: bool,
}

impl Face {
    fn hairline(&self) -> f64 {
        self.top_y + 1.0
    }

    fn width(&self, y: f64) -> f64 {
        let row = (y.max(0.0) as usize).min(self.widths.len() - 2);
        let t = y - row as f64;
        self.widths[row] + (self.widths[row + 1] - self.widths[row]) * t.clamp(0.0, 1.0)
    }

    fn eye_top(&self) -> f64 {
        self.eye_y - 9.0
    }

    fn weight(&self) -> f64 {
        if self.pixel { 1.15 } else { 1.0 }
    }
}

struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn heart(center: P, size: f64) -> Path {
    let at = |x: f64, y: f64| p(center.x + x * size, center.y + y * size);
    Path::new()
        .m(at(0.0, 0.9))
        .c(at(-0.15, 0.75), at(-1.0, 0.25), at(-1.0, -0.25))
        .c(at(-1.0, -0.75), at(-0.45, -0.95), at(0.0, -0.5))
        .c(at(0.45, -0.95), at(1.0, -0.75), at(1.0, -0.25))
        .c(at(1.0, 0.25), at(0.15, 0.75), at(0.0, 0.9))
        .z()
}

fn taper(top: P, bottom: P, width: f64) -> Prim {
    let (dx, dy) = (bottom.y - top.y, -(bottom.x - top.x));
    let length = hypot(dx, dy).max(1e-9);
    let (nx, ny) = (dx / length * width, dy / length * width);
    Prim::Path(Path::polygon(&[
        p(top.x - nx, top.y - ny),
        p(top.x + nx, top.y + ny),
        bottom,
    ]))
}

impl Figure {
    pub(crate) fn build(m: &Miautar, expression: Expression, pixel: bool) -> Self {
        Self::posed(m, expression.pose(), pixel)
    }

    pub(crate) fn posed(m: &Miautar, pose: Pose, pixel: bool) -> Self {
        let shape = silhouette(m);
        let (cheek_w, chin_y, tip) = (shape.cheek_w, shape.chin_y, shape.tip);
        let ear_x = CX - tip.x;
        let rig = Rig {
            skull: shape.skull,
            ears: [shape.ear.clone(), shape.ear.map(P::mirror)],
            pivots: [shape.pivot, shape.pivot.mirror()],
            inner_pivots: [shape.inner_pivot, shape.inner_pivot.mirror()],
            skull_outline: shape.skull_outline,
            ear_outlines: [shape.ear_outline.clone(), shape.ear_outline.map(P::mirror)],
        };
        let head = shape.head;

        let gap = 11.0 + 4.0 * m.eye_gap;
        let markings = markings(
            m,
            &Face {
                top_y: shape.top_y,
                widths: shape.widths,
                cheek_w,
                chin_y,
                eye_y: 50.5 + 3.0 * m.eye_y,
                gap,
                tip,
                ear_x,
                pixel,
            },
        );
        let mut behind = Vec::new();
        if pose.blush.is_some() || m.blush {
            for side in [-1.0, 1.0] {
                behind.push(Item::fill(
                    Role::Blush,
                    Prim::ellipse(p(CX + side * (gap + 7.5), 63.5), 4.2, 2.3, 0.0),
                ));
            }
        }
        if m.whiskers {
            for side in [-1.0, 1.0] {
                for (inner, outer) in [(64.8, 62.2), (67.0, 67.2), (69.2, 72.2)] {
                    let line = Path::polyline(&[
                        p(CX + side * 21.0, inner),
                        p(CX + side * (cheek_w + 5.0), outer),
                    ]);
                    behind.push(Item::stroke(Role::Whisker, Prim::Path(line), 0.7));
                }
            }
        }

        let scale = (0.85 + 0.3 * m.eye_size) * pose.scale;
        let (rx, ry) = (4.6 * scale, 7.0 * scale);
        let eye_y = 50.5 + 3.0 * m.eye_y + pose.dy;
        let lean = if pixel { 0.0 } else { -2.0 + 10.0 * m.eye_lean };
        let (gx, gy) = pose.gaze;
        let mut eyes: [Vec<Item>; 2] = [Vec::new(), Vec::new()];
        let mut lids: [Option<Path>; 2] = [None, None];
        let mut tear_anchor = p(CX - gap, eye_y + ry);
        for (i, side) in [-1.0f64, 1.0].into_iter().enumerate() {
            let center = p(CX + side * gap + gx * 1.4, eye_y + gy);
            let rot = side * lean;
            let items = &mut eyes[i];
            match pose.eyes[i] {
                EyeMode::Open => {
                    let reach = open_eye(items, m, &pose, i, center, rx, ry, rot);
                    if i == 0 {
                        tear_anchor = p(center.x - 1.0, center.y + reach);
                    }
                    if let Some((height, slope)) = pose.lid {
                        let inward = -side;
                        let width = 12.0;
                        let y0 = center.y - reach + 2.0 * reach * height;
                        let left = y0 + slope * (-width) * inward;
                        let right = y0 + slope * width * inward;
                        lids[i] = Some(Path::polygon(&[
                            p(center.x - width, left),
                            p(center.x + width, right),
                            p(center.x + width, center.y + 2.0 * width),
                            p(center.x - width, center.y + 2.0 * width),
                        ]));
                    }
                }
                EyeMode::Happy => {
                    let arc = Path::new()
                        .m(p(center.x - rx * 1.15, center.y + ry * 0.25))
                        .q(
                            p(center.x, center.y - ry * 0.95),
                            p(center.x + rx * 1.15, center.y + ry * 0.25),
                        );
                    items.push(Item::stroke(Role::EyeArc, Prim::Path(arc), 2.4 * scale));
                }
                EyeMode::Heart => {
                    let size = rx * 1.25;
                    items.push(Item::fill(Role::Heart, Prim::Path(heart(center, size))));
                    items.push(Item::fill(
                        Role::Highlight,
                        Prim::circle(p(center.x - 0.45 * size, center.y - 0.4 * size), 0.2 * size),
                    ));
                }
                EyeMode::Spiral => {
                    let max = rx * 1.05;
                    let turns = 3.2 * PI;
                    let points: Vec<P> = (0..=48)
                        .map(|k| {
                            let theta = turns * k as f64 / 48.0;
                            let r = max * theta / turns;
                            let (sin, cos) = sin_cos(theta * side);
                            p(center.x + r * cos, center.y + r * sin)
                        })
                        .collect();
                    items.push(Item::stroke(
                        Role::EyeArc,
                        Prim::Path(Path::polyline(&points)),
                        1.2 * scale,
                    ));
                }
            }
        }

        let mut front = Vec::new();
        nose(&mut front, m.nose);
        let shape = pose.mouth.unwrap_or(match m.mouth {
            Mouth::None => MouthShape::None,
            Mouth::Cat => MouthShape::Cat,
            Mouth::Smile => MouthShape::Smile,
        });
        mouth(&mut front, shape);
        props(&mut front, pose.prop, tear_anchor);

        Figure {
            head,
            rig,
            markings,
            behind,
            eyes,
            lids,
            front,
            blush: pose.blush,
            blinkable: pose.eyes.iter().all(|mode| *mode == EyeMode::Open),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn open_eye(
    items: &mut Vec<Item>,
    m: &Miautar,
    pose: &Pose,
    index: usize,
    center: P,
    rx: f64,
    ry: f64,
    rot: f64,
) -> f64 {
    let glint = |erx: f64, ery: f64| {
        Prim::circle(
            p(center.x - erx * 0.3, center.y - ery * 0.4).rotate(center, rot),
            erx * 0.28,
        )
    };
    let look = |erx: f64, ery: f64| {
        p(
            center.x + pose.gaze.0 * erx * 0.35,
            center.y + ery * 0.1 + pose.gaze.1 * ery * 0.25,
        )
    };
    match m.eyes {
        EyeStyle::Oval => {
            items.push(Item::fill(Role::Eye, Prim::ellipse(center, rx, ry, rot)));
            items.push(Item::fill(Role::Glint, glint(rx, ry)));
            ry
        }
        EyeStyle::Round => {
            let r = ry * 0.74;
            items.push(Item::fill(Role::Eye, Prim::circle(center, r)));
            items.push(Item::fill(Role::Glint, glint(r, r)));
            r
        }
        EyeStyle::Bean => {
            let (erx, ery) = (rx * 0.62, ry * 0.7);
            items.push(Item::fill(Role::Eye, Prim::ellipse(center, erx, ery, rot)));
            ery
        }
        EyeStyle::Pupil => {
            let (erx, ery) = (rx * 1.12, ry * 0.92);
            let sclera = Prim::ellipse(center, erx, ery, rot);
            items.push(Item::fill(Role::Sclera, sclera.clone()));
            items.push(Item::stroke(Role::ScleraRim, sclera, 0.9));
            let pupil_r = rx * 0.72 * pose.pupil;
            let at = look(erx, ery).rotate(center, rot);
            items.push(Item::fill(Role::Pupil, Prim::circle(at, pupil_r)));
            items.push(Item::fill(
                Role::Highlight,
                Prim::circle(
                    p(at.x - pupil_r * 0.35, at.y - pupil_r * 0.4),
                    pupil_r * 0.34,
                ),
            ));
            ery
        }
        EyeStyle::Iris => {
            let (erx, ery) = (rx * 1.15, ry * 0.88);
            let iris = Prim::ellipse(center, erx, ery, rot);
            items.push(Item::fill(Role::Iris(index), iris.clone()));
            let at = look(erx, ery);
            let (w, h) = (erx * 0.36 * pose.pupil, ery * 0.8 * pose.pupil);
            let slit = Path::new()
                .m(p(at.x, at.y - h))
                .q(p(at.x + w, at.y), p(at.x, at.y + h))
                .q(p(at.x - w, at.y), p(at.x, at.y - h))
                .z()
                .map(|q| q.rotate(center, rot));
            items.push(Item::fill(Role::Slit, Prim::Path(slit)));
            items.push(Item::stroke(Role::IrisRim, iris, 0.9));
            items.push(Item::fill(
                Role::Highlight,
                Prim::circle(
                    p(center.x - erx * 0.38, center.y - ery * 0.36).rotate(center, rot),
                    erx * 0.24,
                ),
            ));
            ery
        }
    }
}

fn markings(m: &Miautar, f: &Face) -> Vec<Prim> {
    match m.pattern {
        Pattern::Solid => Vec::new(),
        Pattern::Tabby => tabby(f),
        Pattern::Tiger => tiger(f),
        Pattern::Spots => spots(m, f),
        Pattern::Tuxedo => tuxedo(f),
        Pattern::Blaze => blaze(f),
        Pattern::Patch => patch(m, f),
        Pattern::Points => points(f),
    }
}

fn cheek_stripe(f: &Face, side: f64, y: f64, length: f64, drop: f64, width: f64) -> Prim {
    let edge = f.width(y + drop * 0.5);
    let inner = (edge - length).max(f.gap + 9.0);
    taper(
        p(CX + side * (edge + 1.5), y),
        p(CX + side * inner, y + drop),
        width * f.weight(),
    )
}

fn tabby(f: &Face) -> Vec<Prim> {
    let w = f.weight();
    let (top, reach) = (f.hairline(), f.eye_top() - 3.5);
    let mut prims = vec![taper(p(CX, top), p(CX, reach), 2.0 * w)];
    for side in [-1.0, 1.0] {
        prims.push(taper(
            p(CX + side * 5.5, top + 0.5),
            p(CX + side * 4.2, reach - 1.5),
            1.7 * w,
        ));
        prims.push(taper(
            p(CX + side * 10.5, top + 2.0),
            p(CX + side * 8.5, reach - 4.0),
            1.4 * w,
        ));
        prims.push(cheek_stripe(f, side, f.eye_y + 7.5, 8.0, 4.5, 1.7));
        prims.push(cheek_stripe(f, side, f.eye_y + 13.5, 7.0, 4.0, 1.5));
    }
    prims
}

fn tiger(f: &Face) -> Vec<Prim> {
    let w = f.weight();
    let (top, reach) = (f.hairline(), f.eye_top() - 2.5);
    let mut prims = vec![taper(p(CX, top), p(CX, reach), 2.7 * w)];
    for side in [-1.0, 1.0] {
        prims.push(taper(
            p(CX + side * 6.2, top + 0.5),
            p(CX + side * 5.0, reach - 1.5),
            2.4 * w,
        ));
        prims.push(taper(
            p(CX + side * 12.2, top + 2.5),
            p(CX + side * 10.0, reach - 3.5),
            2.0 * w,
        ));
        prims.push(cheek_stripe(f, side, f.eye_y + 5.0, 12.0, 5.5, 2.9));
        prims.push(cheek_stripe(f, side, f.eye_y + 12.0, 11.0, 5.0, 2.9));
    }
    prims
}

fn spots(m: &Miautar, f: &Face) -> Vec<Prim> {
    let mut rng = Rng(m.digest ^ 0x5107_5107_5107_5107);
    let bold = if f.pixel { 1.0 } else { 0.0 };
    let mut placed: Vec<(P, f64)> = Vec::new();
    let eyes = [p(CX - f.gap, f.eye_y), p(CX + f.gap, f.eye_y)];
    let zones = [
        (
            CX - 12.0,
            CX + 12.0,
            f.hairline() + 3.5,
            f.eye_top() - 1.5,
            4,
            1.5,
        ),
        (
            CX - f.cheek_w + 5.0,
            CX - f.gap - 9.0,
            f.eye_y - 5.0,
            f.eye_y + 17.0,
            3,
            2.1,
        ),
        (
            CX + f.gap + 9.0,
            CX + f.cheek_w - 5.0,
            f.eye_y - 5.0,
            f.eye_y + 17.0,
            3,
            2.1,
        ),
    ];
    for (x0, x1, y0, y1, count, base) in zones {
        let mut remaining = count;
        for _ in 0..80 {
            if remaining == 0 {
                break;
            }
            let r = base + bold + 1.0 * rng.unit();
            let at = p(x0 + (x1 - x0) * rng.unit(), y0 + (y1 - y0) * rng.unit());
            let clear_of_eyes = eyes
                .iter()
                .all(|e| hypot(at.x - e.x, (at.y - e.y) * 0.8) > 9.5 + r);
            let clear_of_muzzle = !(at.y > f.eye_y + 7.0 && (at.x - CX).abs() < 9.5 + r);
            let on_head = (at.x - CX).abs() + r + 1.5 < f.width(at.y);
            let apart = placed
                .iter()
                .all(|(q, qr)| hypot(at.x - q.x, at.y - q.y) > r + qr + 2.2);
            if clear_of_eyes && clear_of_muzzle && on_head && apart {
                placed.push((at, r));
                remaining -= 1;
            }
        }
    }
    placed
        .into_iter()
        .map(|(at, r)| Prim::circle(at, r))
        .collect()
}

fn tuxedo(f: &Face) -> Vec<Prim> {
    let rx = 15.5 * (f.cheek_w / 32.0).clamp(0.85, 1.2);
    vec![
        Prim::ellipse(p(CX, f.chin_y - 14.0), rx, 14.5, 0.0),
        Prim::Path(
            Path::new()
                .m(p(47.6, 57.0))
                .q(p(CX, 54.5), p(52.4, 57.0))
                .l(p(55.5, 67.0))
                .l(p(44.5, 67.0))
                .z(),
        ),
    ]
}

fn blaze(f: &Face) -> Vec<Prim> {
    let (top, y) = (f.hairline() - 1.0, f.eye_y);
    let stripe = Path::new()
        .m(p(CX - 1.8, top))
        .l(p(CX + 1.8, top))
        .c(p(CX + 3.0, y - 10.0), p(CX + 3.2, y), p(CX + 3.3, y + 8.0))
        .c(
            p(CX + 3.4, y + 11.0),
            p(CX + 6.5, y + 13.0),
            p(CX + 7.0, y + 16.0),
        )
        .l(p(CX - 7.0, y + 16.0))
        .c(
            p(CX - 6.5, y + 13.0),
            p(CX - 3.4, y + 11.0),
            p(CX - 3.3, y + 8.0),
        )
        .c(p(CX - 3.2, y), p(CX - 3.0, y - 10.0), p(CX - 1.8, top))
        .z();
    vec![
        Prim::Path(stripe),
        Prim::ellipse(p(CX, 66.5), 9.5, 7.0, 0.0),
        Prim::ellipse(p(CX, f.chin_y - 9.0), 11.5, 8.0, 0.0),
    ]
}

fn patch(m: &Miautar, f: &Face) -> Vec<Prim> {
    let side = m.pattern_side;
    let y = (f.hairline() - 1.0).min(f.eye_top() - 13.0);
    let ry = (f.eye_top() - 3.0 - y).clamp(7.0, 13.0);
    vec![Prim::ellipse(
        p(CX + side * (f.ear_x * 0.5).max(10.0), y),
        18.0,
        ry,
        side * 12.0,
    )]
}

fn points(f: &Face) -> Vec<Prim> {
    let y = (f.tip.y + 9.0).min(f.eye_top() - 15.0);
    [-1.0, 1.0]
        .into_iter()
        .map(|s| Prim::ellipse(p(CX + s * f.ear_x * 0.78, y), 9.5, 11.5, -s * 18.0))
        .collect()
}

fn nose(items: &mut Vec<Item>, style: Nose) {
    match style {
        Nose::Triangle => {
            let shape = Prim::Path(Path::polygon(&[p(47.9, 64.6), p(52.1, 64.6), p(CX, 66.9)]));
            items.push(Item::fill(Role::Nose, shape.clone()));
            items.push(Item::stroke(Role::Nose, shape, 1.3));
        }
        Nose::Heart => items.push(Item::fill(Role::Nose, Prim::Path(heart(p(CX, 65.6), 1.6)))),
        Nose::Round => items.push(Item::fill(
            Role::Nose,
            Prim::ellipse(p(CX, 65.6), 2.1, 1.5, 0.0),
        )),
        Nose::Button => {
            let shape = Prim::Path(Path::polygon(&[p(48.8, 65.0), p(51.2, 65.0), p(CX, 66.3)]));
            items.push(Item::fill(Role::Nose, shape.clone()));
            items.push(Item::stroke(Role::Nose, shape, 0.9));
        }
    }
}

fn mouth(items: &mut Vec<Item>, shape: MouthShape) {
    const W: f64 = 1.1;
    let line = |items: &mut Vec<Item>, path: Path| {
        items.push(Item::stroke(Role::MouthLine, Prim::Path(path), W))
    };
    let philtrum = |items: &mut Vec<Item>, end: f64| {
        items.push(Item::stroke(
            Role::MouthLine,
            Prim::Path(Path::polyline(&[p(CX, 66.9), p(CX, end)])),
            W,
        ));
    };
    let omega = Path::new()
        .m(p(46.0, 68.0))
        .q(p(48.0, 70.6), p(CX, 68.3))
        .q(p(52.0, 70.6), p(54.0, 68.0));
    match shape {
        MouthShape::None => {}
        MouthShape::Cat => {
            philtrum(items, 68.3);
            line(items, omega);
        }
        MouthShape::Smile => {
            philtrum(items, 68.3);
            line(
                items,
                Path::new().m(p(46.2, 68.2)).q(p(CX, 71.6), p(53.8, 68.2)),
            );
        }
        MouthShape::OpenSmile => {
            let open = Path::new()
                .m(p(45.5, 68.3))
                .q(p(CX, 69.3), p(54.5, 68.3))
                .q(p(54.0, 75.0), p(CX, 75.2))
                .q(p(46.0, 75.0), p(45.5, 68.3))
                .z();
            items.push(Item::fill(Role::MouthInside, Prim::Path(open.clone())));
            let tongue = Path::new()
                .m(p(47.4, 73.4))
                .q(p(CX, 71.0), p(52.6, 73.4))
                .q(p(52.0, 75.0), p(CX, 75.1))
                .q(p(48.0, 75.0), p(47.4, 73.4))
                .z();
            items.push(Item::fill(Role::Tongue, Prim::Path(tongue)));
            items.push(Item::stroke(Role::MouthLine, Prim::Path(open), W * 0.8));
        }
        MouthShape::Frown => {
            philtrum(items, 67.8);
            line(
                items,
                Path::new().m(p(46.5, 71.0)).q(p(CX, 67.6), p(53.5, 71.0)),
            );
        }
        MouthShape::O => {
            let o = Prim::ellipse(p(CX, 70.6), 1.9, 2.4, 0.0);
            items.push(Item::fill(Role::MouthInside, o.clone()));
            items.push(Item::stroke(Role::MouthLine, o, 0.9));
        }
        MouthShape::Smirk => {
            philtrum(items, 68.3);
            line(
                items,
                Path::new().m(p(46.5, 69.2)).q(p(50.5, 70.4), p(54.2, 67.4)),
            );
        }
        MouthShape::Hiss => {
            let open = Path::new()
                .m(p(45.6, 68.6))
                .q(p(CX, 67.8), p(54.4, 68.6))
                .q(p(52.5, 73.8), p(CX, 74.4))
                .q(p(47.5, 73.8), p(45.6, 68.6))
                .z();
            items.push(Item::fill(Role::MouthInside, Prim::Path(open.clone())));
            items.push(Item::fill(
                Role::Fang,
                Prim::Path(Path::polygon(&[
                    p(46.9, 68.5),
                    p(48.5, 68.4),
                    p(47.8, 70.8),
                ])),
            ));
            items.push(Item::fill(
                Role::Fang,
                Prim::Path(Path::polygon(&[
                    p(53.1, 68.5),
                    p(51.5, 68.4),
                    p(52.2, 70.8),
                ])),
            ));
            items.push(Item::stroke(Role::MouthLine, Prim::Path(open), W * 0.8));
        }
        MouthShape::Wavy => line(
            items,
            Path::new()
                .m(p(45.5, 69.8))
                .q(p(46.63, 68.4), p(47.75, 69.8))
                .q(p(48.88, 71.2), p(CX, 69.8))
                .q(p(51.13, 68.4), p(52.25, 69.8))
                .q(p(53.38, 71.2), p(54.5, 69.8)),
        ),
        MouthShape::Blep => {
            let tongue = Path::new()
                .m(p(48.6, 68.6))
                .l(p(51.4, 68.6))
                .l(p(51.4, 70.6))
                .q(p(51.4, 72.0), p(CX, 72.0))
                .q(p(48.6, 72.0), p(48.6, 70.6))
                .z();
            items.push(Item::fill(Role::Tongue, Prim::Path(tongue)));
            philtrum(items, 68.3);
            line(items, omega);
        }
    }
}

fn props(items: &mut Vec<Item>, prop: Prop, tear: P) {
    match prop {
        Prop::None => {}
        Prop::Tear => {
            let (x, y) = (tear.x, tear.y + 2.6);
            let drop = Path::new()
                .m(p(x, y - 2.2))
                .q(p(x + 1.6, y + 0.1), p(x + 1.6, y + 1.0))
                .c(
                    p(x + 1.6, y + 2.2),
                    p(x - 1.6, y + 2.2),
                    p(x - 1.6, y + 1.0),
                )
                .q(p(x - 1.6, y + 0.1), p(x, y - 2.2))
                .z();
            items.push(Item::fill(Role::Tear, Prim::Path(drop)));
        }
        Prop::Vein => {
            let (x, y) = (65.5, 35.5);
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let bracket = Path::new()
                    .m(p(x + sx * 3.0, y + sy * 1.0))
                    .q(p(x + sx * 1.0, y + sy * 1.0), p(x + sx * 1.0, y + sy * 3.0));
                items.push(Item::stroke(Role::Vein, Prim::Path(bracket), 1.1));
            }
        }
        Prop::Zz => {
            for (x, y, s, w) in [(53.0, 20.0, 4.5, 1.2), (59.5, 13.0, 3.0, 0.9)] {
                let h = s / 2.0;
                let z = Path::polyline(&[
                    p(x - h, y - h),
                    p(x + h, y - h),
                    p(x - h, y + h),
                    p(x + h, y + h),
                ]);
                items.push(Item::stroke(Role::Zz, Prim::Path(z), w));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::miautar::Config;
    use crate::traits::{Head, Overrides, Trait};

    fn outline(prim: &Prim) -> Vec<P> {
        match prim {
            Prim::Path(path) => path
                .flatten()
                .into_iter()
                .flat_map(|(points, _)| points)
                .collect(),
            Prim::Ellipse { c, rx, ry, rot } => (0..32)
                .map(|k| {
                    let a = std::f64::consts::TAU * k as f64 / 32.0;
                    p(c.x + rx * a.cos(), c.y + ry * a.sin()).rotate(*c, *rot)
                })
                .collect(),
        }
    }

    fn extremes() -> Vec<Miautar> {
        let keys = [
            "ear.height",
            "ear.spread",
            "cheek.width",
            "chin",
            "eye.size",
            "eye.gap",
            "eye.y",
            "eye.lean",
        ];
        let mut out = Vec::new();
        for mask in 0..(1u32 << keys.len()) {
            for (eyes, head) in EyeStyle::variants()
                .into_iter()
                .flat_map(|eyes| Head::variants().into_iter().map(move |head| (eyes, head)))
            {
                let mut overrides = Overrides::new().set(eyes).set(head);
                for (bit, key) in keys.iter().enumerate() {
                    overrides = overrides.pin(*key, if mask & (1 << bit) == 0 { 0.0 } else { 1.0 });
                }
                out.push(Miautar::with_config(
                    "corners",
                    &Config::new().overrides(overrides),
                ));
            }
        }
        out
    }

    #[test]
    fn every_corner_of_the_trait_space_stays_inside_the_frame_and_the_head() {
        for m in extremes() {
            for expression in Expression::ALL {
                for pixel in [false, true] {
                    let figure = Figure::build(&m, expression, pixel);
                    let head = Prim::Path(figure.head.clone());
                    let all = figure
                        .behind
                        .iter()
                        .chain(figure.eyes.iter().flatten())
                        .chain(&figure.front);
                    for point in outline(&head)
                        .into_iter()
                        .chain(all.flat_map(|item| outline(&item.prim)))
                    {
                        assert!(
                            (2.0..=98.0).contains(&point.x) && (2.0..=98.0).contains(&point.y),
                            "{expression:?} put {point:?} near the frame edge of the {:?} head",
                            m.head
                        );
                    }
                    for (i, eye) in figure.eyes.iter().enumerate() {
                        for item in eye {
                            for point in outline(&item.prim) {
                                assert!(
                                    head.contains(point),
                                    "{expression:?} eye {i} leaves the {:?} head at {point:?}",
                                    m.head
                                );
                            }
                        }
                    }
                    let right_of = |items: &Vec<Item>| {
                        items
                            .iter()
                            .flat_map(|i| outline(&i.prim))
                            .map(|q| q.x)
                            .fold(f64::MIN, f64::max)
                    };
                    let left_of = |items: &Vec<Item>| {
                        items
                            .iter()
                            .flat_map(|i| outline(&i.prim))
                            .map(|q| q.x)
                            .fold(f64::MAX, f64::min)
                    };
                    assert!(
                        right_of(&figure.eyes[0]) + 2.0 < left_of(&figure.eyes[1]),
                        "{expression:?} eyes touch"
                    );
                }
            }
        }
    }

    #[test]
    fn the_face_never_reaches_below_the_chin() {
        for m in extremes() {
            for expression in Expression::ALL {
                let figure = Figure::build(&m, expression, false);
                let chin = outline(&Prim::Path(figure.head.clone()))
                    .iter()
                    .map(|q| q.y)
                    .fold(f64::MIN, f64::max);
                for item in figure.front.iter().filter(|i| i.role != Role::Zz) {
                    for point in outline(&item.prim) {
                        assert!(
                            point.y < chin - 8.0,
                            "{expression:?} mouth reaches {point:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn markings_sit_clear_of_the_eyes() {
        for pattern in Pattern::variants() {
            for m in extremes().into_iter().step_by(7) {
                let m = Miautar {
                    pattern,
                    pattern_side: -1.0,
                    ..m
                };
                let figure = Figure::build(&m, Expression::Idle, false);
                for marking in &figure.markings {
                    for item in figure.eyes.iter().flatten() {
                        for point in outline(&item.prim) {
                            if pattern != Pattern::Tuxedo {
                                assert!(
                                    !marking.contains(point),
                                    "{pattern} covers an eye of the {:?} head at {point:?}",
                                    m.head
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn every_pattern_fits_every_silhouette() {
        for pattern in Pattern::variants() {
            for m in extremes().into_iter().step_by(11) {
                let m = Miautar {
                    pattern,
                    pattern_side: 1.0,
                    ..m
                };
                for pixel in [false, true] {
                    let figure = Figure::build(&m, Expression::Idle, pixel);
                    let head = Prim::Path(figure.head.clone());
                    assert_eq!(
                        figure.markings.is_empty(),
                        pattern == Pattern::Solid,
                        "{pattern} drew the wrong number of marks"
                    );
                    for marking in &figure.markings {
                        assert!(
                            outline(marking).into_iter().any(|q| head.contains(q)),
                            "{pattern} falls off the {:?} head",
                            m.head
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn spots_scatter_per_cat_and_never_move_or_touch_the_muzzle() {
        let spotted = |name: &str| {
            let m = Miautar {
                pattern: Pattern::Spots,
                ..Miautar::with_config(name, &Config::default())
            };
            Figure::build(&m, Expression::Idle, false).markings
        };
        assert_eq!(spotted("Ana"), spotted("Ana"));
        assert_ne!(spotted("Ana"), spotted("Lia"));
        for name in ["Ana", "Lia", "Tomás", "Pixel", "Mel", "Revisor"] {
            for spot in spotted(name) {
                for q in outline(&spot) {
                    assert!(
                        !(q.y > 57.0 && (q.x - CX).abs() < 9.0),
                        "{name} has a spot on the muzzle at {q:?}"
                    );
                }
            }
        }
    }
}
