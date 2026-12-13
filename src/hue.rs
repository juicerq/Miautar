use std::sync::OnceLock;

use crate::color::Oklch;
use crate::options::named;

named!(Hue, UnknownHue, "hue", {
    Coral = "coral",
    Orange = "orange",
    Gold = "gold",
    Lime = "lime",
    Green = "green",
    Teal = "teal",
    Sky = "sky",
    Blue = "blue",
    Violet = "violet",
    Pink = "pink",
});

pub(crate) const TONES: usize = 256;

impl Hue {
    pub(crate) fn paint(self) -> Oklch {
        match self {
            Hue::Coral => Oklch::new(0.665, 0.205, 25.0),
            Hue::Orange => Oklch::new(0.725, 0.175, 52.0),
            Hue::Gold => Oklch::new(0.805, 0.16, 84.0),
            Hue::Lime => Oklch::new(0.755, 0.185, 132.0),
            Hue::Green => Oklch::new(0.665, 0.16, 157.0),
            Hue::Teal => Oklch::new(0.715, 0.125, 192.0),
            Hue::Sky => Oklch::new(0.69, 0.145, 236.0),
            Hue::Blue => Oklch::new(0.585, 0.205, 262.0),
            Hue::Violet => Oklch::new(0.61, 0.215, 292.0),
            Hue::Pink => Oklch::new(0.695, 0.195, 350.0),
        }
    }

    pub(crate) fn ink(self) -> Oklch {
        let paint = self.paint();
        if paint.l > 0.74 {
            Oklch::new(0.27, 0.06, paint.h - 14.0)
        } else {
            Oklch::new(0.983, 0.011, 84.6)
        }
    }

    pub(crate) fn relief(self) -> Oklch {
        self.paint().shifted(-0.3, 0.8)
    }

    pub(crate) fn backdrop(self) -> Oklch {
        Oklch::new(0.935, 0.04, self.paint().h)
    }

    pub(crate) fn ramp(self, faded: bool) -> &'static [[u8; 3]; TONES] {
        static RAMPS: [[OnceLock<[[u8; 3]; TONES]>; 2]; Hue::ALL.len()] =
            [const { [const { OnceLock::new() }; 2] }; Hue::ALL.len()];
        RAMPS[self as usize][usize::from(faded)].get_or_init(|| self.shades(faded))
    }

    fn shades(self, faded: bool) -> [[u8; 3]; TONES] {
        let paint = if faded {
            Oklch {
                l: 0.62,
                c: self.paint().c * 0.22,
                ..self.paint()
            }
        } else {
            self.paint()
        };
        let shadow = Oklch {
            h: paint.h
                + match self {
                    Hue::Gold => -22.0,
                    Hue::Sky | Hue::Blue | Hue::Violet | Hue::Pink => 6.0,
                    _ => -4.0,
                },
            ..paint
        };
        let stops = [
            (0.0, shadow.shifted(-0.2, 0.85)),
            (0.28, shadow.shifted(-0.095, 0.98)),
            (0.56, paint),
            (0.8, paint.shifted(0.055, 0.93)),
            (1.0, paint.shifted(0.17, 0.55)),
        ];
        let at = |t: f64| {
            let next = stops[1..4]
                .iter()
                .position(|(end, _)| t <= *end)
                .map_or(4, |i| i + 1);
            let ((start, from), (end, to)) = (stops[next - 1], stops[next]);
            from.blend(to, (t - start) / (end - start))
        };
        std::array::from_fn(|i| {
            const REACH: i32 = 10;
            let t = i as f64 / (TONES - 1) as f64;
            let mut sum = Oklch::new(0.0, 0.0, 0.0);
            for k in -REACH..=REACH {
                let sample = at((t + f64::from(k) * 0.012).clamp(0.0, 1.0));
                sum.l += sample.l;
                sum.c += sample.c;
                sum.h += sample.h;
            }
            let count = f64::from(2 * REACH + 1);
            Oklch::new(sum.l / count, sum.c / count, sum.h / count).rgb()
        })
    }
}
