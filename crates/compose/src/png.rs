//! A very small PNG writer (8-bit RGBA, no compression).
//!
//! Used by `--render` to save view pictures without any external crate or
//! image library. Stored deflate blocks keep it to ~60 lines; files are bigger
//! than compressed PNGs but correct.

/// Encode RGBA pixels (row by row, top to bottom, 4 bytes per pixel) as a PNG.
pub fn encode_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    assert_eq!(rgba.len(), width as usize * height as usize * 4, "pixel buffer size");
    let mut out = Vec::new();
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit, RGBA, deflate, standard filter, no interlace
    chunk(&mut out, b"IHDR", &ihdr);

    // Raw image: one filter byte (0 = none) before each row.
    let stride = width as usize * 4;
    let mut raw = Vec::with_capacity((stride + 1) * height as usize);
    for y in 0..height as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }

    // zlib stream with stored (uncompressed) deflate blocks.
    let mut z = Vec::with_capacity(raw.len() + 16);
    z.push(0x78); // deflate, 32K window
    z.push(0x01); // no dictionary, fastest level
    let blocks: Vec<&[u8]> = if raw.is_empty() { vec![&[][..]] } else { raw.chunks(65_535).collect() };
    let n = blocks.len();
    for (i, b) in blocks.iter().enumerate() {
        z.push(if i + 1 == n { 1 } else { 0 }); // BFINAL, BTYPE=00 (stored)
        let len = b.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(b);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_data = Vec::with_capacity(4 + data.len());
    crc_data.extend_from_slice(kind);
    crc_data.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = if crc & 1 != 0 { 0xEDB8_8320 } else { 0 };
            crc = (crc >> 1) ^ mask;
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &x in bytes {
        a = (a + x as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal reader for the writer's own output: checks CRC, chunks and the
    /// stored deflate stream, then returns the pixels.
    fn decode(png: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
        if png.len() < 8 || png[..8] != [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
            return Err("bad signature".into());
        }
        let mut pos = 8;
        let mut idat = Vec::new();
        let (mut w, mut h) = (0u32, 0u32);
        while pos + 8 <= png.len() {
            let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
            let kind = &png[pos + 4..pos + 8];
            let data = &png[pos + 8..pos + 8 + len];
            let crc = u32::from_be_bytes(png[pos + 8 + len..pos + 12 + len].try_into().unwrap());
            let mut check = Vec::new();
            check.extend_from_slice(kind);
            check.extend_from_slice(data);
            if crc32(&check) != crc {
                return Err(format!("bad crc in {:?}", String::from_utf8_lossy(kind)));
            }
            match kind {
                b"IHDR" => {
                    w = u32::from_be_bytes(data[0..4].try_into().unwrap());
                    h = u32::from_be_bytes(data[4..8].try_into().unwrap());
                }
                b"IDAT" => idat.extend_from_slice(data),
                b"IEND" => break,
                _ => return Err("unexpected chunk".into()),
            }
            pos += 12 + len;
        }
        // Stored deflate blocks.
        if idat.len() < 6 || idat[0] != 0x78 {
            return Err("bad zlib header".into());
        }
        let mut raw = Vec::new();
        let mut p = 2;
        loop {
            if p + 5 > idat.len() {
                return Err("truncated deflate".into());
            }
            let final_block = idat[p] & 1 == 1;
            let len = u16::from_le_bytes([idat[p + 1], idat[p + 2]]) as usize;
            let nlen = u16::from_le_bytes([idat[p + 3], idat[p + 4]]);
            if nlen != !(len as u16) {
                return Err("bad stored length".into());
            }
            p += 5;
            raw.extend_from_slice(&idat[p..p + len]);
            p += len;
            if final_block {
                break;
            }
        }
        let want = adler32(&raw);
        let got = u32::from_be_bytes(idat[idat.len() - 4..].try_into().unwrap());
        if want != got {
            return Err("bad adler32".into());
        }
        let stride = w as usize * 4;
        let mut pixels = Vec::new();
        for y in 0..h as usize {
            if raw[y * (stride + 1)] != 0 {
                return Err("unexpected filter".into());
            }
            pixels.extend_from_slice(&raw[y * (stride + 1) + 1..y * (stride + 1) + 1 + stride]);
        }
        Ok((w, h, pixels))
    }

    #[test]
    fn tiny_image_round_trips() {
        let rgba = vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 10, 20, 30, 255];
        let png = encode_rgba(2, 2, &rgba);
        let (w, h, back) = decode(&png).unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(back, rgba);
        assert_eq!(&png[png.len() - 12..png.len() - 4], &[0, 0, 0, 0, b'I', b'E', b'N', b'D']);
    }

    #[test]
    fn multi_block_image_round_trips() {
        // 40 x 1416 RGBA is ~226 KB of raw rows, more than one 65 535-byte stored block.
        let (w, h) = (40u32, 1416u32);
        let rgba: Vec<u8> = (0..(w * h * 4)).map(|i| (i % 251) as u8).collect();
        let png = encode_rgba(w, h, &rgba);
        let (rw, rh, back) = decode(&png).unwrap();
        assert_eq!((rw, rh), (w, h));
        assert_eq!(back, rgba);
    }

    #[test]
    fn empty_image_is_still_a_png() {
        let png = encode_rgba(0, 0, &[]);
        let (w, h, back) = decode(&png).unwrap();
        assert_eq!((w, h), (0, 0));
        assert!(back.is_empty());
    }
}
