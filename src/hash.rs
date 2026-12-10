const SPACE: &[char] = &[
    '\u{9}', '\u{a}', '\u{b}', '\u{c}', '\u{d}', '\u{20}', '\u{85}', '\u{a0}', '\u{1680}',
    '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}',
    '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
    '\u{feff}',
];

#[cfg(feature = "nfc")]
pub fn normalize_name(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    name.nfc()
        .collect::<String>()
        .trim_matches(SPACE)
        .to_lowercase()
}

#[cfg(not(feature = "nfc"))]
pub fn normalize_name(name: &str) -> String {
    name.trim_matches(SPACE).to_lowercase()
}

const SEPARATOR: u8 = 0xff;

fn feed(mut state: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        state = (state ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
        state = state.rotate_left(23).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
    state
}

fn finalize(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Seed(u64);

impl Seed {
    pub(crate) fn new(seed: &str) -> Self {
        Self::from_bytes(seed.as_bytes())
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> Self {
        Self(feed(0x6a09_e667_f3bc_c908 ^ bytes.len() as u64, bytes))
    }

    pub(crate) fn unit(self, key: &str) -> f64 {
        let h = finalize(feed(feed(self.0, &[SEPARATOR]), key.as_bytes()));
        (h >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(crate) fn digest(self) -> u64 {
        finalize(self.0)
    }
}
