#![cfg(feature = "png")]

use miautar::{Background, Expression, Miautar, Options, Style};

#[test]
fn every_combination_parses_and_rasterizes() {
    for name in ["luna", "toby", "nina", "miau"] {
        let m = Miautar::new(name);
        for style in Style::ALL {
            for background in Background::ALL {
                for expression in Expression::ALL {
                    let options = Options::new()
                        .style(style)
                        .background(background)
                        .expression(expression)
                        .animate(true)
                        .title("Luna");
                    let png = m.png(&options, 48).unwrap_or_else(|e| {
                        panic!("{name} {style} {background} {expression}: {e}")
                    });
                    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
                }
            }
        }
    }
}

#[test]
fn the_rendered_figure_actually_covers_pixels() {
    let png = Miautar::new("luna")
        .png(&Options::new().background(Background::None), 64)
        .expect("renders");
    assert!(
        png.len() > 500,
        "a transparent render should still contain the cat"
    );
}
