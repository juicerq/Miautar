use std::fmt::Write;

use crate::color::Oklch;
use crate::expression::{Expression, EyeMode, MouthShape, Pose, Prop};
use crate::figure::{Draw, Figure, Item, Role};
use crate::geometry::{P, p};
use crate::miautar::Miautar;
use crate::options::{Background, Options};
use crate::palette::Palette;
use crate::render::{fit, hex, open_svg};

const GRID: usize = 32;

fn paint(pal: &Palette, fig: &Figure, role: Role) -> Option<(Oklch, f64)> {
    let solid = |c: Oklch| Some((c, 1.0));
    match role {
        Role::Whisker
        | Role::Glint
        | Role::Highlight
        | Role::IrisRim
        | Role::ScleraRim
        | Role::Pupil
        | Role::Slit
        | Role::Zz => None,
        Role::Blush => Some((pal.blush, fig.blush.unwrap_or(pal.blush_alpha))),
        Role::Eye | Role::EyeArc => solid(pal.eye[0]),
        Role::Sclera | Role::Iris(_) if pal.light => solid(pal.eye[0]),
        Role::Sclera => solid(pal.sclera[0]),
        Role::Iris(i) => solid(pal.iris[i][0]),
        Role::Fang => solid(pal.fang),
        Role::Heart => solid(pal.heart),
        Role::Nose => solid(pal.nose),
        Role::MouthLine => solid(pal.mouth_line),
        Role::MouthInside => solid(pal.mouth_inside),
        Role::Tongue => solid(pal.tongue),
        Role::Tear => solid(pal.tear),
        Role::Vein => solid(pal.vein),
    }
}

fn hits(item: &Item, q: P, half_cell: f64) -> bool {
    match item.draw {
        Draw::Fill => item.prim.contains(q),
        Draw::Stroke(width) => item.prim.near(q, (width / 2.0).max(half_cell * 0.8)),
    }
}

#[allow(clippy::needless_range_loop)]
fn cells(m: &Miautar, o: &Options, pal: &Palette, fig: &Figure) -> Vec<Vec<Option<Oklch>>> {
    let scale = fit(m, o);
    let (tx, ty) = (50.0 * (1.0 - scale), 54.0 * (1.0 - scale));
    let cell = 100.0 / GRID as f64;
    let half_cell = cell / 2.0 / scale;
    let head = crate::geometry::Prim::Path(fig.head.clone());
    let to_figure = |q: P| p((q.x - tx) / scale, (q.y - ty) / scale);

    let mut inside = vec![[false; GRID]; GRID];
    let mut colors: Vec<Vec<Option<Oklch>>> = vec![vec![None; GRID]; GRID];
    for (row, line) in colors.iter_mut().enumerate() {
        for (col, slot) in line.iter_mut().enumerate() {
            let q = to_figure(p((col as f64 + 0.5) * cell, (row as f64 + 0.5) * cell));
            let mut color = None;
            if head.contains(q) {
                inside[row][col] = true;
                color = Some(pal.fur_flat);
                if let Some(marking) = pal.marking
                    && fig.markings.iter().any(|prim| prim.contains(q))
                {
                    color = Some(marking);
                }
            }
            let mut layer = |item: &Item, clip: Option<&crate::geometry::Path>| {
                if let Some(lid) = clip
                    && !crate::geometry::Prim::Path(lid.clone()).contains(q)
                {
                    return;
                }
                if !hits(item, q, half_cell) {
                    return;
                }
                if let Some((paint, alpha)) = paint(pal, fig, item.role) {
                    color = Some(match color {
                        Some(under) if alpha < 1.0 => under.mix(paint, alpha),
                        _ => paint,
                    });
                }
            };
            for item in &fig.behind {
                layer(item, None);
            }
            for (i, eye) in fig.eyes.iter().enumerate() {
                for item in eye {
                    layer(item, fig.lids[i].as_ref());
                }
            }
            for item in &fig.front {
                layer(item, None);
            }
            *slot = color;
        }
    }

    for row in 0..GRID {
        for col in 0..GRID {
            if inside[row][col] || colors[row][col].is_some() {
                continue;
            }
            let neighbours = [(0i32, 1i32), (0, -1), (1, 0), (-1, 0)];
            let touches = neighbours.iter().any(|(dr, dc)| {
                let (r, c) = (row as i32 + dr, col as i32 + dc);
                (0..GRID as i32).contains(&r)
                    && (0..GRID as i32).contains(&c)
                    && inside[r as usize][c as usize]
            });
            if touches {
                colors[row][col] = Some(pal.ink);
            }
        }
    }

    colors
}

fn frame(o: &Options) -> impl Fn(usize, usize) -> bool + '_ {
    let cell = 100.0 / GRID as f64;
    move |row: usize, col: usize| {
        let (x, y) = ((col as f64 + 0.5) * cell, (row as f64 + 0.5) * cell);
        match o.background {
            Background::Circle => crate::math::hypot(x - 50.0, y - 50.0) <= 50.0,
            Background::Rounded => {
                let (dx, dy) = ((x - 50.0).abs() - 28.0, (y - 50.0).abs() - 28.0);
                dx <= 0.0 || dy <= 0.0 || crate::math::hypot(dx, dy) <= 22.0
            }
            _ => true,
        }
    }
}

fn runs(color_at: impl Fn(usize, usize) -> Option<Oklch>) -> Vec<(String, String)> {
    let mut runs: Vec<(String, String)> = Vec::new();
    for row in 0..GRID {
        let mut col = 0;
        while col < GRID {
            let Some(color) = color_at(row, col) else {
                col += 1;
                continue;
            };
            let key = hex(color);
            let start = col;
            while col < GRID && color_at(row, col).map(hex).as_deref() == Some(key.as_str()) {
                col += 1;
            }
            let entry = match runs.iter().position(|(k, _)| *k == key) {
                Some(index) => &mut runs[index].1,
                None => {
                    runs.push((key.clone(), String::new()));
                    &mut runs.last_mut().expect("just pushed").1
                }
            };
            write!(entry, "M{start} {row}h{}v1h-{}z", col - start, col - start)
                .expect("write to String");
        }
    }
    runs
}

fn backdrop(o: &Options, pal: &Palette) -> Option<Oklch> {
    match o.background {
        Background::None => None,
        _ if pal.bg_custom => Some(pal.bg[0]),
        _ => Some(pal.bg[0].mix(pal.bg[1], 0.5)),
    }
}

fn open(o: &Options) -> String {
    let mut out = open_svg(o, &format!("0 0 {GRID} {GRID}"));
    out.insert_str(
        out.find(" viewBox").expect("svg has a viewBox"),
        " shape-rendering=\"crispEdges\"",
    );
    out
}

pub(crate) fn render(m: &Miautar, o: &Options, pal: &Palette, _id: &str) -> String {
    let colors = cells(m, o, pal, &Figure::build(m, o.expression, true));
    let backdrop = backdrop(o, pal);
    let in_frame = frame(o);
    let mut out = open(o);
    for (color, d) in runs(|row, col| {
        in_frame(row, col)
            .then(|| colors[row][col].or(backdrop))
            .flatten()
    }) {
        write!(out, "<path fill=\"{color}\" d=\"{d}\"/>").expect("write to String");
    }
    out.push_str("</svg>");
    out
}

pub(crate) fn rig(m: &Miautar, o: &Options, pal: &Palette) -> String {
    let idle = Pose::default();
    let sprites = [
        ("idle", idle),
        (
            "blink",
            Pose {
                eyes: [EyeMode::Happy; 2],
                ..idle
            },
        ),
        (
            "talk",
            Pose {
                mouth: Some(MouthShape::O),
                ..idle
            },
        ),
        ("happy", Expression::Happy.pose()),
        ("surprised", Expression::Surprised.pose()),
        (
            "sad",
            Pose {
                prop: Prop::None,
                ..Expression::Sad.pose()
            },
        ),
        (
            "angry",
            Pose {
                prop: Prop::None,
                ..Expression::Angry.pose()
            },
        ),
        (
            "sleeping",
            Pose {
                prop: Prop::None,
                ..Expression::Sleepy.pose()
            },
        ),
        (
            "thinking",
            Pose {
                gaze: (0.8, -0.8),
                lid: Some((0.25, 0.0)),
                mouth: Some(MouthShape::Smirk),
                ..idle
            },
        ),
        ("listening", Pose { scale: 1.1, ..idle }),
    ];
    let backdrop = backdrop(o, pal);
    let in_frame = frame(o);
    let mut out = open(o);
    out.insert_str(
        out.find(" viewBox").expect("svg has a viewBox"),
        " data-miautar=\"rig\"",
    );
    for (color, d) in runs(|row, col| in_frame(row, col).then_some(backdrop).flatten()) {
        write!(out, "<path fill=\"{color}\" d=\"{d}\"/>").expect("write to String");
    }
    out.push_str("<g data-part=\"body\">");
    for (i, (pose, shape)) in sprites.into_iter().enumerate() {
        let colors = cells(m, o, pal, &Figure::posed(m, shape, true));
        let hidden = if i == 0 { "" } else { " display=\"none\"" };
        write!(out, "<g data-part=\"sprite\" data-pose=\"{pose}\"{hidden}>")
            .expect("write to String");
        for (color, d) in runs(|row, col| in_frame(row, col).then(|| colors[row][col]).flatten()) {
            write!(out, "<path fill=\"{color}\" d=\"{d}\"/>").expect("write to String");
        }
        out.push_str("</g>");
    }
    out.push_str("</g></svg>");
    out
}
