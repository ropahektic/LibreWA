//! Black and white images in the binary PBM format (P4), in which cases keep their land.

/// Reads a binary PBM image: its width, and its pixels row by row.
pub fn read_bitmap(bytes: &[u8]) -> Option<(i32, Vec<bool>)> {
    let mut rest = bytes;
    if next_word(&mut rest)? != "P4" {
        return None;
    }
    let width: usize = next_word(&mut rest)?.parse().ok()?;
    let height: usize = next_word(&mut rest)?.parse().ok()?;
    let bytes_per_row = width.div_ceil(8);
    let pixels = rest.get(..bytes_per_row * height)?;
    let is_set = |row: usize, column: usize| {
        pixels[row * bytes_per_row + column / 8] & (0x80 >> (column % 8)) != 0
    };
    let solid = (0..height).flat_map(|row| (0..width).map(move |column| is_set(row, column)));
    Some((i32::try_from(width).ok()?, solid.collect()))
}

/// The reverse of [`read_bitmap`].
pub fn write_bitmap(width: usize, solid: &[bool]) -> Vec<u8> {
    let mut bytes = format!("P4\n{width} {}\n", solid.len() / width.max(1)).into_bytes();
    for row in solid.chunks(width.max(1)) {
        let eight_pixels = |pixels: &[bool]| {
            (0..8).fold(0, |byte, bit| byte << 1 | u8::from(pixels.get(bit) == Some(&true)))
        };
        bytes.extend(row.chunks(8).map(eight_pixels));
    }
    bytes
}

/// Takes a word and the single space or line end after it off the front of an image header.
fn next_word<'a>(bytes: &mut &'a [u8]) -> Option<&'a str> {
    while let [b'#', ..] = bytes {
        let line_end = bytes.iter().position(|&byte| byte == b'\n')?;
        *bytes = &bytes[line_end + 1..];
    }
    let end = bytes.iter().position(u8::is_ascii_whitespace)?;
    let word = std::str::from_utf8(&bytes[..end]).ok()?;
    *bytes = &bytes[end + 1..];
    Some(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_rows_start_on_whole_bytes() {
        let image = b"P4\n# a comment\n9 2\n\x80\x80\x01\x00";
        let (width, solid) = read_bitmap(image).unwrap();
        let set: Vec<usize> = (0..solid.len()).filter(|&pixel| solid[pixel]).collect();
        assert_eq!((width, solid.len()), (9, 18));
        assert_eq!(set, [0, 8, 9 + 7]);
        assert_eq!(read_bitmap(&write_bitmap(9, &solid)), Some((9, solid)));
    }
}
