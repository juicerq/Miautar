use std::sync::OnceLock;

use crate::math::{hypot, pow};
use crate::shape::{Form, Shape};

pub(crate) const GRID: usize = 128;
pub(crate) const EXTENT: f64 = 56.0;

const DEPTH: f64 = 0.58;
const LIGHT: [f64; 3] = [-0.34, -0.72, 0.6];
const GLINT: [f64; 3] = [-0.2, -0.46, 0.865];

pub(crate) fn tones(shape: Shape) -> &'static [u8] {
    static TONES: [OnceLock<Vec<u8>>; Shape::ALL.len()] =
        [const { OnceLock::new() }; Shape::ALL.len()];
    TONES[shape as usize].get_or_init(|| shade(shape.form()))
}

fn coverage(form: &Form, size: usize) -> Vec<f64> {
    const LINES: usize = 4;
    let cell = 2.0 * EXTENT / size as f64;
    let grid: Vec<(f64, f64)> = form
        .outline
        .iter()
        .map(|p| ((p.x + EXTENT) / cell, (p.y + EXTENT) / cell))
        .collect();
    let mut cover = vec![0.0; size * size];
    let mut crossings = Vec::new();
    for line in 0..size * LINES {
        let y = (line as f64 + 0.5) / LINES as f64;
        crossings.clear();
        for (i, &(x0, y0)) in grid.iter().enumerate() {
            let (x1, y1) = grid[(i + 1) % grid.len()];
            if (y0 <= y) != (y1 <= y) {
                crossings.push(x0 + (y - y0) / (y1 - y0) * (x1 - x0));
            }
        }
        crossings.sort_by(f64::total_cmp);
        let row = line / LINES * size;
        for span in crossings.as_chunks::<2>().0 {
            for x in span[0] as usize..=span[1] as usize {
                let width = span[1].min(x as f64 + 1.0) - span[0].max(x as f64);
                cover[row + x] += width / LINES as f64;
            }
        }
    }
    cover
}

fn inflate(form: &Form, size: usize, passes: usize, coarse: &[f64]) -> Vec<f64> {
    let cover = coverage(form, size);
    let cell = 2.0 * EXTENT / size as f64;
    let mut height = vec![0.0; size * size];
    if !coarse.is_empty() {
        for (i, value) in height.iter_mut().enumerate() {
            *value = coarse[i / size / 2 * (size / 2) + i % size / 2];
        }
    }
    for pass in 0..passes {
        let drive = if pass + 12 > passes { 1.0 } else { 1.9 };
        for y in 1..size - 1 {
            for x in 1..size - 1 {
                let i = y * size + x;
                if cover[i] < 0.02 {
                    height[i] = 0.0;
                    continue;
                }
                let around = height[i - 1] + height[i + 1] + height[i - size] + height[i + size];
                let next = (around + cell * cell * cover[i]) / (4.0 + (1.0 - cover[i]) * 6.0);
                height[i] += drive * (next - height[i]);
            }
        }
    }
    height
}

fn powi(base: f64, exponent: u32) -> f64 {
    (0..exponent).fold(1.0, |power, _| power * base)
}

fn smoothstep(from: f64, to: f64, value: f64) -> f64 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn shade(form: &Form) -> Vec<u8> {
    let small = inflate(form, GRID / 4, 60, &[]);
    let medium = inflate(form, GRID / 2, 30, &small);
    let height = inflate(form, GRID, 20, &medium);
    let peak = height.iter().copied().fold(0.0, f64::max);
    let slope = 2.0 * (2.0 * EXTENT / GRID as f64) * peak / crate::shape::RADIUS;
    let mut tones = vec![0; GRID * GRID];
    for y in 1..GRID - 1 {
        for x in 1..GRID - 1 {
            let i = y * GRID + x;
            if height[i] > 0.0 {
                let value = height[i] / peak;
                let dx = (height[i + 1] - height[i - 1]) / slope;
                let dy = (height[i + GRID] - height[i - GRID]) / slope;
                let dz = form.puff * pow(value, (form.puff - 1.0) / form.puff) / DEPTH;
                let length = hypot(hypot(dx, dy), dz);
                let normal = [-dx / length, -dy / length, dz / length];
                let tone = lit(normal, value) - (y as f64 / GRID as f64 - 0.5) * 0.08;
                tones[i] = (tone.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    tones
}

fn lit([nx, ny, nz]: [f64; 3], height: f64) -> f64 {
    let dot = |[x, y, z]: [f64; 3]| nx * x + ny * y + nz * z;
    let wrap = ((dot(LIGHT) + 0.55) / 1.55).max(0.0);
    let crease = 1.0 - smoothstep(0.0, 0.22, height);
    let edge = 1.0 - nz;
    let rim = edge * edge * edge.sqrt();
    let sky = (-ny * 0.75 - nx * 0.25).max(0.0);
    let bounce = ny.max(0.0);
    let glint = dot(GLINT).max(0.0);
    let sheen = powi(glint, 14);
    0.12 + wrap * 0.6 - crease * 0.05
        + rim * (0.1 + sky * 0.26 + bounce * 0.12)
        + sheen * 0.09
        + powi(sheen, 5) * 0.035
}
