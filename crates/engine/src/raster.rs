use std::fs;
use std::path::Path;

use crate::{color::Color, paint::DrawRect};

pub fn rasterize(width: u32, height: u32, commands: &[DrawRect]) -> Vec<u8> {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for px in pixels.chunks_exact_mut(4) {
        px.copy_from_slice(&[
            Color::WHITE.r,
            Color::WHITE.g,
            Color::WHITE.b,
            Color::WHITE.a,
        ]);
    }

    for cmd in commands {
        let x0 = cmd.x.max(0) as u32;
        let y0 = cmd.y.max(0) as u32;
        let x1 = (cmd.x + cmd.width).max(0) as u32;
        let y1 = (cmd.y + cmd.height).max(0) as u32;

        for y in y0.min(height)..y1.min(height) {
            for x in x0.min(width)..x1.min(width) {
                let idx = ((y * width + x) * 4) as usize;
                pixels[idx..idx + 4].copy_from_slice(&cmd.color);
            }
        }
    }

    pixels
}

pub fn write_png(path: &Path, width: u32, height: u32, pixels: &[u8]) -> Result<(), String> {
    let bytes = encode_png_rgba(width, height, pixels);
    fs::write(path, bytes).map_err(|e| e.to_string())
}

pub fn encode_png_rgba(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
    let mut png = Vec::new();
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    write_chunk(&mut png, b"IHDR", &ihdr);

    let mut raw = Vec::with_capacity((width as usize * height as usize * 4) + height as usize);
    for y in 0..height as usize {
        raw.push(0);
        let start = y * width as usize * 4;
        let end = start + width as usize * 4;
        raw.extend_from_slice(&pixels[start..end]);
    }

    let compressed = zlib_store_compress(&raw);
    write_chunk(&mut png, b"IDAT", &compressed);
    write_chunk(&mut png, b"IEND", &[]);
    png
}

pub fn decode_png_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    if bytes.len() < 8 || &bytes[0..8] != [137, 80, 78, 71, 13, 10, 26, 10] {
        return Err("invalid png signature".into());
    }

    let mut pos = 8;
    let mut width = 0;
    let mut height = 0;
    let mut idat = Vec::new();

    while pos + 8 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let chunk_type = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = data_start + len;
        if data_end + 4 > bytes.len() {
            return Err("truncated chunk".into());
        }
        let data = &bytes[data_start..data_end];

        match chunk_type {
            b"IHDR" => {
                width = u32::from_be_bytes(data[0..4].try_into().unwrap());
                height = u32::from_be_bytes(data[4..8].try_into().unwrap());
            }
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }

        pos = data_end + 4;
    }

    let raw = zlib_store_decompress(&idat)?;
    let row_bytes = width as usize * 4;
    let mut pixels = Vec::with_capacity(row_bytes * height as usize);
    let mut cursor = 0;
    for _ in 0..height as usize {
        if raw[cursor] != 0 {
            return Err("unsupported filter".into());
        }
        cursor += 1;
        pixels.extend_from_slice(&raw[cursor..cursor + row_bytes]);
        cursor += row_bytes;
    }
    Ok((width, height, pixels))
}

fn write_chunk(out: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(data);
    let mut crc_data = Vec::with_capacity(4 + data.len());
    crc_data.extend_from_slice(name);
    crc_data.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

fn zlib_store_compress(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut remaining = data;
    while !remaining.is_empty() {
        let chunk_len = remaining.len().min(65_535);
        let is_final = chunk_len == remaining.len();
        out.push(if is_final { 0x01 } else { 0x00 });
        out.extend_from_slice(&(chunk_len as u16).to_le_bytes());
        out.extend_from_slice((!(chunk_len as u16)).to_le_bytes().as_slice());
        out.extend_from_slice(&remaining[..chunk_len]);
        remaining = &remaining[chunk_len..];
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn zlib_store_decompress(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 6 {
        return Err("zlib too short".into());
    }
    let mut pos = 2;
    let mut out = Vec::new();

    loop {
        if pos >= data.len() {
            return Err("unexpected zlib eof".into());
        }
        let header = data[pos];
        pos += 1;
        let bfinal = (header & 1) != 0;
        let btype = (header >> 1) & 0b11;
        if btype != 0 {
            return Err("only uncompressed deflate supported".into());
        }
        if pos + 4 > data.len() {
            return Err("truncated block".into());
        }
        let len = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
        let nlen = u16::from_le_bytes([data[pos + 2], data[pos + 3]]) as usize;
        if len != (!nlen & 0xFFFF) {
            return Err("invalid len/nlen".into());
        }
        pos += 4;
        if pos + len > data.len() {
            return Err("truncated block data".into());
        }
        out.extend_from_slice(&data[pos..pos + len]);
        pos += len;
        if bfinal {
            break;
        }
    }

    Ok(out)
}

fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg() & 0xEDB8_8320;
            crc = (crc >> 1) ^ mask;
        }
    }
    !crc
}
