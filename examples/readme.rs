use std::fs;
use std::path::Path;

use miautar::{Background, Config, Expression, Hue, Miautar, Options, Shape};

const LABEL: &str = "font-family=\"ui-sans-serif,system-ui,-apple-system,Segoe UI,sans-serif\" font-size=\"13\" fill=\"#8b8799\" text-anchor=\"middle\"";

struct Cell {
    svg: String,
    label: Option<String>,
}

fn strip(cells: &[Cell], size: u32, gap: u32, columns: usize) -> String {
    let rows = cells.len().div_ceil(columns);
    let labelled = cells.iter().any(|cell| cell.label.is_some());
    let row_height = size + if labelled { 28 } else { 0 };
    let width = columns as u32 * size + (columns as u32 - 1) * gap;
    let height = rows as u32 * row_height + (rows as u32 - 1) * gap;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">"
    );
    for (i, cell) in cells.iter().enumerate() {
        let x = (i % columns) as u32 * (size + gap);
        let y = (i / columns) as u32 * (row_height + gap);
        out.push_str(&cell.svg.replacen(
            "<svg ",
            &format!("<svg x=\"{x}\" y=\"{y}\" width=\"{size}\" height=\"{size}\" "),
            1,
        ));
        if let Some(label) = &cell.label {
            out.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" {LABEL}>{label}</text>",
                x + size / 2,
                y + size + 20
            ));
        }
    }
    out.push_str("</svg>\n");
    out
}

fn preview(path: &Path, svg: &str) {
    let tree = resvg::usvg::Tree::from_str(
        svg,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .expect("valid svg");
    let size = tree.size().to_int_size();
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size.width() * 2, size.height() * 2).expect("non-empty");
    pixmap.fill(resvg::tiny_skia::Color::from_rgba8(255, 255, 255, 255));
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(2.0, 2.0),
        &mut pixmap.as_mut(),
    );
    pixmap.save_png(path).expect("write preview");
}

fn main() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let previews = std::env::args().nth(1);
    let rounded = |name: &str, options: Options| {
        Miautar::new(name).render(&options.background(Background::Rounded))
    };

    let plain = |svg| Cell { svg, label: None };

    let banner: Vec<Cell> = ["ada", "bento", "mochi", "otto", "luna", "kiwi", "juno"]
        .iter()
        .map(|name| plain(rounded(name, Options::new())))
        .collect();

    let shapes: Vec<Cell> = Shape::ALL
        .iter()
        .zip(Hue::ALL.iter().cycle())
        .map(|(shape, hue)| Cell {
            svg: Miautar::with_config("luna", &Config::new().shape(*shape).hue(*hue))
                .render(&Options::new().background(Background::Rounded)),
            label: Some(shape.name().to_string()),
        })
        .collect();

    let expressions: Vec<Cell> = Expression::ALL
        .iter()
        .map(|e| Cell {
            svg: rounded("luna", Options::new().expression(*e)),
            label: Some(e.name().to_string()),
        })
        .collect();

    let icon = rounded("miautar", Options::new().title("Miautar"));

    for (file, svg) in [
        ("banner.svg", strip(&banner, 96, 14, banner.len())),
        ("shapes.svg", strip(&shapes, 88, 14, 6)),
        ("expressions.svg", strip(&expressions, 88, 14, 5)),
        ("icon.svg", format!("{icon}\n")),
    ] {
        fs::write(assets.join(file), &svg).expect("write asset");
        if let Some(dir) = &previews {
            fs::create_dir_all(dir).expect("preview dir");
            preview(&Path::new(dir).join(file.replace(".svg", ".png")), &svg);
        }
    }
}
