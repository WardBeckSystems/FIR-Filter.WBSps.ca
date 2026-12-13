// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M404F's imports: coefficients as text, a WAV file, and the base64 a WAV comes in from the face.
//!
//! Why a separate file: reading files is one job, apart from the convolution (lib.rs).

/// Gives the numbers of `text`: apart by spaces, tabs, commas, semicolons or lines; `#` or `;` to the end of a line
/// is a comment. Why: coefficients come as a column, a row, or a list from a measuring tool.
pub fn parse_text(text: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split(['#']).next().unwrap_or("");
        for w in line.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|w| !w.is_empty()) {
            out.push(w.parse::<f64>().map_err(|_| format!("'{w}' is not a number"))?);
            if out.len() > crate::MAX_TAPS {
                return Err(format!("more than {} coefficients", crate::MAX_TAPS));
            }
        }
    }
    Ok(out)
}

/// Gives the little-endian integer of `b` (1 … 4 bytes). Why: the WAV header and its samples.
fn le(b: &[u8]) -> u32 {
    b.iter().rev().fold(0u32, |a, v| (a << 8) | *v as u32)
}

/// Gives the first channel of a WAV file as coefficients: PCM 16 / 24 / 32 bit (scaled to ±1) or float 32 / 64.
/// Why: an impulse response is often a WAV file.
pub fn parse_wav(b: &[u8]) -> Result<Vec<f64>, String> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let (mut fmt, mut data): (Option<(u32, usize, usize)>, Option<&[u8]>) = (None, None);
    let mut at = 12;
    while at + 8 <= b.len() {
        let id = &b[at..at + 4];
        let len = le(&b[at + 4..at + 8]) as usize;
        let body = &b[at + 8..(at + 8 + len).min(b.len())];
        if id == b"fmt " && body.len() >= 16 {
            let mut tag = le(&body[0..2]);
            if tag == 0xFFFE && body.len() >= 26 {
                tag = le(&body[24..26]); // the extensible format's sub format
            }
            fmt = Some((tag, le(&body[2..4]) as usize, le(&body[14..16]) as usize));
        } else if id == b"data" {
            data = Some(body);
        }
        at += 8 + len + (len & 1);
    }
    let (tag, ch, bits) = fmt.ok_or("the WAV has no fmt chunk")?;
    let data = data.ok_or("the WAV has no data chunk")?;
    let bytes = bits / 8;
    if ch == 0 || !matches!((tag, bits), (1, 16) | (1, 24) | (1, 32) | (3, 32) | (3, 64)) {
        return Err(format!("WAV format {tag}, {bits} bit: PCM 16 / 24 / 32 or float 32 / 64 only"));
    }
    let frame = bytes * ch;
    let n = data.len() / frame;
    if n > crate::MAX_TAPS {
        return Err(format!("the WAV has {n} samples (at most {})", crate::MAX_TAPS));
    }
    Ok((0..n)
        .map(|i| {
            let s = &data[i * frame..i * frame + bytes];
            match (tag, bits) {
                (3, 32) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f64,
                (3, _) => f64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]),
                _ => {
                    let shift = 32 - bits as u32;
                    ((le(s) << shift) as i32 >> shift) as f64 / (1u64 << (bits - 1)) as f64
                }
            }
        })
        .collect())
}

/// Gives the bytes of base64 `text` (the standard alphabet; padding, spaces and a data: URL prefix allowed).
/// Why: the face sends a WAV file inside JSON.
pub fn base64(text: &str) -> Result<Vec<u8>, String> {
    let text = text.rsplit_once(',').map_or(text, |(head, rest)| if head.starts_with("data:") { rest } else { text });
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut n) = (0u32, 0);
    for c in text.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        acc = (acc << 6) | val(c).ok_or("wav: not base64")?;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
        }
    }
    Ok(out)
}

/// Makes a WAV file (PCM `tag` 1 / float 3). Why: the tests.
#[cfg(test)]
pub fn tests_make(tag: u16, ch: u16, bits: u16, rate: u32, data: &[u8]) -> Vec<u8> {
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&tag.to_le_bytes());
    w.extend_from_slice(&ch.to_le_bytes());
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * (bits / 8 * ch) as u32).to_le_bytes());
    w.extend_from_slice(&(bits / 8 * ch).to_le_bytes());
    w.extend_from_slice(&bits.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(data);
    w
}

/// Gives the base64 of `b`. Why: the tests send a WAV as the face does.
#[cfg(test)]
pub fn tests_b64(b: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in b.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { A[(v >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    s
}
