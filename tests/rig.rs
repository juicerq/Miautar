use miautar::{Config, Ears, Head, Miautar, Options, Overrides, Style, Trait};

const PARTS: [&str; 12] = [
    "body", "head", "ear", "face", "eye", "look", "lid", "lid-low", "lash", "nose", "mouth", "talk",
];
const SPRITES: [&str; 10] = [
    "idle",
    "blink",
    "talk",
    "happy",
    "surprised",
    "sad",
    "angry",
    "sleeping",
    "thinking",
    "listening",
];

fn cats() -> Vec<Miautar> {
    let mut cats: Vec<Miautar> = ["luna", "toby", "nina", "miau"]
        .iter()
        .map(|name| Miautar::new(name))
        .collect();
    cats.extend(
        ["luna", "toby", "nina", "miau", "ada", "mochi"]
            .iter()
            .map(|name| Miautar::with_config(name, &Config::new().mixed(true))),
    );
    for head in Head::variants() {
        for ears in Ears::variants() {
            let overrides = Overrides::new().set(head).set(ears);
            cats.push(Miautar::with_config(
                "shape",
                &Config::new().overrides(overrides),
            ));
        }
    }
    cats
}

#[test]
fn every_vector_style_exposes_the_parts_the_runtime_animates() {
    for m in cats() {
        for style in Style::ALL.into_iter().filter(|s| *s != Style::Pixel) {
            let svg = m.render(&Options::new().style(style).rig(true));
            assert!(svg.contains("data-miautar=\"rig\""));
            for part in PARTS {
                assert!(
                    svg.contains(&format!("data-part=\"{part}\"")),
                    "{style} is missing {part}"
                );
            }
            assert_eq!(svg.matches("data-part=\"eye\"").count(), 2, "{style}");
            assert!(svg.matches("data-part=\"ear\"").count() >= 2, "{style}");
        }
    }
}

#[test]
fn pixel_rigs_carry_one_sprite_per_pose_with_only_idle_visible() {
    for m in cats() {
        let svg = m.render(&Options::new().style(Style::Pixel).rig(true));
        for pose in SPRITES {
            assert!(
                svg.contains(&format!("data-pose=\"{pose}\"")),
                "missing {pose}"
            );
        }
        assert_eq!(svg.matches("display=\"none\"").count(), SPRITES.len() - 1);
    }
}

#[test]
fn a_rig_never_shares_element_ids_with_the_static_render() {
    for m in cats() {
        let id = |svg: &str| {
            svg.split("id=\"")
                .nth(1)
                .and_then(|rest| rest.split('-').next())
                .map(str::to_string)
        };
        let plain = m.render(&Options::new());
        let rigged = m.render(&Options::new().rig(true));
        assert_ne!(id(&plain), id(&rigged));
    }
}

#[test]
fn a_rig_ignores_the_static_expression() {
    let m = Miautar::new("luna");
    let sleepy = m.render(
        &Options::new()
            .rig(true)
            .expression(miautar::Expression::Sleepy),
    );
    assert_eq!(sleepy, m.render(&Options::new().rig(true)));
}

#[cfg(feature = "png")]
mod raster {
    use super::*;
    use miautar::Background;

    fn pixels(svg: &str) -> Vec<u8> {
        let tree = resvg::usvg::Tree::from_str(
            svg,
            &resvg::usvg::Options::default(),
            &resvg::usvg::Resolvers::default(),
        )
        .expect("valid svg");
        let mut pixmap = resvg::tiny_skia::Pixmap::new(160, 160).expect("non-empty");
        let scale = 160.0 / tree.size().width();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        pixmap.data().to_vec()
    }

    #[test]
    fn at_rest_a_rig_looks_like_the_static_avatar() {
        for m in cats() {
            for style in Style::ALL {
                let options = Options::new().style(style).background(Background::Rounded);
                let a = pixels(&m.render(&options));
                let b = pixels(&m.render(&options.clone().rig(true)));
                let total: u64 = a
                    .iter()
                    .zip(&b)
                    .map(|(x, y)| u64::from(x.abs_diff(*y)))
                    .sum();
                let mean = total as f64 / a.len() as f64;
                assert!(mean < 1.2, "{style}: mean channel difference {mean:.2}");
            }
        }
    }
}
