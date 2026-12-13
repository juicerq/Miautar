use std::sync::OnceLock;

use crate::hue::Hue;
use crate::relief::{GRID, tones};
use crate::shape::Shape;

pub(crate) fn data_uri(shape: Shape, hue: Hue, faded: bool) -> String {
    let size = (GRID as u32).to_be_bytes();
    let header = [&size[..], &size[..], &[8, 3, 0, 0, 0]].concat();
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut png, b"IHDR", &header);
    chunk(&mut png, b"PLTE", hue.ramp(faded).as_flattened());
    chunk(&mut png, b"IDAT", pixels(shape));
    chunk(&mut png, b"IEND", &[]);
    format!("data:image/png;base64,{}", base64(&png))
}

fn pixels(shape: Shape) -> &'static [u8] {
    static PIXELS: [OnceLock<Vec<u8>>; Shape::ALL.len()] =
        [const { OnceLock::new() }; Shape::ALL.len()];
    PIXELS[shape as usize].get_or_init(|| {
        const DIFFERENCE_FROM_ABOVE: u8 = 2;
        let shades = tones(shape);
        let mut above = &[0; GRID][..];
        let mut rows = Vec::with_capacity(GRID * (GRID + 1));
        for row in shades.as_chunks::<GRID>().0 {
            rows.push(DIFFERENCE_FROM_ABOVE);
            rows.extend(row.iter().zip(above).map(|(a, b)| a.wrapping_sub(*b)));
            above = row;
        }
        miniz_oxide::deflate::compress_to_vec_zlib(&rows, 6)
    })
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend((data.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend(kind);
    png.extend(data);
    let mut crc = u32::MAX;
    for byte in &png[start..] {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    png.extend((!crc).to_be_bytes());
}

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let bits = group
            .iter()
            .enumerate()
            .fold(0, |bits, (i, b)| bits | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= group.len() {
                out.push(DIGITS[(bits >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
