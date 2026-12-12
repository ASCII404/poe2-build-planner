//! Decoding the game's `.dds` textures (first mip level) to RGBA.

use image::RgbaImage;

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
}

enum Format {
    Rgba8,
    Bgra8,
    Bc1,
    Bc2,
    Bc3,
    Bc7,
}

fn from_dxgi(f: u32) -> Option<Format> {
    Some(match f {
        27..=29 => Format::Rgba8,
        87 | 88 | 90..=93 => Format::Bgra8,
        70..=72 => Format::Bc1,
        73..=75 => Format::Bc2,
        76..=78 => Format::Bc3,
        97..=99 => Format::Bc7,
        _ => return None,
    })
}

/// Decodes a DDS file. Errors name the format when it isn't supported.
pub fn decode(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.get(0..4) != Some(b"DDS ") {
        return Err("not a DDS file".into());
    }
    let height = u32_at(bytes, 12).ok_or("short DDS")? as usize;
    let width = u32_at(bytes, 16).ok_or("short DDS")? as usize;
    let pf_flags = u32_at(bytes, 80).ok_or("short DDS")?;
    let fourcc = bytes.get(84..88).ok_or("short DDS")?;
    let (format, data_at) = if fourcc == b"DX10" {
        let f = u32_at(bytes, 128).ok_or("short DDS")?;
        (
            from_dxgi(f).ok_or(format!("DDS format {f} isn't supported"))?,
            148,
        )
    } else if fourcc == b"DXT1" {
        (Format::Bc1, 128)
    } else if fourcc == b"DXT3" {
        (Format::Bc2, 128)
    } else if fourcc == b"DXT5" {
        (Format::Bc3, 128)
    } else if pf_flags & 0x40 != 0 && u32_at(bytes, 88) == Some(32) {
        // Uncompressed RGB(A): red mask tells the byte order.
        let rmask = u32_at(bytes, 92).unwrap_or(0);
        (
            if rmask == 0x00ff_0000 {
                Format::Bgra8
            } else {
                Format::Rgba8
            },
            128,
        )
    } else {
        return Err(format!(
            "DDS pixel format {:?} isn't supported",
            String::from_utf8_lossy(fourcc)
        ));
    };
    let data = &bytes[data_at.min(bytes.len())..];
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err("bad DDS size".into());
    }
    let mut rgba = vec![0u8; width * height * 4];
    match format {
        Format::Rgba8 | Format::Bgra8 => {
            let n = width * height * 4;
            let src = data.get(..n).ok_or("DDS ends early")?;
            rgba.copy_from_slice(src);
            if matches!(format, Format::Bgra8) {
                for px in rgba.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
            }
        }
        _ => {
            let mut px = vec![0u32; width * height];
            let r = match format {
                Format::Bc1 => texture2ddecoder::decode_bc1a(data, width, height, &mut px),
                Format::Bc2 => texture2ddecoder::decode_bc2(data, width, height, &mut px),
                Format::Bc3 => texture2ddecoder::decode_bc3(data, width, height, &mut px),
                _ => texture2ddecoder::decode_bc7(data, width, height, &mut px),
            };
            r.map_err(|e| e.to_string())?;
            // texture2ddecoder packs pixels as little-endian [b, g, r, a].
            for (o, p) in rgba.chunks_exact_mut(4).zip(px) {
                let [b, g, r, a] = p.to_le_bytes();
                o.copy_from_slice(&[r, g, b, a]);
            }
        }
    }
    RgbaImage::from_raw(width as u32, height as u32, rgba).ok_or_else(|| "bad DDS size".into())
}
