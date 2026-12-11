use std::fmt::Write;

use miautar::{Background, Color, Config, Expression, Miautar, Options, Overrides, Style};

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vectors/gen2.json");

fn string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => write!(out, "\\u{:04x}", c as u32).expect("write to String"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn optional<T>(value: Option<T>, f: impl Fn(T) -> String) -> String {
    value.map_or_else(|| "null".to_string(), f)
}

struct Case {
    name: String,
    normalize: bool,
    mixed: bool,
    hue: Option<f64>,
    traits: Vec<(&'static str, Vec<f64>)>,
    options: Options,
}

impl Case {
    fn plain(name: &str, options: Options) -> Self {
        Case {
            name: name.to_string(),
            normalize: true,
            mixed: false,
            hue: None,
            traits: Vec::new(),
            options,
        }
    }

    fn json(&self) -> String {
        let mut overrides = Overrides::new();
        for (key, values) in &self.traits {
            overrides = overrides.narrow(*key, values.iter().copied());
        }
        let config = Config {
            normalize: self.normalize,
            mixed: self.mixed,
            hue: self.hue,
            overrides,
        };
        let m = Miautar::with_config(&self.name, &config);
        let o = &self.options;
        let traits_json: Vec<String> = self
            .traits
            .iter()
            .map(|(key, values)| {
                let list: Vec<String> = values.iter().map(|v| format!("{v}")).collect();
                format!("{}:[{}]", string(key), list.join(","))
            })
            .collect();
        let [left, right] = m.iris();
        let mut out = String::from("{");
        write!(out, "\"name\":{},", string(&self.name)).expect("write");
        write!(
            out,
            "\"config\":{{\"normalize\":{},\"mixed\":{},\"hue\":{},\"traits\":{{{}}}}},",
            self.normalize,
            self.mixed,
            optional(self.hue, |h| format!("{h}")),
            traits_json.join(",")
        )
        .expect("write");
        write!(
            out,
            "\"options\":{{\"style\":{},\"background\":{},\"backgroundColor\":{},\"expression\":{},\"size\":{},\"title\":{},\"animate\":{},\"contrast\":{},\"idPrefix\":{},\"rig\":{}}},",
            string(o.style.name()),
            string(o.background.name()),
            optional(o.background_color, |c| string(&c.to_hex())),
            string(o.expression.name()),
            optional(o.size, |s| s.to_string()),
            optional(o.title.as_deref(), string),
            o.animate,
            o.contrast,
            optional(o.id_prefix.as_deref(), string),
            o.rig,
        )
        .expect("write");
        write!(
            out,
            "\"traits\":{{\"hue\":{},\"fur\":{},\"pattern\":{},\"head\":{},\"ears\":{},\"eyes\":{},\"iris\":[{},{}],\"nose\":{},\"mouth\":{},\"whiskers\":{},\"blush\":{}}},",
            m.hue(),
            string(m.fur().name_str()),
            string(m.pattern().name_str()),
            string(m.head().name_str()),
            string(m.ears().name_str()),
            string(m.eye_style().name_str()),
            string(left.name_str()),
            string(right.name_str()),
            string(m.nose().name_str()),
            string(m.mouth().name_str()),
            m.whiskers(),
            m.blush(),
        )
        .expect("write");
        let uri = (o.title.is_some() || o.background_color.is_some()).then(|| m.data_uri(o));
        write!(
            out,
            "\"svg\":{},\"dataUri\":{}}}",
            string(&m.render(o)),
            optional(uri.as_deref(), string)
        )
        .expect("write");
        out
    }
}

trait NameStr {
    fn name_str(self) -> &'static str;
}

impl<T: miautar::Trait> NameStr for T {
    fn name_str(self) -> &'static str {
        self.name()
    }
}

fn cases() -> Vec<Case> {
    let mut names: Vec<String> = (0..20).map(|i| format!("user-{i}")).collect();
    names.extend(
        [
            "alain@example.com",
            "Alain@Example.com",
            "  café ",
            "cafe\u{301}",
            "日本語",
            "🦊",
            "",
            "ΣΑΣ",
            "\u{feff}x\u{85}",
        ]
        .map(String::from),
    );
    let mut cases = Vec::new();
    for (i, name) in names.iter().enumerate() {
        for (s, style) in Style::ALL.into_iter().enumerate() {
            let options = Options::new()
                .style(style)
                .expression(Expression::ALL[(i + s) % Expression::ALL.len()])
                .background(Background::ALL[(i + s) % Background::ALL.len()]);
            let mut case = Case::plain(name, options);
            case.mixed = i % 2 == 1;
            cases.push(case);
        }
    }
    for style in Style::ALL {
        for (k, hex) in ["#000000", "#ffffff", "#ff8800", "#c4b0f5"]
            .into_iter()
            .enumerate()
        {
            let color = Color::from_hex(hex).expect("valid hex");
            cases.push(Case::plain(
                &format!("custom-{k}"),
                Options::new().style(style).background_color(color),
            ));
        }
        cases.push(Case::plain(
            "animated",
            Options::new()
                .style(style)
                .animate(true)
                .size(96)
                .title("Luna <3 & \"Tom\""),
        ));
        cases.push(Case::plain(
            "raw",
            Options::new()
                .style(style)
                .contrast(false)
                .id_prefix("hero"),
        ));
    }
    for (key, values) in [
        ("fur", vec![0.05]),
        ("fur", vec![0.6, 0.97]),
        ("pattern", vec![0.7]),
        ("pattern", vec![0.9]),
        ("pattern", vec![0.95]),
        ("eyes", vec![0.6]),
        ("eyes", vec![0.8]),
        ("eyes", vec![0.95]),
        ("iris.odd", vec![0.0]),
        ("whiskers", vec![0.0]),
        ("blush", vec![0.0]),
        ("ears", vec![0.9]),
        ("eye.size", vec![0.0, 1.0]),
        ("ear.height", vec![1.0]),
        ("cheek.width", vec![0.0]),
        ("hue", vec![0.5]),
    ] {
        for (s, style) in Style::ALL.into_iter().enumerate() {
            for expression in [Expression::Idle, Expression::Sleepy] {
                cases.push(Case {
                    name: format!("pinned-{key}"),
                    normalize: true,
                    mixed: s % 2 == 1,
                    hue: None,
                    traits: vec![(key, values.clone())],
                    options: Options::new().style(style).expression(expression),
                });
            }
        }
    }
    for (s, style) in Style::ALL.into_iter().enumerate() {
        for (k, name) in ["rig-a", "rig-b"].into_iter().enumerate() {
            let mut case = Case::plain(
                name,
                Options::new()
                    .style(style)
                    .rig(true)
                    .background(Background::ALL[(s + k) % Background::ALL.len()]),
            );
            case.mixed = k == 1;
            cases.push(case);
        }
    }
    cases.push(Case {
        name: "Hue Lock".into(),
        normalize: true,
        mixed: true,
        hue: Some(570.0),
        traits: Vec::new(),
        options: Options::new(),
    });
    cases.push(Case {
        name: "Hue Lock".into(),
        normalize: false,
        mixed: false,
        hue: Some(-30.5),
        traits: Vec::new(),
        options: Options::new(),
    });
    cases
}

#[test]
fn reference_vectors_match_the_renderer() {
    let body: Vec<String> = cases().iter().map(Case::json).collect();
    let current = format!(
        "{{\"generation\":{},\"cases\":[\n{}\n]}}\n",
        miautar::GENERATION,
        body.join(",\n")
    );
    if std::env::var_os("MIAUTAR_BLESS").is_some() {
        std::fs::write(PATH, &current).expect("write vectors");
        return;
    }
    let frozen = std::fs::read_to_string(PATH)
        .expect("vectors/gen2.json exists; run with MIAUTAR_BLESS=1 to create it");
    for (line, (want, got)) in frozen.lines().zip(current.lines()).enumerate() {
        assert_eq!(want, got, "vector line {} changed", line + 1);
    }
    assert_eq!(frozen.lines().count(), current.lines().count());
}
