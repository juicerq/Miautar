use std::fs;
use std::path::{Path, PathBuf};

use miautar::{Background, Color, Config, Expression, Hue, Miautar, Options, Shape};

const CELL: u32 = 160;
const PAD: u32 = 12;

fn sheet(rows: &[Vec<String>], color: &str) -> String {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0) as u32;
    let width = cols * (CELL + PAD) + PAD;
    let height = rows.len() as u32 * (CELL + PAD) + PAD;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"{width}\" height=\"{height}\" fill=\"{color}\"/>"
    );
    for (r, row) in rows.iter().enumerate() {
        for (c, svg) in row.iter().enumerate() {
            let x = PAD + c as u32 * (CELL + PAD);
            let y = PAD + r as u32 * (CELL + PAD);
            out.push_str(&svg.replacen(
                "<svg ",
                &format!("<svg x=\"{x}\" y=\"{y}\" width=\"{CELL}\" height=\"{CELL}\" "),
                1,
            ));
        }
    }
    out.push_str("</svg>");
    out
}

fn png(svg: &str) -> Vec<u8> {
    let tree = resvg::usvg::Tree::from_str(
        svg,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .expect("valid sheet svg");
    let size = tree.size().to_int_size();
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size.width(), size.height()).expect("non-empty sheet");
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().expect("png encoding")
}

fn write(out: &Path, file: &str, rows: &[Vec<String>], color: &str) {
    let svg = sheet(rows, color);
    fs::write(out.join(format!("{file}.svg")), &svg).expect("write svg");
    fs::write(out.join(format!("{file}.png")), png(&svg)).expect("write png");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out: PathBuf = args.next().unwrap_or_else(|| "gallery".into()).into();
    fs::create_dir_all(&out).expect("create output directory");
    let mut names: Vec<String> = args.collect();
    if names.is_empty() {
        names = [
            "ada@example.com",
            "bento",
            "luna",
            "toby",
            "nina",
            "café",
            "🦊",
        ]
        .map(String::from)
        .to_vec();
    }

    let crowd: Vec<Vec<String>> = (0..6)
        .map(|r| {
            (0..10)
                .map(|c| miautar::svg(&format!("user-{}", r * 10 + c)))
                .collect()
        })
        .collect();
    write(&out, "crowd", &crowd, "#ffffff");

    let shapes: Vec<Vec<String>> = Hue::ALL
        .iter()
        .map(|hue| {
            Shape::ALL
                .iter()
                .map(|shape| {
                    Miautar::with_config("luna", &Config::new().shape(*shape).hue(*hue)).svg()
                })
                .collect()
        })
        .collect();
    write(&out, "shapes", &shapes, "#ffffff");

    for (theme, color) in [("light", "#ffffff"), ("dark", "#161616")] {
        let surface = color.parse::<Color>().expect("a hex color");
        let base = Options::new()
            .background(Background::None)
            .background_color(surface);
        for (tier, size) in [("large", 120), ("medium", 67), ("small", 28)] {
            let moods: Vec<Vec<String>> = Expression::ALL
                .iter()
                .map(|e| {
                    names
                        .iter()
                        .map(|name| {
                            let options = base.clone().expression(*e).size(size);
                            Miautar::new(name).render(&options).replacen(
                                &format!(" width=\"{size}\" height=\"{size}\""),
                                "",
                                1,
                            )
                        })
                        .collect()
                })
                .collect();
            write(&out, &format!("moods-{tier}-{theme}"), &moods, color);
        }
    }
    println!("{}", out.display());
}
