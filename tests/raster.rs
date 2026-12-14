#![cfg(feature = "png")]

use miautar::{Background, Expression, Miautar, Options};

#[test]
fn every_combination_parses_and_rasterizes() {
    for name in ["luna", "toby", "nina", "miau"] {
        let m = Miautar::new(name);
        for background in Background::ALL {
            for expression in Expression::ALL {
                let options = Options::new()
                    .background(background)
                    .expression(expression)
                    .animate(true)
                    .title("Luna");
                let png = m
                    .png(&options, 48)
                    .unwrap_or_else(|e| panic!("{name} {background} {expression}: {e}"));
                assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            }
        }
    }
}

#[test]
fn the_clay_reaches_the_pixels() {
    let options = Options::new().background(Background::None);
    let png = Miautar::new("luna").png(&options, 64).expect("renders");
    assert!(png.len() > 2000, "{} bytes hold no shading", png.len());
}

#[test]
fn a_small_png_uses_the_small_drawing() {
    let m = Miautar::new("luna");
    let png = |options: &Options| m.png(options, 28).expect("renders");
    assert_eq!(png(&Options::new()), png(&Options::new().size(28)));
    assert_ne!(png(&Options::new()), png(&Options::new().size(120)));
}
