/// Stock bytes to copy from this chunk, and the replacement to try when the input is complete.
pub(crate) fn chunk<T>(pending: &mut Option<T>, remaining: &mut usize, bytes: usize) -> (usize, Option<T>) {
    if pending.is_none() { return (bytes, None); }
    let stock = bytes.min(*remaining);
    *remaining -= stock;
    (stock, if *remaining == 0 { pending.take() } else { None })
}

/// Puts a replaced `.nutexb`'s 0xb0-byte footer at the end of the game's `buffer`. A replacement shorter than a
/// footer is no texture: `head`, the stock bytes it overwrote, goes back and nothing moves.
pub(crate) fn place_footer(buffer: &mut [u8], size: usize, head: &[u8]) -> bool {
    if size < 0xb0 || size > buffer.len() {
        let written = size.min(head.len()).min(buffer.len());
        buffer[..written].copy_from_slice(&head[..written]);
        return false;
    }
    let end = buffer.len();
    buffer.copy_within(size - 0xb0..size, end - 0xb0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stock(len: usize) -> Vec<u8> {
        (0..len).map(|i| (i * 37 + 11) as u8).collect()
    }

    #[test]
    fn an_empty_or_stub_texture_keeps_the_stock_file() {
        for size in [0, 1, 0xaf] {
            let before = stock(49_648);
            let mut buffer = before.clone();
            buffer[..size].fill(0xee);
            assert!(!place_footer(&mut buffer, size, &before[..0xb0]), "size {:#x}", size);
            assert_eq!(buffer, before, "size {size:#x}");
        }
    }

    #[test]
    fn a_texture_up_to_175_bytes_shorter_than_the_buffer_gets_its_footer() {
        for short in [1, 0xaf] {
            let mut buffer = stock(0x400);
            let file = buffer[..0x400 - short].to_vec();
            assert!(place_footer(&mut buffer, file.len(), &file[..0xb0]), "short {:#x}", short);
            assert_eq!(buffer[0x400 - 0xb0..], file[file.len() - 0xb0..], "short {short:#x}");
        }
    }

    #[test]
    fn a_valid_footer_moves_to_the_end_and_a_full_buffer_stays() {
        let before = stock(0x400);
        let mut buffer = before.clone();
        buffer[0x400 - 0xb0..].fill(0);
        assert!(place_footer(&mut buffer, 0x200, &before[..0xb0]));
        assert_eq!(buffer[0x400 - 0xb0..], before[0x200 - 0xb0..0x200]);
        assert_eq!(buffer[..0x400 - 0xb0], before[..0x400 - 0xb0]);
        let mut full = before.clone();
        assert!(place_footer(&mut full, 0x400, &before[..0xb0]));
        assert_eq!(full, before);
    }

    #[test]
    fn refused_uncompressed_replacement_keeps_every_stock_byte() {
        let mut pending = Some(17);
        let mut remaining = 5;
        let mut destination = [0xaa; 8];
        for (start, source) in [(0, &b"abc"[..]), (3, &b"de???"[..])] {
            let (copy, replace) = chunk(&mut pending, &mut remaining, source.len());
            destination[start..start + copy].copy_from_slice(&source[..copy]);
            if let Some(file) = replace {
                assert_eq!(file, 17);
                assert_eq!(start, 3);
                // Refusal writes nothing to the destination.
            }
        }
        assert_eq!(destination, [b'a', b'b', b'c', b'd', b'e', 0xaa, 0xaa, 0xaa]);
        assert!(pending.is_none());
        assert_eq!(chunk(&mut pending, &mut remaining, 3), (3, None));
    }
}
