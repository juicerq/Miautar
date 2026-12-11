use std::fmt::Write;

use miautar::{Background, Expression, Miautar, Options, Style};

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/gen2.txt");

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn corpus() -> String {
    let mut out = format!("generation {}\n", miautar::GENERATION);
    let names: Vec<String> = (0..48)
        .map(|i| format!("user-{i}"))
        .chain(
            [
                "alain@example.com",
                "Alain@Example.com",
                "café",
                "日本語",
                "🦊",
                "",
            ]
            .map(String::from),
        )
        .collect();
    for (i, name) in names.iter().enumerate() {
        let m = Miautar::new(name);
        let [left, right] = m.iris();
        write!(
            out,
            "{name:?} hue={:.3} fur={} pattern={} head={} ears={} eyes={} iris={left}/{right} nose={} mouth={} whiskers={} blush={}",
            m.hue(),
            m.fur(),
            m.pattern(),
            m.head(),
            m.ears(),
            m.eye_style(),
            m.nose(),
            m.mouth(),
            m.whiskers(),
            m.blush(),
        )
        .expect("write to String");
        for style in Style::ALL {
            let options = Options::new()
                .style(style)
                .expression(Expression::ALL[i % Expression::ALL.len()])
                .background(Background::ALL[i % Background::ALL.len()]);
            write!(
                out,
                " {}={:016x}",
                style.name(),
                fnv(m.render(&options).as_bytes())
            )
            .expect("write to String");
        }
        out.push('\n');
    }
    out
}

#[test]
fn generation_two_is_frozen() {
    let current = corpus();
    if std::env::var_os("MIAUTAR_BLESS").is_some() {
        std::fs::write(PATH, &current).expect("write golden file");
        return;
    }
    let frozen = std::fs::read_to_string(PATH)
        .expect("tests/golden/gen2.txt exists; run with MIAUTAR_BLESS=1 to create it");
    for (line, (want, got)) in frozen.lines().zip(current.lines()).enumerate() {
        assert_eq!(
            want,
            got,
            "golden line {} changed: existing avatars would look different",
            line + 1
        );
    }
    assert_eq!(frozen.lines().count(), current.lines().count());
}
