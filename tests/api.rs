use miautar::{
    Background, Color, Config, Expression, EyeStyle, Fur, Head, Miautar, Mouth, Options, Overrides,
    Pattern, Style, Trait, svg,
};

#[test]
fn the_same_name_always_renders_the_same_bytes() {
    for style in Style::ALL {
        let options = Options::new().style(style);
        assert_eq!(
            miautar::render("alain@example.com", &options),
            miautar::render("alain@example.com", &options)
        );
    }
}

#[test]
fn names_a_human_considers_equal_hash_equally() {
    assert_eq!(svg("Alain@Example.com"), svg("  alain@example.com "));
    assert_eq!(svg("caf\u{e9}"), svg("cafe\u{301}"));
    assert_ne!(svg("alain"), svg("alaim"));
}

#[test]
fn normalization_can_be_turned_off_for_case_sensitive_ids() {
    let raw = Config::new().normalize(false);
    assert_ne!(
        Miautar::with_config("AbC", &raw),
        Miautar::with_config("abc", &raw)
    );
    assert_eq!(Miautar::with_config("abc", &raw), Miautar::new("ABC"));
}

#[test]
fn pinning_one_trait_leaves_every_other_trait_alone() {
    for name in ["luna", "toby", "nina", "🦊", "日本語"] {
        let free = Miautar::new(name);
        let pinned = Miautar::with_config(
            name,
            &Config::new().overrides(Overrides::new().set(Fur::Ginger)),
        );
        assert_eq!(pinned.fur(), Fur::Ginger);
        assert_eq!(pinned.eye_style(), free.eye_style());
        assert_eq!(pinned.pattern(), free.pattern());
        assert_eq!(pinned.nose(), free.nose());
        assert_eq!(pinned.hue(), free.hue());
    }
}

#[test]
fn narrowing_keeps_every_name_inside_the_named_set() {
    let allowed = [Fur::Snow, Fur::Midnight];
    let config = Config::new().overrides(Overrides::new().any_of(allowed));
    let mut seen = std::collections::BTreeSet::new();
    for i in 0..200 {
        let fur = Miautar::with_config(&format!("user-{i}"), &config).fur();
        assert!(allowed.contains(&fur));
        seen.insert(fur.name());
    }
    assert_eq!(seen.len(), 2, "both narrowed values should be reachable");
}

#[test]
fn an_empty_narrowing_lifts_the_signature_default_for_that_trait() {
    let lifted = Config::new().overrides(Overrides::new().narrow("fur", []));
    let mixed = Config::new().mixed(true);
    let furs: std::collections::BTreeSet<&str> = (0..60)
        .map(|i| {
            Miautar::with_config(&format!("user-{i}"), &lifted)
                .fur()
                .name()
        })
        .collect();
    assert!(
        furs.len() > 3,
        "lifting the default should free the fur: {furs:?}"
    );
    assert_eq!(
        Miautar::with_config("luna", &lifted).fur(),
        Miautar::with_config("luna", &mixed).fur()
    );
}

#[test]
fn the_signature_cat_is_the_default_and_mixed_restores_variety() {
    for i in 0..40 {
        let name = format!("user-{i}");
        let m = Miautar::new(&name);
        assert_eq!(
            (m.fur(), m.eye_style(), m.mouth(), m.whiskers(), m.blush()),
            (Fur::Midnight, EyeStyle::Oval, Mouth::None, false, false),
            "{name}"
        );
        assert_eq!(m.pattern(), Pattern::Solid, "{name}");
    }
    let heads: std::collections::BTreeSet<&str> = (0..80)
        .map(|i| Miautar::new(&format!("user-{i}")).head().name())
        .collect();
    assert_eq!(heads.len(), Head::variants().len(), "{heads:?}");
    let patterns: std::collections::BTreeSet<&str> = (0..60)
        .map(|i| {
            Miautar::with_config(&format!("user-{i}"), &Config::new().mixed(true))
                .pattern()
                .name()
        })
        .collect();
    assert!(patterns.len() > 4, "{patterns:?}");
    let ears: std::collections::BTreeSet<&str> = (0..60)
        .map(|i| Miautar::new(&format!("user-{i}")).ears().name())
        .collect();
    assert_eq!(ears.len(), 2, "{ears:?}");
    let furs: std::collections::BTreeSet<&str> = (0..60)
        .map(|i| {
            Miautar::with_config(&format!("user-{i}"), &Config::new().mixed(true))
                .fur()
                .name()
        })
        .collect();
    assert!(furs.len() > 3);
    let pinned = Config::new().overrides(Overrides::new().set(Fur::Ginger));
    assert_eq!(Miautar::with_config("luna", &pinned).fur(), Fur::Ginger);
    assert_eq!(
        Miautar::with_config("luna", &pinned).eye_style(),
        EyeStyle::Oval
    );
}

#[test]
fn hostile_override_values_are_clamped_instead_of_crashing() {
    for value in [f64::NAN, f64::INFINITY, -3.0, 1.0, 7.5] {
        let overrides = Overrides::new()
            .pin("fur", value)
            .pin("eye.size", value)
            .pin("ear.height", value)
            .pin("hue", value);
        let m = Miautar::with_config("x", &Config::new().overrides(overrides));
        for style in Style::ALL {
            let out = m.render(&Options::new().style(style));
            assert!(
                !out.contains("NaN") && !out.contains("inf"),
                "{value} leaked into {style}"
            );
        }
    }
}

#[test]
fn variant_names_round_trip_through_positions_and_text() {
    for fur in Fur::variants() {
        assert_eq!(Fur::from_position(fur.position()), fur);
        assert_eq!(fur.name().parse::<Fur>(), Ok(fur));
    }
    let parsed = Overrides::new()
        .parse("eyes", "iris, round")
        .expect("valid names");
    assert_eq!(
        parsed.positions("eyes"),
        Some(&[EyeStyle::Iris.position(), EyeStyle::Round.position()][..])
    );
    assert!(Overrides::new().parse("fur", "banana").is_err());
    assert!(Overrides::new().parse("eye.size", "0.25").is_ok());
    assert_eq!(
        Overrides::new().pin("nope", 0.5).unknown_keys(),
        vec!["nope"]
    );
}

#[test]
fn a_hue_lock_changes_colour_and_nothing_else() {
    let free = Miautar::new("luna");
    let locked = Miautar::with_config("luna", &Config::new().hue(570.0));
    assert_eq!(locked.hue(), 210.0);
    assert_eq!(locked.fur(), free.fur());
    assert_eq!(locked.eye_style(), free.eye_style());
}

#[test]
fn titles_are_escaped_and_untitled_avatars_are_hidden_from_screen_readers() {
    let out = Miautar::new("x").render(&Options::new().title("<b>\"Tom\" & 'Jerry'</b>"));
    assert!(
        out.contains("<title>&lt;b&gt;&quot;Tom&quot; &amp; &#39;Jerry&#39;&lt;/b&gt;</title>")
    );
    assert!(out.contains("role=\"img\""));
    assert!(svg("x").contains("aria-hidden=\"true\""));
}

#[test]
fn ids_are_namespaced_per_avatar_and_overridable() {
    let a = svg("a");
    let b = svg("b");
    let id_of = |s: &str| {
        s.split("id=\"")
            .nth(1)
            .and_then(|rest| rest.split('-').next())
            .map(str::to_string)
    };
    assert_ne!(id_of(&a), id_of(&b));
    let custom = Miautar::new("a").render(&Options::new().id_prefix("hero"));
    assert!(custom.contains("id=\"hero-"));
    assert!(!custom.contains(&id_of(&a).expect("glow uses ids")));
    let sanitized = Miautar::new("a").render(&Options::new().id_prefix("9\"><script>"));
    assert!(sanitized.contains("id=\"m9script-"));
}

#[test]
fn size_emits_dimensions_and_the_pixel_style_stays_crisp() {
    let out = Miautar::new("x").render(&Options::new().size(64));
    assert!(out.contains("width=\"64\" height=\"64\""));
    let pixel = Miautar::new("x").render(&Options::new().style(Style::Pixel));
    assert!(pixel.contains("shape-rendering=\"crispEdges\""));
    assert!(pixel.contains("viewBox=\"0 0 32 32\""));
}

#[test]
fn animation_is_opt_in_and_respects_reduced_motion() {
    assert!(!svg("x").contains("<style>"));
    let animated = Miautar::new("x").render(&Options::new().animate(true));
    assert!(animated.contains("prefers-reduced-motion:no-preference"));
    let closed =
        Miautar::new("x").render(&Options::new().animate(true).expression(Expression::Happy));
    assert!(
        !closed.contains("<style>"),
        "closed eyes have nothing to blink"
    );
}

#[test]
fn a_transparent_backdrop_draws_no_frame() {
    let out = Miautar::new("x").render(&Options::new().background(Background::None));
    assert!(!out.contains("<rect width=\"100\" height=\"100\""));
}

#[test]
fn a_custom_backdrop_color_is_painted_as_given() {
    let color: Color = "#123456".parse().expect("valid hex");
    let out = Miautar::new("x").render(&Options::new().background_color(color));
    assert!(out.contains("fill=\"#123456\""));
}

#[test]
fn data_uris_are_safe_to_drop_into_css() {
    let uri = Miautar::new("x").data_uri(&Options::new().title("a \"quote\" #1"));
    assert!(uri.starts_with("data:image/svg+xml,"));
    assert!(!uri.contains('"') && !uri.contains('#') && !uri.contains('<'));
}

#[test]
fn every_pattern_style_and_expression_renders() {
    for pattern in Pattern::variants() {
        let m = Miautar::with_config("p", &Config::new().overrides(Overrides::new().set(pattern)));
        for style in Style::ALL {
            for expression in Expression::ALL {
                let out = m.render(&Options::new().style(style).expression(expression));
                assert!(out.starts_with("<svg") && out.ends_with("</svg>"));
            }
        }
    }
}
