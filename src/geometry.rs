use crate::math::round;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct P {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

pub(crate) const fn p(x: f64, y: f64) -> P {
    P { x, y }
}

pub(crate) fn n(value: f64) -> String {
    let hundredths = round(value * 100.0);
    if hundredths == 0.0 {
        return "0".to_string();
    }
    let magnitude = hundredths.abs() as u64;
    let sign = if hundredths < 0.0 { "-" } else { "" };
    let (whole, cents) = (magnitude / 100, magnitude % 100);
    match (cents, cents % 10) {
        (0, _) => format!("{sign}{whole}"),
        (_, 0) => format!("{sign}{whole}.{}", cents / 10),
        _ => format!("{sign}{whole}.{cents:02}"),
    }
}
