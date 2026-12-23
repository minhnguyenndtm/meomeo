use meomeo_core::Rng;
use meomeo_render::{
    cell_has_visible_pixels, compose_cells_into_sheet, cut_sheet_into_cells, decode_png_rgba,
    encode_rgba_png,
};

const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn push_chunk(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(payload);
    let mut crc_buf = Vec::with_capacity(4 + payload.len());
    crc_buf.extend_from_slice(tag);
    crc_buf.extend_from_slice(payload);
    out.extend_from_slice(&crc32(&crc_buf).to_be_bytes());
}

fn craft_ihdr_png(width: u32, height: u32, bit_depth: u8, color_type: u8, idat: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(64 + idat.len());
    out.extend_from_slice(PNG_MAGIC);
    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = bit_depth;
    ihdr[9] = color_type;
    push_chunk(&mut out, b"IHDR", &ihdr);
    if !idat.is_empty() {
        push_chunk(&mut out, b"IDAT", idat);
    }
    push_chunk(&mut out, b"IEND", &[]);
    out
}

#[test]
fn decode_png_rgba_fuzz_500() {
    let mut rng = Rng::new(0x9A6E_F022_0000_0500);
    let valid_png =
        encode_rgba_png(&[255, 0, 128, 255, 0, 255, 0, 255], 2, 1).expect("encode tiny valid png");

    let mut cases: Vec<Vec<u8>> = vec![
        Vec::new(),
        PNG_MAGIC.to_vec(),
        craft_ihdr_png(0, 0, 8, 6, &[]),
        craft_ihdr_png(u32::MAX, 1, 8, 6, &[]),
        craft_ihdr_png(1, u32::MAX, 8, 6, &[]),
        craft_ihdr_png(u32::MAX, u32::MAX, 8, 6, &[]),
        craft_ihdr_png(4097, 1, 8, 6, &[]),
        craft_ihdr_png(1, 4097, 8, 6, &[]),
        craft_ihdr_png(
            4096,
            4096,
            8,
            6,
            &[0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01],
        ),
        craft_ihdr_png(4096, 4096, 8, 6, b"not-zlib"),
    ];
    for len in 1..valid_png.len() {
        cases.push(valid_png[..len].to_vec());
    }

    while cases.len() < 500 {
        let buf = match rng.gen_range_usize(4) {
            0 => {
                // Corrupt a copy of a valid PNG.
                let mut b = valid_png.clone();
                let flips = 1 + rng.gen_range_usize(6);
                for _ in 0..flips {
                    let idx = rng.gen_range_usize(b.len());
                    b[idx] ^= (rng.next_u64() & 0xFF) as u8;
                }
                b
            }
            1 => {
                // Magic header + random payload.
                let extra = rng.gen_range_usize(256);
                let mut b = Vec::with_capacity(8 + extra);
                b.extend_from_slice(PNG_MAGIC);
                for _ in 0..extra {
                    b.push((rng.next_u64() & 0xFF) as u8);
                }
                b
            }
            2 => {
                // Valid IHDR CRC with random extreme dimensions/color types.
                let dims = [0, 1, 2, 16, 4096, 4097, 65535, u32::MAX];
                let w = dims[rng.gen_range_usize(dims.len())];
                let h = dims[rng.gen_range_usize(dims.len())];
                let bd = [0, 1, 2, 4, 8, 16, 255][rng.gen_range_usize(7)];
                let ct = [0, 2, 3, 4, 6, 9][rng.gen_range_usize(6)];
                let idat_len = rng.gen_range_usize(48);
                let idat: Vec<u8> = (0..idat_len)
                    .map(|_| (rng.next_u64() & 0xFF) as u8)
                    .collect();
                craft_ihdr_png(w, h, bd, ct, &idat)
            }
            _ => {
                // Fully random byte buffer.
                let len = rng.gen_range_usize(192);
                (0..len).map(|_| (rng.next_u64() & 0xFF) as u8).collect()
            }
        };
        cases.push(buf);
    }

    assert_eq!(cases.len(), 500);
    for (idx, bytes) in cases.iter().enumerate() {
        if let Ok((w, h, rgba)) = decode_png_rgba(bytes) {
            assert!(w > 0 && w <= 4096, "case {idx}: invalid width {w}");
            assert!(h > 0 && h <= 4096, "case {idx}: invalid height {h}");
            assert_eq!(
                rgba.len(),
                (w as usize) * (h as usize) * 4,
                "case {idx}: unexpected rgba length"
            );
        }
    }
}

#[test]
fn sheet_helpers_edge_and_overflow_guards() {
    // cut_sheet_into_cells: zero dimensions and short input slices must not panic.
    assert!(cut_sheet_into_cells(&[], 10, 10, 0, 2, 4, 4).is_empty());
    assert!(cut_sheet_into_cells(&[], 10, 10, 2, 0, 4, 4).is_empty());
    assert!(cut_sheet_into_cells(&[], 0, 10, 2, 2, 4, 4).is_empty());
    assert!(cut_sheet_into_cells(&[], 10, 0, 2, 2, 4, 4).is_empty());
    let short_cut = cut_sheet_into_cells(&[1, 2, 3], 10, 10, 2, 2, 4, 4);
    assert_eq!(short_cut.len(), 4);
    assert!(short_cut.iter().all(|c| c.len() == 4 * 4 * 4));

    // compose_cells_into_sheet: zero dims, empty/short cells, and checked-mul overflow cases.
    let empty: Vec<Vec<u8>> = Vec::new();
    let short_cells = vec![Vec::new(), vec![255u8; 3]];
    assert!(compose_cells_into_sheet(&empty, 0, 2, 4, 4).is_empty());
    assert!(compose_cells_into_sheet(&empty, 2, 0, 4, 4).is_empty());
    assert!(compose_cells_into_sheet(&short_cells, 2, 1, 4, 4)
        .iter()
        .all(|&b| b == 0));
    assert!(compose_cells_into_sheet(&empty, u32::MAX, 1, 2, 2).is_empty());
    assert!(compose_cells_into_sheet(&empty, 2, u32::MAX, 1, 2).is_empty());
    assert!(compose_cells_into_sheet(&empty, u32::MAX, u32::MAX, 4, 4).is_empty());

    // cell_has_visible_pixels: overflow and short-buffer guards.
    assert!(!cell_has_visible_pixels(&[], 0, 0, 0, 4, 4));
    assert!(!cell_has_visible_pixels(&[255u8; 16], 4, 0, 0, 0, 4));
    assert!(!cell_has_visible_pixels(&[255u8; 16], 4, u32::MAX, 0, 2, 2));
    assert!(!cell_has_visible_pixels(&[255u8; 16], 4, 0, u32::MAX, 2, 2));
    assert!(!cell_has_visible_pixels(&[255u8; 3], 4, 0, 0, 4, 4));
}
