use std::fmt::Write;

use crate::color::Oklch;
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
pub(crate) fn render(m: &Miautar, o: &Options, pal: &Palette, _id: &str) -> String {
    let fig = Figure::build(m, o.expression, true);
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
                if let Some((paint, alpha)) = paint(pal, &fig, item.role) {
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

    let backdrop = match o.background {
        Background::None => None,
        _ if pal.bg_custom => Some(pal.bg[0]),
        _ => Some(pal.bg[0].mix(pal.bg[1], 0.5)),
    };
    let in_frame = |row: usize, col: usize| {
        let (x, y) = ((col as f64 + 0.5) * cell, (row as f64 + 0.5) * cell);
        match o.background {
            Background::Circle => crate::math::hypot(x - 50.0, y - 50.0) <= 50.0,
            Background::Rounded => {
                let (dx, dy) = ((x - 50.0).abs() - 28.0, (y - 50.0).abs() - 28.0);
                dx <= 0.0 || dy <= 0.0 || crate::math::hypot(dx, dy) <= 22.0
            }
            _ => true,
        }
    };

    let mut runs: Vec<(String, String)> = Vec::new();
    for row in 0..GRID {
        let mut col = 0;
        while col < GRID {
            let color = if in_frame(row, col) {
                colors[row][col].or(backdrop)
            } else {
                None
            };
            let Some(color) = color else {
                col += 1;
                continue;
            };
            let key = hex(color);
            let start = col;
            while col < GRID
                && in_frame(row, col)
                && colors[row][col].or(backdrop).map(hex).as_deref() == Some(key.as_str())
            {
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

    let mut out = open_svg(o, &format!("0 0 {GRID} {GRID}"));
    out.insert_str(
        out.find(" viewBox").expect("svg has a viewBox"),
        " shape-rendering=\"crispEdges\"",
    );
    for (color, d) in runs {
        write!(out, "<path fill=\"{color}\" d=\"{d}\"/>").expect("write to String");
    }
    out.push_str("</svg>");
    out
}
