use std::fs;
use std::path::PathBuf;

use miautar::{Background, Expression, Miautar, Options, Style};

const CELL: u32 = 160;
const PAD: u32 = 12;

fn sheet(rows: &[Vec<String>]) -> String {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0) as u32;
    let width = cols * (CELL + PAD) + PAD;
    let height = rows.len() as u32 * (CELL + PAD) + PAD;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"{width}\" height=\"{height}\" fill=\"#1b1822\"/>"
    );
    for (r, row) in rows.iter().enumerate() {
        for (c, svg) in row.iter().enumerate() {
            let x = PAD + c as u32 * (CELL + PAD);
            let y = PAD + r as u32 * (CELL + PAD);
            let nested = svg.replacen(
                "<svg ",
                &format!("<svg x=\"{x}\" y=\"{y}\" width=\"{CELL}\" height=\"{CELL}\" "),
                1,
            );
            out.push_str(&nested);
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

fn main() {
    let out: PathBuf = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "gallery".into())
        .into();
    fs::create_dir_all(&out).expect("create output directory");
    let names: Vec<String> = std::env::args().skip(2).collect();
    let names = if names.is_empty() {
        [
            "alain@example.com",
            "jui",
            "miau",
            "luna",
            "toby",
            "nina",
            "café",
            "🦊",
        ]
        .map(String::from)
        .to_vec()
    } else {
        names
    };

    let styles: Vec<Vec<String>> = Style::ALL
        .iter()
        .map(|style| {
            names
                .iter()
                .map(|name| Miautar::new(name).render(&Options::new().style(*style)))
                .collect()
        })
        .collect();
    let crowd: Vec<Vec<String>> = (0..6)
        .map(|r| {
            (0..8)
                .map(|c| miautar::svg(&format!("user-{}", r * 8 + c)))
                .collect()
        })
        .collect();
    let expressions: Vec<Vec<String>> = Expression::ALL
        .chunks(6)
        .flat_map(|chunk| {
            ["luna", "toby"].map(|name| {
                chunk
                    .iter()
                    .map(|e| Miautar::new(name).render(&Options::new().expression(*e)))
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let backgrounds: Vec<Vec<String>> = Style::ALL
        .iter()
        .map(|style| {
            Background::ALL
                .iter()
                .map(|bg| {
                    Miautar::new("miau").render(&Options::new().style(*style).background(*bg))
                })
                .collect()
        })
        .collect();

    let moods: Vec<Vec<String>> = Style::ALL
        .iter()
        .map(|style| {
            Expression::ALL
                .iter()
                .map(|e| Miautar::new("nina").render(&Options::new().style(*style).expression(*e)))
                .collect()
        })
        .collect();

    for (file, rows) in [
        ("styles", styles),
        ("crowd", crowd),
        ("expressions", expressions),
        ("backgrounds", backgrounds),
        ("moods", moods),
    ] {
        let svg = sheet(&rows);
        fs::write(out.join(format!("{file}.svg")), &svg).expect("write svg");
        fs::write(out.join(format!("{file}.png")), png(&svg)).expect("write png");
    }
    println!("{}", out.display());
}
