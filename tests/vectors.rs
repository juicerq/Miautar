use miautar::{Background, Color, Config, Expression, Hue, Miautar, Options, Shape};

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vectors/gen3.json");

fn digest(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("\"{hash:016x}\"")
}

fn case(name: &str, config: &Config, options: &Options) -> String {
    let m = Miautar::with_config(name, config);
    let mut fields = vec![
        format!("\"normalize\":{}", config.normalize),
        format!("\"background\":\"{}\"", options.background),
        format!("\"expression\":\"{}\"", options.expression),
        format!("\"animate\":{}", options.animate),
    ];
    let mut text = |key: &str, value: Option<String>| {
        fields.extend(value.map(|value| format!("\"{key}\":\"{value}\"")));
    };
    text("shape", config.shape.map(|shape| shape.to_string()));
    text("hue", config.hue.map(|hue| hue.to_string()));
    text(
        "backgroundColor",
        options.background_color.map(Color::to_hex),
    );
    text("title", options.title.clone());
    text("idPrefix", options.id_prefix.clone());
    fields.extend(options.size.map(|size| format!("\"size\":{size}")));
    format!(
        "{{\"name\":\"{name}\",\"options\":{{{}}},\"shape\":\"{}\",\"hue\":\"{}\",\"svg\":{},\"dataUri\":{},\"rig\":{}}}",
        fields.join(","),
        m.shape(),
        m.hue(),
        digest(&m.render(options)),
        digest(&m.data_uri(options)),
        digest(&m.rig(options)),
    )
}

fn corpus() -> String {
    let dark = Color::rgb(22, 22, 22);
    let mut cases = Vec::new();
    for name in [
        "ada",
        "Ada@Example.com",
        "  café ",
        "cafe\u{301}",
        "日本語",
        "🦊",
        "",
        "ΣΑΣ",
        "\u{feff}x\u{85}",
    ] {
        cases.push(case(name, &Config::new(), &Options::new()));
    }
    cases.extend((0..40).map(|i| case(&format!("user-{i}"), &Config::new(), &Options::new())));
    for (i, shape) in Shape::ALL.into_iter().enumerate() {
        for (j, expression) in Expression::ALL.into_iter().enumerate() {
            let hue = Hue::ALL[(i + j * 3) % Hue::ALL.len()];
            let options = Options::new()
                .expression(expression)
                .background(Background::ALL[(i + j) % Background::ALL.len()])
                .size([20, 48, 67, 120][(i + j) % 4])
                .animate(j % 2 == 0);
            let options = if i % 2 == 0 {
                options.background_color(dark)
            } else {
                options.title("Luna").id_prefix("7 up")
            };
            cases.push(case("luna", &Config::new().shape(shape).hue(hue), &options));
        }
    }
    cases.push(case(
        "ABC",
        &Config::new().normalize(false),
        &Options::new(),
    ));
    format!(
        "{{\"generation\":{},\"cases\":[\n{}\n]}}\n",
        miautar::GENERATION,
        cases.join(",\n")
    )
}

#[test]
fn every_name_keeps_its_face() {
    let corpus = corpus();
    if std::env::var_os("MIAUTAR_BLESS").is_some() {
        std::fs::write(PATH, &corpus).expect("write vectors");
    }
    let expected = std::fs::read_to_string(PATH).expect("vectors/gen3.json exists");
    for (ours, theirs) in corpus.lines().zip(expected.lines()) {
        assert_eq!(ours, theirs);
    }
    assert_eq!(corpus.len(), expected.len());
}
