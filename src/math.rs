pub(crate) const PI: f64 = std::f64::consts::PI;
const TAU: f64 = 2.0 * PI;
const HALF_PI: f64 = PI / 2.0;
const QUARTER_PI: f64 = PI / 4.0;
const TAN_EIGHTH_PI: f64 = 0.414_213_562_373_095_03;
const LN2: f64 = std::f64::consts::LN_2;

pub(crate) fn round(x: f64) -> f64 {
    x.round()
}

pub(crate) fn rem_euclid(x: f64, m: f64) -> f64 {
    let r = x % m;
    if r < 0.0 { r + m } else { r }
}

pub(crate) fn to_radians(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

pub(crate) fn to_degrees(radians: f64) -> f64 {
    radians * (180.0 / PI)
}

pub(crate) fn hypot(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

fn sin_poly(x: f64) -> f64 {
    let x2 = x * x;
    x * (1.0
        + x2 * (-1.0 / 6.0
            + x2 * (1.0 / 120.0
                + x2 * (-1.0 / 5040.0
                    + x2 * (1.0 / 362_880.0
                        + x2 * (-1.0 / 39_916_800.0 + x2 * (1.0 / 6_227_020_800.0)))))))
}

fn cos_poly(x: f64) -> f64 {
    let x2 = x * x;
    1.0 + x2
        * (-1.0 / 2.0
            + x2 * (1.0 / 24.0
                + x2 * (-1.0 / 720.0
                    + x2 * (1.0 / 40_320.0
                        + x2 * (-1.0 / 3_628_800.0
                            + x2 * (1.0 / 479_001_600.0 + x2 * (-1.0 / 87_178_291_200.0)))))))
}

pub(crate) fn sin_cos(angle: f64) -> (f64, f64) {
    let turns = round(angle / TAU);
    let r = angle - turns * TAU;
    let quadrant = round(r / HALF_PI);
    let x = r - quadrant * HALF_PI;
    let (s, c) = (sin_poly(x), cos_poly(x));
    match rem_euclid(quadrant, 4.0) as u8 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

fn atan(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let a = x * sign;
    let (outer, t) = if a > 1.0 {
        (HALF_PI, -1.0 / a)
    } else {
        (0.0, a)
    };
    let (inner, u) = if t > TAN_EIGHTH_PI {
        (QUARTER_PI, (t - 1.0) / (t + 1.0))
    } else if t < -TAN_EIGHTH_PI {
        (-QUARTER_PI, (t + 1.0) / (1.0 - t))
    } else {
        (0.0, t)
    };
    let u2 = u * u;
    let mut term = u;
    let mut sum = u;
    for k in 1..=15 {
        term = -term * u2;
        sum += term / (2 * k + 1) as f64;
    }
    sign * (outer + (inner + sum))
}

pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    if x > 0.0 {
        atan(y / x)
    } else if x < 0.0 {
        if y >= 0.0 {
            atan(y / x) + PI
        } else {
            atan(y / x) - PI
        }
    } else if y > 0.0 {
        HALF_PI
    } else if y < 0.0 {
        -HALF_PI
    } else {
        0.0
    }
}

fn ln(x: f64) -> f64 {
    let mut m = x;
    let mut exponent = 0.0;
    while m >= 2.0 {
        m /= 2.0;
        exponent += 1.0;
    }
    while m < 1.0 {
        m *= 2.0;
        exponent -= 1.0;
    }
    let s = (m - 1.0) / (m + 1.0);
    let s2 = s * s;
    let mut term = s;
    let mut sum = s;
    for k in 1..=20 {
        term *= s2;
        sum += term / (2 * k + 1) as f64;
    }
    2.0 * sum + exponent * LN2
}

fn exp(x: f64) -> f64 {
    let k = round(x / LN2);
    let r = x - k * LN2;
    let mut term = 1.0;
    let mut sum = 1.0;
    for i in 1..=18 {
        term = term * r / i as f64;
        sum += term;
    }
    let mut n = k;
    while n > 0.5 {
        sum *= 2.0;
        n -= 1.0;
    }
    while n < -0.5 {
        sum /= 2.0;
        n += 1.0;
    }
    sum
}

pub(crate) fn pow(x: f64, y: f64) -> f64 {
    if x <= 0.0 { 0.0 } else { exp(y * ln(x)) }
}

pub(crate) fn cbrt(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let a = x * sign;
    let y = pow(a, 1.0 / 3.0);
    sign * (y - (y * y * y - a) / (3.0 * y * y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_math_tracks_the_platform_closely() {
        let mut angle = -20.0;
        while angle < 20.0 {
            let (s, c) = sin_cos(angle);
            assert!(
                (s - angle.sin()).abs() < 1e-12 && (c - angle.cos()).abs() < 1e-12,
                "{angle}"
            );
            angle += 0.0137;
        }
        for (y, x) in [
            (1.0, 2.0),
            (-3.0, 0.5),
            (0.2, -4.0),
            (-0.2, -4.0),
            (5.0, 0.0),
            (0.0, -1.0),
            (1e-9, 7.0),
        ] {
            assert!((atan2(y, x) - f64::atan2(y, x)).abs() < 1e-12, "{y} {x}");
        }
        let mut v = 0.0001;
        while v < 50.0 {
            assert!(
                (pow(v, 1.0 / 2.4) - v.powf(1.0 / 2.4)).abs() < 1e-12 * v.max(1.0),
                "{v}"
            );
            assert!(
                (pow(v, 2.4) - v.powf(2.4)).abs() < 1e-11 * v.powf(2.4).max(1.0),
                "{v}"
            );
            assert!((cbrt(v) - v.cbrt()).abs() < 1e-13 * v.max(1.0), "{v}");
            v *= 1.37;
        }
    }
}
