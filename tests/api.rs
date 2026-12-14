use miautar::{Color, Config, Hue, Miautar, Options, Shape};

#[test]
fn names_a_person_considers_equal_share_a_face() {
    assert_eq!(
        miautar::svg("  Ada@Example.com "),
        miautar::svg("ada@example.com")
    );
    assert_eq!(miautar::svg("caf\u{e9}"), miautar::svg("cafe\u{301}"));
    assert_ne!(miautar::svg("ada"), miautar::svg("adb"));
    let exact = Config::new().normalize(false);
    assert_ne!(
        Miautar::with_config("ADA", &exact),
        Miautar::with_config("ada", &exact)
    );
}

#[test]
fn names_reach_every_shape_and_color() {
    let crowd: Vec<Miautar> = (0..400)
        .map(|i| Miautar::new(&format!("user-{i}")))
        .collect();
    for shape in Shape::ALL {
        assert!(crowd.iter().any(|m| m.shape() == shape), "{shape}");
    }
    for hue in Hue::ALL {
        assert!(crowd.iter().any(|m| m.hue() == hue), "{hue}");
    }
}

#[test]
fn locking_the_shape_keeps_the_color_of_the_name() {
    let free = Miautar::new("ada");
    let locked = Miautar::with_config("ada", &Config::new().shape(Shape::Star));
    assert_eq!(locked.shape(), Shape::Star);
    assert_eq!(locked.hue(), free.hue());
}

#[test]
fn text_from_the_caller_cannot_leave_its_place() {
    let svg = miautar::render(
        "ada",
        &Options::new()
            .title("<script>&\"")
            .id_prefix("9\"><script>")
            .animate(true),
    );
    assert!(svg.contains("<title>&lt;script&gt;&amp;&quot;</title>"));
    assert!(svg.contains("id=\"m9script-c\""));
    assert!(!svg.contains("<script>"));
}

#[test]
fn unknown_values_name_the_choices() {
    let error = "neon".parse::<Hue>().expect_err("not a hue").to_string();
    assert!(error.contains("neon") && error.contains("coral"), "{error}");
    assert!("blue".parse::<Color>().is_err());
}
