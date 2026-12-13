use std::fmt::Write;

use crate::color::{Color, Oklch};
use crate::eyes;
use crate::geometry::{P, n, p};
use crate::image;
use crate::miautar::Miautar;
use crate::options::{Background, Expression, Options};
use crate::relief::EXTENT;
use crate::stance::{Scale, Stance};

const BOX: &str = "viewBox=\"0 0 100 100\"";
const CENTRED: &str = "viewBox=\"-50 -50 100 100\"";

pub(crate) fn svg(m: &Miautar, o: &Options) -> String {
    let figure = Figure::new(m, o);
    let e = o.expression;
    let id = figure.id.as_str();
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" {BOX}");
    if let Some(size) = o.size {
        write!(out, " width=\"{size}\" height=\"{size}\"").expect("write to String");
    }
    match &o.title {
        Some(title) => {
            let title = escape(title);
            write!(out, " role=\"img\"><title>{title}</title>").expect("write to String");
        }
        None => out.push_str(" aria-hidden=\"true\">"),
    }
    out.push_str(&backdrop(m, o));
    if !figure.scale.small {
        if e != Expression::Sad {
            out.push_str(&figure.glow());
        }
        out.push_str(&figure.shade());
    }
    if e == Expression::Thinking {
        out.extend((0..3).map(|i| figure.ball(i)));
    }
    let mut face = eyes::draw(m, figure.scale, e);
    if o.animate {
        write!(
            out,
            "<style>@media (prefers-reduced-motion:no-preference){{.{id}-b{{transform-box:fill-box;transform-origin:center;animation:{id}-k {}s {}s infinite}}}}@keyframes {id}-k{{0%,95%,100%{{transform:scaleY(1)}}97.5%{{transform:scaleY(.12)}}}}</style>",
            n(5.2 * m.pace),
            n(-5.0 * m.phase)
        )
        .expect("write to String");
        face = format!("<g class=\"{id}-b\">{face}</g>");
    }
    write!(
        out,
        "<g transform=\"{}\">{}{face}</g>",
        Stance::new(m, figure.scale, e).svg(),
        figure.body(e == Expression::Sad)
    )
    .expect("write to String");
    if e == Expression::Listening {
        out.push_str(&figure.ticks());
    }
    out.push_str("</svg>");
    out
}

pub(crate) fn rig(m: &Miautar, o: &Options) -> String {
    let figure = Figure::new(m, o);
    let (x, y) = eyes::anchor(m, figure.scale);
    let ticks = figure.ticks_anchor();
    let mut out = format!(
        "--phase:{};--pace:{};--side:{};--foot:50% {}%;--face:{}% {}%;--ticks:{}% {}%",
        n(m.phase),
        n(m.pace),
        n(m.side),
        n(figure.scale.foot),
        n(50.0 + x),
        n(50.0 + y),
        n(ticks.x),
        n(ticks.y)
    );
    for e in Expression::ALL {
        let stance = Stance::new(m, figure.scale, e).css();
        write!(out, ";--{e}:{stance}").expect("write to String");
    }
    out.push('\n');
    let drawn = |class: &str, view: &str, content: &str| {
        format!("<svg class=\"{class}\" {view}>{content}</svg>")
    };
    let layer = |class: &str, content: &str| drawn(class, BOX, content);
    let centred = |class: &str, content: &str| drawn(class, CENTRED, content);
    if o.background != Background::None {
        out.push_str(&layer("backdrop", &backdrop(m, o)));
    }
    if !figure.scale.small {
        out.push_str(&layer("glow", &figure.glow()));
        out.push_str(&layer("shade", &figure.shade()));
    }
    for i in 0..3 {
        out.push_str(&layer(&format!("ball on-thinking n{i}"), &figure.ball(i)));
    }
    write!(
        out,
        "<div class=\"hop\"><div class=\"lift\"><div class=\"stance\">{}{}<div class=\"gaze\"><div class=\"face\">",
        centred("body", &figure.body(false)),
        centred("body on-sad", &figure.body(true)),
    )
    .expect("write to String");
    for e in Expression::ALL {
        let eyes = eyes::draw(m, figure.scale, e);
        out.push_str(&centred(&format!("eyes on-{e}"), &eyes));
    }
    out.push_str("</div></div></div></div></div>");
    out.push_str(&layer("ticks on-listening", &figure.ticks()));
    out
}

struct Figure<'a> {
    m: &'a Miautar,
    scale: Scale,
    id: String,
    dark: bool,
}

impl<'a> Figure<'a> {
    fn new(m: &'a Miautar, o: &Options) -> Self {
        Self {
            m,
            scale: Scale::of(o.size),
            id: id(m, o),
            dark: o.background_color.is_some_and(Color::is_dark),
        }
    }

    fn body(&self, faded: bool) -> String {
        const INSET: f64 = 0.982;
        let id = format!("{}-{}", self.id, if faded { "f" } else { "c" });
        format!(
            "<clipPath id=\"{id}\"><path d=\"{}\"/></clipPath><image clip-path=\"url(#{id})\" x=\"-{EXTENT}\" y=\"-{EXTENT}\" width=\"{w}\" height=\"{w}\" href=\"{}\"/>",
            outline(&self.m.shape.form().outline, INSET),
            image::data_uri(self.m.shape, self.m.hue, faded),
            w = EXTENT * 2.0,
        )
    }

    fn shade(&self) -> String {
        let opacity = if self.dark { 0.75 } else { 0.34 };
        self.pool("shade", "#141218", 42.0, 5.0, opacity)
    }

    fn glow(&self) -> String {
        let opacity = if self.dark { 0.3 } else { 0.1 };
        self.pool("glow", &self.m.hue.paint().hex(), 46.0, 8.5, opacity)
    }

    fn pool(&self, part: &str, color: &str, rx: f64, ry: f64, opacity: f64) -> String {
        format!(
            "<radialGradient id=\"{id}-{part}\"><stop stop-color=\"{color}\"/><stop offset=\".48\" stop-color=\"{color}\" stop-opacity=\".42\"/><stop offset=\"1\" stop-color=\"{color}\" stop-opacity=\"0\"/></radialGradient><ellipse cx=\"50\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"url(#{id}-{part})\" opacity=\"{opacity}\"/>",
            n(100.0 - ry),
            n(rx),
            n(ry),
            id = self.id,
        )
    }

    fn ball(&self, index: usize) -> String {
        let paint = self.m.hue.paint();
        let radius = if self.scale.small { 8.0 } else { 6.2 };
        let x = 50.0 + (index as f64 - 1.0) * radius * 3.0;
        let y = radius + 7.0;
        if self.scale.small {
            return circle(x, y, radius, &paint.hex());
        }
        let id = format!("{}-{index}", self.id);
        format!(
            "<radialGradient id=\"{id}\" cx=\".36\" cy=\".28\" r=\".75\"><stop stop-color=\"{}\"/><stop offset=\".55\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></radialGradient>{}",
            paint.shifted(0.12, 0.7).hex(),
            paint.hex(),
            paint.shifted(-0.12, 1.0).hex(),
            circle(x, y, radius, &format!("url(#{id})"))
        )
    }

    fn ticks_anchor(&self) -> P {
        if self.scale.small {
            p(60.0, 40.0)
        } else {
            p(71.0, 27.0)
        }
    }

    fn ticks(&self) -> String {
        let at = self.ticks_anchor();
        let (turns, start, ends, width) = if self.scale.small {
            ([-4, 38, 80], 20.0, [33.0, 36.0, 33.0], 7.0)
        } else {
            ([6, 38, 70], 10.0, [19.0, 22.0, 19.0], 4.2)
        };
        let strokes: String = turns
            .iter()
            .zip(ends)
            .map(|(turn, end)| {
                format!(
                    "<path d=\"M0 -{}V-{}\" transform=\"rotate({turn})\"/>",
                    n(start),
                    n(end)
                )
            })
            .collect();
        format!(
            "<g transform=\"translate({} {})\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\">{strokes}</g>",
            n(at.x),
            n(at.y),
            self.m.hue.paint().hex(),
            n(width)
        )
    }
}

fn circle(x: f64, y: f64, radius: f64, fill: &str) -> String {
    format!(
        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{fill}\"/>",
        n(x),
        n(y),
        n(radius)
    )
}

fn outline(points: &[P], scale: f64) -> String {
    let mut d = String::from("M");
    for (i, point) in points.iter().enumerate() {
        let lead = if i == 0 { "" } else { " " };
        write!(d, "{lead}{} {}", n(point.x * scale), n(point.y * scale)).expect("write to String");
    }
    d + "Z"
}

fn backdrop(m: &Miautar, o: &Options) -> String {
    let fill = o
        .background_color
        .map_or_else(|| Oklch::hex(m.hue.backdrop()), Color::to_hex);
    match o.background {
        Background::None => String::new(),
        Background::Square => format!("<rect width=\"100\" height=\"100\" fill=\"{fill}\"/>"),
        Background::Rounded => {
            format!("<rect width=\"100\" height=\"100\" rx=\"22\" fill=\"{fill}\"/>")
        }
        Background::Circle => circle(50.0, 50.0, 50.0, &fill),
    }
}

fn escape(text: &str) -> String {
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

fn id(m: &Miautar, o: &Options) -> String {
    match &o.id_prefix {
        None => format!("m{:08x}-{}-{}", m.digest as u32, m.shape, m.hue),
        Some(custom) => {
            let clean: String = custom
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if clean.starts_with(|c: char| c.is_ascii_alphabetic()) {
                clean
            } else {
                format!("m{clean}")
            }
        }
    }
}
