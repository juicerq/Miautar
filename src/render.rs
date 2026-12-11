use std::fmt::Write;

use crate::color::Oklch;
use crate::figure::{Draw, Figure, Item, Role};
use crate::geometry::{Prim, n};
use crate::hash::Seed;
use crate::miautar::Miautar;
use crate::options::{Background, Options, Style};
use crate::palette::Palette;

pub(crate) fn render(m: &Miautar, o: &Options) -> String {
    let at_rest;
    let o = if o.rig && (o.expression != crate::expression::Expression::Idle || o.animate) {
        at_rest = Options {
            expression: crate::expression::Expression::Idle,
            animate: false,
            ..o.clone()
        };
        &at_rest
    } else {
        o
    };
    let palette = Palette::new(m, o);
    let id = prefix(m, o);
    if o.style == Style::Pixel {
        if o.rig {
            return crate::pixel::rig(m, o, &palette);
        }
        return crate::pixel::render(m, o, &palette, &id);
    }
    let figure = Figure::build(m, o.expression, false);
    let renderer = Renderer {
        m,
        o,
        pal: &palette,
        fig: &figure,
        id,
        defs: String::new(),
    };
    if o.rig {
        renderer.rig()
    } else {
        renderer.svg()
    }
}

fn item_x(item: &Item) -> f64 {
    match &item.prim {
        Prim::Ellipse { c, .. } => c.x,
        Prim::Path(path) => match path.0.first() {
            Some(crate::geometry::Seg::M(a)) => a.x,
            _ => 50.0,
        },
    }
}

pub(crate) fn hex(color: Oklch) -> String {
    color.hex()
}

pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn index_of<T: crate::traits::Trait>(value: T) -> u8 {
    T::BANDS.iter().position(|(v, _)| *v == value).unwrap_or(0) as u8
}

fn prefix(m: &Miautar, o: &Options) -> String {
    if let Some(custom) = &o.id_prefix {
        let clean: String = custom
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if clean.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return clean;
        }
        return format!("m{clean}");
    }
    let mut bytes = Vec::with_capacity(160);
    bytes.extend_from_slice(&m.digest.to_le_bytes());
    for value in [
        m.hue,
        m.pattern_side,
        m.ear_height,
        m.ear_spread,
        m.cheek_width,
        m.chin,
        m.head_scale,
        m.eye_size,
        m.eye_gap,
        m.eye_y,
        m.eye_lean,
        m.blink_period,
        m.blink_delay,
    ] {
        bytes.extend_from_slice(&value.to_bits().to_le_bytes());
    }
    bytes.extend_from_slice(&[
        index_of(m.fur),
        index_of(m.pattern),
        index_of(m.head),
        index_of(m.ears),
        index_of(m.eyes),
        index_of(m.iris[0]),
        index_of(m.iris[1]),
        index_of(m.nose),
        index_of(m.mouth),
        u8::from(m.whiskers),
        u8::from(m.blush),
        Style::ALL.iter().position(|s| *s == o.style).unwrap_or(0) as u8,
        Background::ALL
            .iter()
            .position(|b| *b == o.background)
            .unwrap_or(0) as u8,
        crate::expression::Expression::ALL
            .iter()
            .position(|e| *e == o.expression)
            .unwrap_or(0) as u8,
        u8::from(o.contrast),
    ]);
    if o.rig {
        bytes.push(0x52);
    }
    match o.background_color {
        Some(color) => bytes.extend_from_slice(&[1, color.r, color.g, color.b]),
        None => bytes.push(0),
    }
    format!("m{:08x}", Seed::from_bytes(&bytes).digest() as u32)
}

pub(crate) fn fit(m: &Miautar, o: &Options) -> f64 {
    let frame = match o.background {
        Background::None | Background::Square => 1.0,
        Background::Rounded => 0.95,
        Background::Circle => 0.88,
    };
    let sticker = if o.style == Style::Sticker { 0.92 } else { 1.0 };
    frame * sticker * m.head_scale
}

pub(crate) fn open_svg(o: &Options, view: &str) -> String {
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{view}\"");
    if let Some(size) = o.size {
        write!(out, " width=\"{size}\" height=\"{size}\"").expect("write to String");
    }
    match &o.title {
        Some(title) => {
            write!(out, " role=\"img\"><title>{}</title>", escape(title)).expect("write to String")
        }
        None => out.push_str(" aria-hidden=\"true\">"),
    }
    out
}

pub(crate) fn frame_shape(background: Background, attrs: &str) -> Option<String> {
    match background {
        Background::None => None,
        Background::Square => Some(format!("<rect width=\"100\" height=\"100\"{attrs}/>")),
        Background::Rounded => Some(format!(
            "<rect width=\"100\" height=\"100\" rx=\"22\"{attrs}/>"
        )),
        Background::Circle => Some(format!("<circle cx=\"50\" cy=\"50\" r=\"50\"{attrs}/>")),
    }
}

struct Renderer<'a> {
    m: &'a Miautar,
    o: &'a Options,
    pal: &'a Palette,
    fig: &'a Figure,
    id: String,
    defs: String,
}

impl Renderer<'_> {
    fn gradient_eyes(&self) -> bool {
        matches!(self.o.style, Style::Glow | Style::Clay)
    }

    fn soft(&self) -> bool {
        matches!(self.o.style, Style::Glow | Style::Clay)
    }

    fn def(&mut self, markup: String) {
        self.defs.push_str(&markup);
    }

    fn eye_gradient(&self, name: &str, stops: [Oklch; 2]) -> String {
        let id = &self.id;
        if self.o.style == Style::Clay {
            format!(
                "<radialGradient id=\"{id}-{name}\" cx=\".4\" cy=\".3\" r=\".8\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></radialGradient>",
                hex(stops[0]),
                hex(stops[1])
            )
        } else {
            format!(
                "<linearGradient id=\"{id}-{name}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient>",
                hex(stops[0]),
                hex(stops[1])
            )
        }
    }

    fn paint(&self, role: Role) -> Option<(String, f64)> {
        let p = self.pal;
        let id = &self.id;
        let g = self.gradient_eyes();
        let solid = |c: Oklch| Some((hex(c), 1.0));
        match role {
            Role::Blush => Some((hex(p.blush), self.fig.blush.unwrap_or(p.blush_alpha))),
            Role::Whisker => Some((hex(p.whisker), p.whisker_alpha)),
            Role::Eye if g => Some((format!("url(#{id}-eye)"), 1.0)),
            Role::Eye | Role::EyeArc => solid(p.eye[0]),
            Role::Glint => p.glint.map(|c| (hex(c), 1.0)),
            Role::Sclera if g => Some((format!("url(#{id}-sc)"), 1.0)),
            Role::Sclera => solid(p.sclera[0]),
            Role::ScleraRim => p.sclera_rim.map(|c| (hex(c), 1.0)),
            Role::Pupil => solid(p.pupil),
            Role::Iris(i) if g => Some((format!("url(#{id}-ir{i})"), 1.0)),
            Role::Iris(i) => solid(p.iris[i][0]),
            Role::IrisRim => solid(p.iris_rim),
            Role::Slit => solid(p.slit),
            Role::Highlight => solid(p.highlight),
            Role::Fang => solid(p.fang),
            Role::Heart => solid(p.heart),
            Role::Nose => solid(p.nose),
            Role::MouthLine => solid(p.mouth_line),
            Role::MouthInside => solid(p.mouth_inside),
            Role::Tongue => solid(p.tongue),
            Role::Tear => solid(p.tear),
            Role::Vein => solid(p.vein),
            Role::Zz => solid(p.zz),
        }
    }

    fn item(&self, item: &Item) -> String {
        let Some((paint, opacity)) = self.paint(item.role) else {
            return String::new();
        };
        let mut attrs = match item.draw {
            Draw::Fill => format!(" fill=\"{paint}\""),
            Draw::Stroke(width) => format!(
                " fill=\"none\" stroke=\"{paint}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"",
                n(width)
            ),
        };
        if opacity < 1.0 {
            write!(attrs, " opacity=\"{}\"", n(opacity)).expect("write to String");
        }
        if item.role == Role::Blush && self.soft() {
            write!(attrs, " filter=\"url(#{}-bl)\"", self.id).expect("write to String");
        }
        item.prim.svg(&attrs)
    }

    fn roles(&self) -> Vec<Role> {
        self.fig
            .behind
            .iter()
            .chain(self.fig.eyes.iter().flatten())
            .chain(&self.fig.front)
            .map(|item| item.role)
            .collect()
    }

    fn svg(mut self) -> String {
        let id = self.id.clone();
        let o = self.o;
        let pal = self.pal;
        let head = self.fig.head.d();
        let roles = self.roles();

        if self.gradient_eyes() {
            if roles.contains(&Role::Eye) {
                let markup = self.eye_gradient("eye", pal.eye);
                self.def(markup);
            }
            if roles.contains(&Role::Sclera) {
                let markup = self.eye_gradient("sc", pal.sclera);
                self.def(markup);
            }
            for (i, iris) in pal.iris.iter().enumerate() {
                if roles.contains(&Role::Iris(i)) {
                    let markup = self.eye_gradient(&format!("ir{i}"), *iris);
                    self.def(markup);
                }
            }
        }
        if roles.contains(&Role::Blush) && self.soft() {
            self.def(format!("<filter id=\"{id}-bl\" x=\"-50%\" y=\"-50%\" width=\"200%\" height=\"200%\"><feGaussianBlur stdDeviation=\".9\"/></filter>"));
        }
        let clip_head = format!("<clipPath id=\"{id}-hd\"><path d=\"{head}\"/></clipPath>");
        let marking = pal.marking.filter(|_| !self.fig.markings.is_empty());

        let mut body = String::new();
        body.push_str(&self.background());
        let scale = fit(self.m, o);
        let (tx, ty) = (50.0 * (1.0 - scale), 54.0 * (1.0 - scale));
        write!(
            body,
            "<g transform=\"translate({} {}) scale({})\">",
            n(tx),
            n(ty),
            n(scale)
        )
        .expect("write to String");

        let markings_markup = |fill: &str| -> String {
            self.fig
                .markings
                .iter()
                .map(|prim| prim.svg(&format!(" fill=\"{fill}\"")))
                .collect()
        };

        match o.style {
            Style::Glow => {
                let (light, top, bottom) = (pal.light, hex(pal.fur[0]), hex(pal.fur[1]));
                let glow = hex(pal.glow);
                let ga = n(pal.glow_alpha);
                let (gx, gy, gr) = if light { (38, 28, 48) } else { (50, 100, 58) };
                self.def(format!(
                    "<linearGradient id=\"{id}-fur\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"12\" x2=\"0\" y2=\"92\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\".45\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient>\
                     <radialGradient id=\"{id}-lt\" gradientUnits=\"userSpaceOnUse\" cx=\"{gx}\" cy=\"{gy}\" r=\"{gr}\"><stop offset=\"0\" stop-color=\"{glow}\" stop-opacity=\"{ga}\"/><stop offset=\"1\" stop-color=\"{glow}\" stop-opacity=\"0\"/></radialGradient>\
                     <filter id=\"{id}-sh\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"2.4\"/></filter>"
                ));
                write!(body, "<path d=\"{head}\" transform=\"translate(0 2.6)\" fill=\"{}\" opacity=\".4\" filter=\"url(#{id}-sh)\"/>", hex(pal.shadow)).expect("write to String");
                write!(body, "<path d=\"{head}\" fill=\"url(#{id}-fur)\"/>")
                    .expect("write to String");
                write!(body, "<path d=\"{head}\" fill=\"url(#{id}-lt)\"/>")
                    .expect("write to String");
                if let Some(color) = marking {
                    self.def(clip_head.clone());
                    write!(
                        body,
                        "<g clip-path=\"url(#{id}-hd)\">{}</g>",
                        markings_markup(&hex(color))
                    )
                    .expect("write to String");
                }
            }
            Style::Sticker => {
                let shadow = hex(pal.shadow);
                self.def(format!("<filter id=\"{id}-sh\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"1.6\"/></filter>"));
                self.def(clip_head.clone());
                write!(body, "<path d=\"{head}\" transform=\"translate(0 2.5)\" fill=\"{shadow}\" stroke=\"{shadow}\" stroke-width=\"9\" stroke-linejoin=\"round\" opacity=\".35\" filter=\"url(#{id}-sh)\"/>").expect("write to String");
                write!(body, "<path d=\"{head}\" fill=\"#fff\" stroke=\"#fff\" stroke-width=\"9\" stroke-linejoin=\"round\"/>").expect("write to String");
                write!(body, "<path d=\"{head}\" fill=\"{}\"/>", hex(pal.fur_flat))
                    .expect("write to String");
                write!(body, "<g clip-path=\"url(#{id}-hd)\">").expect("write to String");
                if let Some(color) = marking {
                    body.push_str(&markings_markup(&hex(color)));
                }
                let (shade, shine) = if pal.light {
                    ("0.1", "0.35")
                } else {
                    ("0.22", "0.12")
                };
                write!(body, "<ellipse cx=\"50\" cy=\"108\" rx=\"48\" ry=\"30\" opacity=\"{shade}\"/><ellipse cx=\"36\" cy=\"24\" rx=\"16\" ry=\"9\" transform=\"rotate(-25 36 24)\" fill=\"#fff\" opacity=\"{shine}\"/></g>").expect("write to String");
            }
            Style::Ink => {
                let ink = hex(pal.eye[0]);
                write!(body, "<path d=\"{head}\" fill=\"{}\"/>", hex(pal.fur_flat))
                    .expect("write to String");
                if let Some(color) = marking.filter(|_| self.m.pattern.solid_in_ink()) {
                    self.def(clip_head.clone());
                    write!(
                        body,
                        "<g clip-path=\"url(#{id}-hd)\">{}</g>",
                        markings_markup(&hex(color))
                    )
                    .expect("write to String");
                } else if marking.is_some() {
                    self.def(clip_head.clone());
                    self.def(format!("<pattern id=\"{id}-ht\" width=\"3\" height=\"3\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(40)\"><path d=\"M0 0V3\" stroke=\"{ink}\"/></pattern>"));
                    let fill = if self.m.pattern.inked() {
                        ink.clone()
                    } else {
                        format!("url(#{id}-ht)")
                    };
                    write!(
                        body,
                        "<g clip-path=\"url(#{id}-hd)\" opacity=\".9\">{}</g>",
                        markings_markup(&fill)
                    )
                    .expect("write to String");
                }
                write!(body, "<path d=\"{head}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"2.2\" stroke-linejoin=\"round\"/>").expect("write to String");
            }
            Style::Clay => {
                let (hi, lo, mid) = (hex(pal.clay[0]), hex(pal.clay[1]), hex(pal.fur_flat));
                let (inner, rim, gloss) = if pal.light {
                    ("0.18", "0.55", "0.7")
                } else {
                    ("0.35", "0.3", "0.35")
                };
                self.def(format!(
                    "<radialGradient id=\"{id}-fur\" gradientUnits=\"userSpaceOnUse\" cx=\"40\" cy=\"38\" r=\"58\"><stop offset=\"0\" stop-color=\"{hi}\"/><stop offset=\".55\" stop-color=\"{mid}\"/><stop offset=\"1\" stop-color=\"{lo}\"/></radialGradient>\
                     <filter id=\"{id}-sh\" x=\"-30%\" y=\"-30%\" width=\"160%\" height=\"160%\"><feGaussianBlur stdDeviation=\"3\"/></filter>\
                     <filter id=\"{id}-in\"><feGaussianBlur stdDeviation=\"2.2\"/></filter>"
                ));
                self.def(clip_head.clone());
                write!(body, "<ellipse cx=\"52\" cy=\"94\" rx=\"34\" ry=\"5.5\" fill=\"{}\" opacity=\".55\" filter=\"url(#{id}-sh)\"/>", hex(pal.shadow)).expect("write to String");
                write!(
                    body,
                    "<path d=\"{head}\" fill=\"url(#{id}-fur)\"/><g clip-path=\"url(#{id}-hd)\">"
                )
                .expect("write to String");
                if let Some(color) = marking {
                    body.push_str(&markings_markup(&hex(color)));
                }
                write!(body, "<path d=\"{head}\" fill=\"none\" stroke=\"#000\" stroke-opacity=\"{inner}\" stroke-width=\"6\" filter=\"url(#{id}-in)\" transform=\"translate(0 -1.5)\"/><path d=\"{head}\" fill=\"none\" stroke=\"#fff\" stroke-opacity=\"{rim}\" stroke-width=\"3\" filter=\"url(#{id}-in)\" transform=\"translate(1.5 3)\"/><ellipse cx=\"35\" cy=\"35\" rx=\"9\" ry=\"5\" transform=\"rotate(-30 35 35)\" fill=\"#fff\" opacity=\"{gloss}\" filter=\"url(#{id}-in)\"/></g>").expect("write to String");
            }
            Style::Pixel => unreachable!("pixel style is rendered by the pixel module"),
        }

        for item in &self.fig.behind {
            body.push_str(&self.item(item));
        }
        let animate = o.animate && self.fig.blinkable;
        if animate {
            write!(body, "<g class=\"{id}-b\">").expect("write to String");
        }
        for (i, eye) in self.fig.eyes.iter().enumerate() {
            let markup: String = eye.iter().map(|item| self.item(item)).collect();
            match &self.fig.lids[i] {
                Some(lid) => {
                    self.def(format!(
                        "<clipPath id=\"{id}-l{i}\"><path d=\"{}\"/></clipPath>",
                        lid.d()
                    ));
                    write!(body, "<g clip-path=\"url(#{id}-l{i})\">{markup}</g>")
                        .expect("write to String");
                }
                None => body.push_str(&markup),
            }
        }
        if animate {
            body.push_str("</g>");
        }
        for item in &self.fig.front {
            body.push_str(&self.item(item));
        }
        body.push_str("</g>");

        let clip = matches!(o.background, Background::Rounded | Background::Circle);
        if clip {
            let shape = frame_shape(o.background, "").expect("rounded and circle have a frame");
            self.def(format!("<clipPath id=\"{id}-fr\">{shape}</clipPath>"));
        }

        let mut out = open_svg(o, "0 0 100 100");
        if !self.defs.is_empty() {
            write!(out, "<defs>{}</defs>", self.defs).expect("write to String");
        }
        if animate {
            write!(
                out,
                "<style>@media (prefers-reduced-motion:no-preference){{.{id}-b{{transform-box:fill-box;transform-origin:center;animation:{id}-k {}s {}s infinite}}}}@keyframes {id}-k{{0%,93%,100%{{transform:scaleY(1)}}96.5%{{transform:scaleY(.1)}}}}</style>",
                n(self.m.blink_period),
                n(self.m.blink_delay)
            )
            .expect("write to String");
        }
        if clip {
            write!(out, "<g clip-path=\"url(#{id}-fr)\">{body}</g>").expect("write to String");
        } else {
            out.push_str(&body);
        }
        out.push_str("</svg>");
        out
    }

    fn rig(mut self) -> String {
        let id = self.id.clone();
        let o = self.o;
        let pal = self.pal;
        let fig = self.fig;
        let head = fig.head.d();
        let skull = fig.rig.skull.d();
        let roles = self.roles();

        if self.gradient_eyes() {
            if roles.contains(&Role::Eye) {
                let markup = self.eye_gradient("eye", pal.eye);
                self.def(markup);
            }
            if roles.contains(&Role::Sclera) {
                let markup = self.eye_gradient("sc", pal.sclera);
                self.def(markup);
            }
            for (i, iris) in pal.iris.iter().enumerate() {
                if roles.contains(&Role::Iris(i)) {
                    let markup = self.eye_gradient(&format!("ir{i}"), *iris);
                    self.def(markup);
                }
            }
        }
        if roles.contains(&Role::Blush) && self.soft() {
            self.def(format!("<filter id=\"{id}-bl\" x=\"-50%\" y=\"-50%\" width=\"200%\" height=\"200%\"><feGaussianBlur stdDeviation=\".9\"/></filter>"));
        }
        self.def(format!(
            "<clipPath id=\"{id}-sk\"><path d=\"{skull}\"/></clipPath>"
        ));
        for (i, ear) in fig.rig.ears.iter().enumerate() {
            self.def(format!(
                "<clipPath id=\"{id}-ea{i}\"><path d=\"{}\"/></clipPath>",
                ear.d()
            ));
        }

        let flat = hex(pal.fur_flat);
        let lid_fills: Vec<String> = match o.style {
            Style::Glow => {
                let (light, top, bottom) = (pal.light, hex(pal.fur[0]), hex(pal.fur[1]));
                let glow = hex(pal.glow);
                let ga = n(pal.glow_alpha);
                let (gx, gy, gr) = if light { (38, 28, 48) } else { (50, 100, 58) };
                self.def(format!(
                    "<linearGradient id=\"{id}-fur\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"12\" x2=\"0\" y2=\"92\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\".45\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient>\
                     <radialGradient id=\"{id}-lt\" gradientUnits=\"userSpaceOnUse\" cx=\"{gx}\" cy=\"{gy}\" r=\"{gr}\"><stop offset=\"0\" stop-color=\"{glow}\" stop-opacity=\"{ga}\"/><stop offset=\"1\" stop-color=\"{glow}\" stop-opacity=\"0\"/></radialGradient>\
                     <filter id=\"{id}-sh\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"2.4\"/></filter>"
                ));
                vec![format!("url(#{id}-fur)"), format!("url(#{id}-lt)")]
            }
            Style::Clay => {
                let (hi, lo, mid) = (hex(pal.clay[0]), hex(pal.clay[1]), hex(pal.fur_flat));
                self.def(format!(
                    "<radialGradient id=\"{id}-fur\" gradientUnits=\"userSpaceOnUse\" cx=\"40\" cy=\"38\" r=\"58\"><stop offset=\"0\" stop-color=\"{hi}\"/><stop offset=\".55\" stop-color=\"{mid}\"/><stop offset=\"1\" stop-color=\"{lo}\"/></radialGradient>\
                     <filter id=\"{id}-sh\" x=\"-30%\" y=\"-30%\" width=\"160%\" height=\"160%\"><feGaussianBlur stdDeviation=\"3\"/></filter>\
                     <filter id=\"{id}-in\"><feGaussianBlur stdDeviation=\"2.2\"/></filter>"
                ));
                vec![format!("url(#{id}-fur)")]
            }
            Style::Sticker => {
                self.def(format!("<filter id=\"{id}-sh\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"1.6\"/></filter>"));
                vec![flat.clone()]
            }
            Style::Ink | Style::Pixel => {
                let ink = hex(pal.eye[0]);
                self.def(format!("<pattern id=\"{id}-ht\" width=\"3\" height=\"3\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(40)\"><path d=\"M0 0V3\" stroke=\"{ink}\"/></pattern>"));
                vec![flat.clone()]
            }
        };
        let marking = pal.marking.filter(|_| !fig.markings.is_empty());
        let markings = |fill: &str| -> String {
            fig.markings
                .iter()
                .map(|prim| prim.svg(&format!(" fill=\"{fill}\"")))
                .collect()
        };
        let surface = |d: &str, clip: &str, skull: bool| -> String {
            let mut out = String::new();
            match o.style {
                Style::Glow => {
                    write!(
                        out,
                        "<path d=\"{d}\" fill=\"{}\"/><path d=\"{d}\" fill=\"{}\"/>",
                        lid_fills[0], lid_fills[1]
                    )
                    .expect("write to String");
                    if let Some(color) = marking {
                        write!(
                            out,
                            "<g clip-path=\"url(#{clip})\">{}</g>",
                            markings(&hex(color))
                        )
                        .expect("write to String");
                    }
                }
                Style::Sticker => {
                    write!(
                        out,
                        "<path d=\"{d}\" fill=\"{flat}\"/><g clip-path=\"url(#{clip})\">"
                    )
                    .expect("write to String");
                    if let Some(color) = marking {
                        out.push_str(&markings(&hex(color)));
                    }
                    if skull {
                        let (shade, shine) = if pal.light {
                            ("0.1", "0.35")
                        } else {
                            ("0.22", "0.12")
                        };
                        write!(out, "<ellipse cx=\"50\" cy=\"108\" rx=\"48\" ry=\"30\" opacity=\"{shade}\"/><ellipse cx=\"36\" cy=\"24\" rx=\"16\" ry=\"9\" transform=\"rotate(-25 36 24)\" fill=\"#fff\" opacity=\"{shine}\"/>").expect("write to String");
                    }
                    out.push_str("</g>");
                }
                Style::Ink | Style::Pixel => {
                    write!(out, "<path d=\"{d}\" fill=\"{flat}\"/>").expect("write to String");
                    match marking {
                        Some(color) if self.m.pattern.solid_in_ink() => {
                            write!(
                                out,
                                "<g clip-path=\"url(#{clip})\">{}</g>",
                                markings(&hex(color))
                            )
                            .expect("write to String");
                        }
                        Some(_) => {
                            let fill = if self.m.pattern.inked() {
                                hex(pal.eye[0])
                            } else {
                                format!("url(#{id}-ht)")
                            };
                            write!(
                                out,
                                "<g clip-path=\"url(#{clip})\" opacity=\".9\">{}</g>",
                                markings(&fill)
                            )
                            .expect("write to String");
                        }
                        None => {}
                    }
                }
                Style::Clay => {
                    let (inner, rim, gloss) = if pal.light {
                        ("0.18", "0.55", "0.7")
                    } else {
                        ("0.35", "0.3", "0.35")
                    };
                    write!(
                        out,
                        "<path d=\"{d}\" fill=\"{}\"/><g clip-path=\"url(#{clip})\">",
                        lid_fills[0]
                    )
                    .expect("write to String");
                    if let Some(color) = marking {
                        out.push_str(&markings(&hex(color)));
                    }
                    write!(out, "<path d=\"{head}\" fill=\"none\" stroke=\"#000\" stroke-opacity=\"{inner}\" stroke-width=\"6\" filter=\"url(#{id}-in)\" transform=\"translate(0 -1.5)\"/><path d=\"{head}\" fill=\"none\" stroke=\"#fff\" stroke-opacity=\"{rim}\" stroke-width=\"3\" filter=\"url(#{id}-in)\" transform=\"translate(1.5 3)\"/>").expect("write to String");
                    if skull {
                        write!(out, "<ellipse cx=\"35\" cy=\"35\" rx=\"9\" ry=\"5\" transform=\"rotate(-30 35 35)\" fill=\"#fff\" opacity=\"{gloss}\" filter=\"url(#{id}-in)\"/>").expect("write to String");
                    }
                    out.push_str("</g>");
                }
            }
            out
        };
        let ink_stroke = |d: &str| {
            format!(
                "<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                hex(pal.eye[0])
            )
        };
        let ear_tag = |i: usize| {
            let (pivot, inner) = (fig.rig.pivots[i], fig.rig.inner_pivots[i]);
            format!(
                "<g data-part=\"ear\" data-side=\"{i}\" data-x=\"{}\" data-y=\"{}\" data-ix=\"{}\" data-iy=\"{}\">",
                n(pivot.x),
                n(pivot.y),
                n(inner.x),
                n(inner.y)
            )
        };

        let mut body = String::new();
        body.push_str(&self.background());
        let scale = fit(self.m, o);
        let (tx, ty) = (50.0 * (1.0 - scale), 54.0 * (1.0 - scale));
        write!(
            body,
            "<g transform=\"translate({} {}) scale({})\"><g data-part=\"body\">",
            n(tx),
            n(ty),
            n(scale)
        )
        .expect("write to String");
        match o.style {
            Style::Glow => write!(body, "<path data-part=\"shadow\" d=\"{head}\" transform=\"translate(0 2.6)\" fill=\"{}\" opacity=\".4\" filter=\"url(#{id}-sh)\"/>", hex(pal.shadow)).expect("write to String"),
            Style::Sticker => {
                let shadow = hex(pal.shadow);
                write!(body, "<path data-part=\"shadow\" d=\"{head}\" transform=\"translate(0 2.5)\" fill=\"{shadow}\" stroke=\"{shadow}\" stroke-width=\"9\" stroke-linejoin=\"round\" opacity=\".35\" filter=\"url(#{id}-sh)\"/>").expect("write to String");
            }
            Style::Clay => write!(body, "<ellipse data-part=\"shadow\" cx=\"52\" cy=\"94\" rx=\"34\" ry=\"5.5\" fill=\"{}\" opacity=\".55\" filter=\"url(#{id}-sh)\"/>", hex(pal.shadow)).expect("write to String"),
            Style::Ink | Style::Pixel => {}
        }
        body.push_str("<g data-part=\"head\">");
        if o.style == Style::Sticker {
            for (i, ear) in fig.rig.ears.iter().enumerate() {
                write!(body, "{}<path d=\"{}\" fill=\"#fff\" stroke=\"#fff\" stroke-width=\"9\" stroke-linejoin=\"round\"/></g>", ear_tag(i), ear.d()).expect("write to String");
            }
            write!(body, "<path d=\"{skull}\" fill=\"#fff\" stroke=\"#fff\" stroke-width=\"9\" stroke-linejoin=\"round\"/>").expect("write to String");
        }
        for (i, ear) in fig.rig.ears.iter().enumerate() {
            body.push_str(&ear_tag(i));
            body.push_str(&surface(&ear.d(), &format!("{id}-ea{i}"), false));
            if matches!(o.style, Style::Ink) {
                body.push_str(&ink_stroke(&fig.rig.ear_outlines[i].d()));
            }
            body.push_str("</g>");
        }
        body.push_str(&surface(&skull, &format!("{id}-sk"), true));
        if matches!(o.style, Style::Ink) {
            body.push_str(&ink_stroke(&fig.rig.skull_outline.d()));
        }
        body.push_str("<g data-part=\"face\">");
        for side in 0..2 {
            let whiskers: String = fig
                .behind
                .iter()
                .filter(|item| item.role == Role::Whisker)
                .filter(|item| (item_x(item) < 50.0) == (side == 0))
                .map(|item| self.item(item))
                .collect();
            if !whiskers.is_empty() {
                write!(
                    body,
                    "<g data-part=\"whiskers\" data-side=\"{side}\">{whiskers}</g>"
                )
                .expect("write to String");
            }
        }
        let blush: String = fig
            .behind
            .iter()
            .filter(|item| item.role == Role::Blush)
            .map(|item| self.item(item))
            .collect();
        write!(body, "<g data-part=\"blush\">{blush}</g>").expect("write to String");
        let inner = |role: Role| {
            matches!(role, Role::Pupil | Role::Slit)
                || (role == Role::Highlight && self.m.eyes == crate::traits::EyeStyle::Pupil)
        };
        for (i, eye) in fig.eyes.iter().enumerate() {
            let Some(Prim::Ellipse { c, rx, ry, rot }) = eye.first().map(|item| item.prim.clone())
            else {
                continue;
            };
            let shape = Prim::Ellipse { c, rx, ry, rot }.svg("");
            let wider = Prim::Ellipse {
                c,
                rx: rx + 1.0,
                ry: ry + 1.0,
                rot,
            }
            .svg("");
            self.def(format!(
                "<clipPath id=\"{id}-e{i}\">{shape}</clipPath><clipPath id=\"{id}-l{i}\">{wider}</clipPath>"
            ));
            write!(
                body,
                "<g data-part=\"eye\" data-side=\"{i}\" data-x=\"{}\" data-y=\"{}\" data-rx=\"{}\" data-ry=\"{}\"><g data-part=\"look\">",
                n(c.x),
                n(c.y),
                n(rx),
                n(ry)
            )
            .expect("write to String");
            for item in eye.iter().filter(|item| !inner(item.role)) {
                body.push_str(&self.item(item));
            }
            let pupil: String = eye
                .iter()
                .filter(|item| inner(item.role))
                .map(|item| self.item(item))
                .collect();
            if !pupil.is_empty() {
                write!(
                    body,
                    "<g data-part=\"pupil\" clip-path=\"url(#{id}-e{i})\">{pupil}</g>"
                )
                .expect("write to String");
            }
            write!(body, "<g clip-path=\"url(#{id}-l{i})\">").expect("write to String");
            for part in ["lid", "lid-low"] {
                for fill in &lid_fills {
                    write!(body, "<path data-part=\"{part}\" fill=\"{fill}\"/>")
                        .expect("write to String");
                }
            }
            write!(
                body,
                "</g><path data-part=\"lash\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.7\" stroke-linecap=\"round\" opacity=\"0\"/></g></g>",
                hex(pal.eye[0])
            )
            .expect("write to String");
        }
        let nose: String = fig
            .front
            .iter()
            .filter(|item| item.role == Role::Nose)
            .map(|item| self.item(item))
            .collect();
        write!(body, "<g data-part=\"nose\">{nose}</g>").expect("write to String");
        let mouth: String = fig
            .front
            .iter()
            .filter(|item| {
                matches!(
                    item.role,
                    Role::MouthLine | Role::MouthInside | Role::Tongue | Role::Fang
                )
            })
            .map(|item| self.item(item))
            .collect();
        write!(body, "<g data-part=\"mouth\">{mouth}</g>").expect("write to String");
        self.def(format!(
            "<clipPath id=\"{id}-mc\"><path data-part=\"mouth-shape\"/></clipPath>"
        ));
        write!(
            body,
            "<g data-part=\"talk\" opacity=\"0\"><path data-part=\"mouth-shape\" fill=\"{}\"/><ellipse data-part=\"tongue\" clip-path=\"url(#{id}-mc)\" cx=\"50\" cy=\"76\" rx=\"3.4\" ry=\"2.6\" fill=\"{}\"/><path data-part=\"mouth-shape\" fill=\"none\" stroke=\"{}\" stroke-width=\".9\" stroke-linejoin=\"round\"/></g><path data-part=\"mouth-line\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.15\" stroke-linecap=\"round\" opacity=\"0\"/>",
            hex(pal.mouth_inside),
            hex(pal.tongue),
            hex(pal.mouth_line),
            hex(pal.mouth_line)
        )
        .expect("write to String");
        write!(
            body,
            "</g></g></g></g><g data-part=\"overlay\" data-zz=\"{}\"></g>",
            hex(pal.zz)
        )
        .expect("write to String");

        let clip = matches!(o.background, Background::Rounded | Background::Circle);
        if clip {
            let shape = frame_shape(o.background, "").expect("rounded and circle have a frame");
            self.def(format!("<clipPath id=\"{id}-fr\">{shape}</clipPath>"));
        }
        let mut out = open_svg(o, "0 0 100 100");
        out.insert_str(
            out.find(" viewBox").expect("svg has a viewBox"),
            " data-miautar=\"rig\"",
        );
        write!(out, "<defs>{}</defs>", self.defs).expect("write to String");
        if clip {
            let (open, close) = body.split_at(
                body.rfind("<g data-part=\"overlay\"")
                    .expect("overlay is written"),
            );
            write!(out, "<g clip-path=\"url(#{id}-fr)\">{open}</g>{close}")
                .expect("write to String");
        } else {
            out.push_str(&body);
        }
        out.push_str("</svg>");
        out
    }

    fn background(&mut self) -> String {
        let o = self.o;
        let pal = self.pal;
        let id = self.id.clone();
        if o.background == Background::None {
            return String::new();
        }
        if pal.bg_custom {
            return frame_shape(o.background, &format!(" fill=\"{}\"", hex(pal.bg[0])))
                .unwrap_or_default();
        }
        let (top, bottom) = (hex(pal.bg[0]), hex(pal.bg[1]));
        match o.style {
            Style::Glow => {
                self.def(format!("<linearGradient id=\"{id}-bg\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient>"));
                frame_shape(o.background, &format!(" fill=\"url(#{id}-bg)\"")).unwrap_or_default()
            }
            Style::Clay => {
                let lifted = hex(pal.bg[0].with_l(pal.bg[0].l + 0.05));
                self.def(format!("<radialGradient id=\"{id}-bg\" cx=\".5\" cy=\".35\" r=\".75\"><stop offset=\"0\" stop-color=\"{lifted}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></radialGradient>"));
                frame_shape(o.background, &format!(" fill=\"url(#{id}-bg)\"")).unwrap_or_default()
            }
            Style::Sticker => {
                self.def(format!("<pattern id=\"{id}-dt\" width=\"8\" height=\"8\" patternUnits=\"userSpaceOnUse\"><circle cx=\"4\" cy=\"4\" r=\".9\" fill=\"{}\"/></pattern>", hex(pal.dots)));
                frame_shape(o.background, &format!(" fill=\"{top}\"")).unwrap_or_default()
                    + &frame_shape(o.background, &format!(" fill=\"url(#{id}-dt)\""))
                        .unwrap_or_default()
            }
            Style::Ink => {
                frame_shape(o.background, &format!(" fill=\"{top}\"")).unwrap_or_default()
                    + &Prim::circle(crate::geometry::p(50.0, 56.0), 40.0)
                        .svg(&format!(" fill=\"{bottom}\""))
            }
            Style::Pixel => String::new(),
        }
    }
}
