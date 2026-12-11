use crate::color::{Oklch, contrast, ensure_contrast, min_contrast};
use crate::miautar::Miautar;
use crate::options::{Background, Options, Style};
use crate::traits::{Fur, Pattern};

const EYE_FLOOR: f64 = 4.5;
const LINE_FLOOR: f64 = 3.0;
const NOSE_FLOOR: f64 = 2.0;
const SILHOUETTE_FLOOR: f64 = 1.3;
const MARKING_FLOOR: f64 = 1.3;

#[derive(Debug, Clone)]
pub(crate) struct Palette {
    pub(crate) light: bool,
    pub(crate) bg: [Oklch; 2],
    pub(crate) bg_custom: bool,
    pub(crate) fur: [Oklch; 2],
    pub(crate) fur_flat: Oklch,
    pub(crate) glow: Oklch,
    pub(crate) glow_alpha: f64,
    pub(crate) clay: [Oklch; 2],
    pub(crate) shadow: Oklch,
    pub(crate) marking: Option<Oklch>,
    pub(crate) eye: [Oklch; 2],
    pub(crate) glint: Option<Oklch>,
    pub(crate) sclera: [Oklch; 2],
    pub(crate) sclera_rim: Option<Oklch>,
    pub(crate) pupil: Oklch,
    pub(crate) iris: [[Oklch; 2]; 2],
    pub(crate) iris_rim: Oklch,
    pub(crate) slit: Oklch,
    pub(crate) highlight: Oklch,
    pub(crate) nose: Oklch,
    pub(crate) mouth_line: Oklch,
    pub(crate) mouth_inside: Oklch,
    pub(crate) tongue: Oklch,
    pub(crate) fang: Oklch,
    pub(crate) blush: Oklch,
    pub(crate) blush_alpha: f64,
    pub(crate) whisker: Oklch,
    pub(crate) whisker_alpha: f64,
    pub(crate) tear: Oklch,
    pub(crate) vein: Oklch,
    pub(crate) heart: Oklch,
    pub(crate) zz: Oklch,
    pub(crate) ink: Oklch,
    pub(crate) dots: Oklch,
    #[cfg(test)]
    pub(crate) surfaces: Vec<Oklch>,
    #[cfg(test)]
    pub(crate) face: Vec<Oklch>,
    #[cfg(test)]
    pub(crate) outlined: bool,
}

fn tone(fur: Fur, h: f64) -> [Oklch; 2] {
    let k = Oklch::new;
    match fur {
        Fur::Midnight => [k(0.22, 0.035, h), k(0.40, 0.09, h)],
        Fur::Charcoal => [k(0.30, 0.012, h), k(0.44, 0.02, h)],
        Fur::Cocoa => [k(0.36, 0.05, 45.0), k(0.50, 0.07, 50.0)],
        Fur::Ginger => [k(0.76, 0.13, 62.0), k(0.66, 0.15, 52.0)],
        Fur::Cream => [k(0.94, 0.035, 85.0), k(0.86, 0.055, 75.0)],
        Fur::Silver => [k(0.82, 0.012, h), k(0.68, 0.02, h)],
        Fur::Snow => [k(0.985, 0.005, h), k(0.91, 0.02, h)],
        Fur::Lilac => [k(0.86, 0.07, h + 35.0), k(0.74, 0.10, h + 25.0)],
    }
}

fn backdrop_hue(h: f64) -> f64 {
    let squeezed = crate::math::rem_euclid(h, 360.0) * 270.0 / 360.0;
    if squeezed >= 55.0 {
        squeezed + 90.0
    } else {
        squeezed
    }
}

impl Palette {
    pub(crate) fn new(m: &Miautar, o: &Options) -> Self {
        let h = m.hue;
        let k = Oklch::new;
        let enforce = o.contrast;
        let guard = |fg: Oklch, surfaces: &[Oklch], min: f64| {
            if enforce {
                ensure_contrast(fg, surfaces, min)
            } else {
                fg
            }
        };
        let white = k(0.995, 0.003, h);
        let ink = k(0.22, 0.04, h);

        let fur_hue = if m.fur == Fur::Midnight {
            backdrop_hue(h)
        } else {
            h
        };
        let mut fur = tone(m.fur, fur_hue);
        if o.style == Style::Ink {
            let flat = fur[0].mix(fur[1], 0.35);
            let fill = if flat.l >= 0.6 {
                flat
            } else {
                Oklch {
                    l: 0.7,
                    c: (flat.c + 0.03).min(0.12),
                    ..flat
                }
            };
            fur = [fill, fill];
        }
        let light = (fur[0].l + fur[1].l) / 2.0 >= 0.6;

        let custom = o.background_color.map(|c| c.to_oklch());
        let bh = backdrop_hue(h);
        let mut bg = match o.style {
            Style::Ink => [k(0.965, 0.015, 85.0), k(0.88, 0.06, bh)],
            Style::Sticker => [k(0.94, 0.035, bh), k(0.84, 0.06, bh)],
            Style::Clay if light => [k(0.76, 0.09, bh), k(0.66, 0.11, bh)],
            Style::Clay => [k(0.95, 0.03, bh), k(0.87, 0.05, bh)],
            _ if light => [k(0.62, 0.11, bh), k(0.50, 0.13, bh)],
            _ => [k(0.84, 0.075, bh), k(0.72, 0.12, bh)],
        };
        let outlined = matches!(o.style, Style::Sticker | Style::Ink | Style::Pixel);
        if let Some(color) = custom {
            bg = [color, color];
            if !outlined {
                fur = fur.map(|f| guard(f, &[color], SILHOUETTE_FLOOR));
            }
        } else if !outlined && o.background != Background::None {
            bg = bg.map(|b| guard(b, &fur, SILHOUETTE_FLOOR));
        }
        let fur_flat = fur[0].mix(fur[1], 0.35);

        let glow = if light { white } else { k(0.68, 0.14, fur_hue) };
        let paper_white = k(1.0, 0.0, h);
        let room_for_light_eyes =
            |surface: Oklch| light || contrast(paper_white, surface) >= EYE_FLOOR + 0.1;
        let mut glow_alpha = if light { 0.5 } else { 0.55 };
        while glow_alpha > 0.0 && !room_for_light_eyes(fur[1].mix(glow, glow_alpha * 0.82)) {
            glow_alpha = (glow_alpha - 0.05f64).max(0.0);
        }
        let mut lift = if light { 0.06 } else { 0.14 };
        while lift > 0.0 && !room_for_light_eyes(fur_flat.with_l(fur_flat.l + lift)) {
            lift = (lift - 0.01f64).max(0.0);
        }
        let clay = [
            fur_flat.with_l(fur_flat.l + lift),
            fur_flat.with_l(fur_flat.l - if light { 0.12 } else { 0.05 }),
        ];
        let mut surfaces = vec![fur[0], fur[1], fur_flat];
        match o.style {
            Style::Glow if light => surfaces.push(fur[0].mix(white, glow_alpha * 0.8)),
            Style::Glow => surfaces.push(fur[1].mix(glow, glow_alpha * 0.82)),
            Style::Clay => surfaces.extend(clay),
            Style::Sticker => surfaces.push(fur_flat.with_l(fur_flat.l - 0.06)),
            _ => {}
        }

        let (fur_high, fur_low) = (fur[0].l.max(fur[1].l), fur[0].l.min(fur[1].l));
        let lifted = |by: f64| fur[0].with_l(fur_high + by);
        let sunk = |by: f64| Oklch {
            l: (fur_low - by).max(0.0),
            c: fur[0].c + 0.02,
            ..fur[0]
        };
        let marking = match m.pattern {
            Pattern::Solid => None,
            Pattern::Tuxedo | Pattern::Blaze if o.style == Style::Ink => {
                Some(k(0.985, 0.008, 85.0))
            }
            Pattern::Tuxedo | Pattern::Blaze => Some(k(0.96, 0.012, h)),
            Pattern::Tabby if light => Some(sunk(0.2)),
            Pattern::Tabby => Some(lifted(0.2)),
            Pattern::Tiger if light => Some(sunk(0.3)),
            Pattern::Tiger => Some(lifted(0.28)),
            Pattern::Spots if light => Some(sunk(0.3)),
            Pattern::Spots => Some(lifted(0.32)),
            Pattern::Points => Some(sunk(0.32)),
            Pattern::Patch if light => Some(k(0.40, 0.06, 45.0)),
            Pattern::Patch => Some(k(0.72, 0.13, 55.0)),
        }
        .filter(|color| o.style == Style::Ink || min_contrast(*color, &fur) >= MARKING_FLOOR)
        .map(|color| match custom {
            Some(surface) if m.pattern.whitens_muzzle() => {
                ensure_contrast(color, &[surface], SILHOUETTE_FLOOR)
            }
            _ => color,
        });
        let muzzle = match (m.pattern.whitens_muzzle(), marking) {
            (true, Some(color)) if o.style != Style::Ink => Some(color),
            _ => None,
        };

        let ink_style = o.style == Style::Ink;
        let eye = if ink_style {
            [guard(ink, &surfaces, EYE_FLOOR); 2]
        } else if light {
            [
                guard(k(0.26, 0.03, h), &surfaces, EYE_FLOOR),
                guard(k(0.33, 0.05, h), &surfaces, EYE_FLOOR),
            ]
        } else {
            [
                guard(k(0.985, 0.008, h), &surfaces, EYE_FLOOR),
                guard(k(0.90, 0.035, h), &surfaces, EYE_FLOOR),
            ]
        };
        let sclera = if light || ink_style {
            [white, k(0.93, 0.015, h)]
        } else {
            eye
        };
        let sclera_rim = if light || ink_style {
            Some(eye[0])
        } else {
            None
        };
        let pupil = guard(
            if light || ink_style {
                eye[0]
            } else {
                k(0.2, 0.03, h)
            },
            &sclera,
            EYE_FLOOR,
        );
        let iris_pair = |hue: f64| [k(0.82, 0.14, hue), k(0.70, 0.16, hue)];
        let glint = match o.style {
            Style::Clay => Some(white),
            Style::Ink => Some(white),
            Style::Pixel => None,
            _ if light => Some(white),
            _ => None,
        };

        let face = muzzle.map_or(surfaces.clone(), |color| vec![color]);
        let face_light = face.iter().map(|c| c.l).sum::<f64>() / face.len() as f64 >= 0.6;
        let nose = if ink_style {
            eye[0]
        } else {
            guard(
                if face_light {
                    k(0.66, 0.13, 8.0)
                } else {
                    k(0.86, 0.06, 5.0)
                },
                &face,
                NOSE_FLOOR,
            )
        };
        let mouth_line = if ink_style {
            eye[0]
        } else {
            guard(
                if face_light {
                    k(0.30, 0.04, h)
                } else {
                    k(0.84, 0.05, 5.0)
                },
                &face,
                LINE_FLOOR,
            )
        };
        let whisker = if ink_style {
            eye[0]
        } else {
            guard(
                if light {
                    k(0.30, 0.04, h)
                } else {
                    k(0.90, 0.02, h)
                },
                &surfaces,
                LINE_FLOOR,
            )
        };
        let backdrop = if o.background == Background::None && custom.is_none() {
            None
        } else {
            Some(bg)
        };
        let zz = match backdrop {
            Some(colors) => guard(white, &colors, LINE_FLOOR),
            None => k(0.55, 0.1, h),
        };

        Palette {
            light,
            bg,
            bg_custom: custom.is_some(),
            fur,
            fur_flat,
            glow,
            glow_alpha,
            clay,
            shadow: k(0.30, 0.08, h),
            marking,
            eye,
            glint,
            sclera,
            sclera_rim,
            pupil,
            iris: [iris_pair(m.iris[0].hue()), iris_pair(m.iris[1].hue())],
            iris_rim: eye[0],
            slit: k(0.18, 0.03, h),
            highlight: white,
            nose,
            mouth_line,
            mouth_inside: k(0.34, 0.10, 15.0),
            tongue: k(0.74, 0.13, 8.0),
            fang: white,
            blush: k(0.74, 0.15, 5.0),
            blush_alpha: if light || ink_style { 0.5 } else { 0.32 },
            whisker,
            whisker_alpha: if ink_style { 0.9 } else { 0.6 },
            tear: k(0.86, 0.08, 230.0),
            vein: guard(k(0.62, 0.21, 25.0), &surfaces, NOSE_FLOOR),
            heart: guard(k(0.66, 0.21, 12.0), &surfaces, NOSE_FLOOR),
            zz,
            ink: if o.style == Style::Pixel {
                k(0.18, 0.04, h)
            } else {
                ink
            },
            dots: k(0.84, 0.07, bh),
            #[cfg(test)]
            surfaces,
            #[cfg(test)]
            face,
            #[cfg(test)]
            outlined,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::miautar::Config;
    use crate::traits::{EyeStyle, Overrides, Trait};

    fn palettes(step: usize) -> impl Iterator<Item = (String, Palette)> {
        let furs = Fur::variants();
        (0..360).step_by(step).flat_map(move |hue| {
            let furs = furs.clone();
            furs.into_iter().flat_map(move |fur| {
                Style::ALL.into_iter().flat_map(move |style| {
                    [EyeStyle::Oval, EyeStyle::Pupil, EyeStyle::Iris]
                        .into_iter()
                        .map(move |eyes| {
                            let config = Config::new().hue(hue as f64).overrides(
                                Overrides::new().set(fur).set(eyes).set(Pattern::Tuxedo),
                            );
                            let m = Miautar::with_config("contrast", &config);
                            let label =
                                format!("hue={hue} fur={fur} style={} eyes={eyes}", style.name());
                            (label, Palette::new(&m, &Options::new().style(style)))
                        })
                })
            })
        })
    }

    #[test]
    fn eyes_clear_four_and_a_half_to_one_against_the_fur_at_every_hue() {
        for (label, p) in palettes(1) {
            for eye in p.eye {
                let worst = min_contrast(eye, &p.surfaces);
                assert!(
                    worst >= EYE_FLOOR - 1e-9,
                    "{label}: eye contrast {worst:.2}"
                );
            }
            let worst = min_contrast(p.pupil, &p.sclera);
            assert!(
                worst >= EYE_FLOOR - 1e-9,
                "{label}: pupil contrast {worst:.2}"
            );
            if let Some(rim) = p.sclera_rim {
                assert!(
                    min_contrast(rim, &p.surfaces) >= EYE_FLOOR - 1e-9,
                    "{label}: sclera rim"
                );
            }
            assert!(
                min_contrast(p.iris_rim, &p.surfaces) >= EYE_FLOOR - 1e-9,
                "{label}: iris rim"
            );
        }
    }

    #[test]
    fn mouth_and_nose_stay_readable_on_whatever_they_sit_on() {
        for (label, p) in palettes(3) {
            let line = min_contrast(p.mouth_line, &p.face);
            assert!(
                line >= LINE_FLOOR - 1e-9,
                "{label}: mouth contrast {line:.2}"
            );
            let nose = min_contrast(p.nose, &p.face);
            assert!(
                nose >= NOSE_FLOOR - 1e-9,
                "{label}: nose contrast {nose:.2}"
            );
        }
    }

    #[test]
    fn the_silhouette_separates_from_the_default_backdrop() {
        for (label, p) in palettes(2) {
            if p.outlined {
                continue;
            }
            for bg in p.bg {
                let worst = min_contrast(bg, &p.fur);
                assert!(
                    worst >= SILHOUETTE_FLOOR - 1e-9,
                    "{label}: backdrop contrast {worst:.2}"
                );
            }
        }
    }

    #[test]
    fn a_custom_backdrop_pushes_the_fur_instead_of_being_repainted() {
        for hex in [
            "#000000", "#ffffff", "#7f7f7f", "#ff8800", "#2244aa", "#c4b0f5",
        ] {
            let color = Color::from_hex(hex).expect("valid test color");
            for fur in Fur::variants() {
                let config = Config::new().overrides(Overrides::new().set(fur));
                let m = Miautar::with_config("custom", &config);
                let p = Palette::new(&m, &Options::new().background_color(color));
                assert_eq!(p.bg, [color.to_oklch(); 2]);
                for f in p.fur {
                    assert!(
                        contrast(f, color.to_oklch()) >= SILHOUETTE_FLOOR - 1e-9,
                        "{hex} {fur}"
                    );
                }
            }
        }
    }

    #[test]
    fn invisible_markings_are_dropped_rather_than_drawn() {
        let config = Config::new().overrides(Overrides::new().set(Fur::Snow).set(Pattern::Tuxedo));
        let m = Miautar::with_config("white on white", &config);
        assert!(Palette::new(&m, &Options::new()).marking.is_none());
    }
}
