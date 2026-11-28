/// Stock bytes to copy from this chunk, and the replacement to try when the input is complete.
pub(crate) fn chunk<T>(pending: &mut Option<T>, remaining: &mut usize, bytes: usize) -> (usize, Option<T>) {
    if bytes >= *remaining {
        *remaining = 0;
        let file = pending.take();
        (if file.is_some() { 0 } else { bytes }, file)
    } else {
        *remaining -= bytes;
        (bytes, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
