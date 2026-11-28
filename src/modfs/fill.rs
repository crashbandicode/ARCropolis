use super::ModFsError;

/// The guarantee's version: a mod file goes into the game's buffer whole or not at all. Other plugins look this
/// symbol up to tell this fork from a build that can leave a cut file. Bump it only if the guarantee changes.
#[no_mangle]
pub extern "C" fn arcrop_refuses_cut_files() -> u32 {
    1
}

/// `length` bytes from `reader` into the front of `buffer`. When they do not fit, `BufferTooSmall { needed: length,
/// available: buffer.len() }` and the buffer is untouched. A read that fails later returns `Io` and may have
/// written part of the file.
pub fn exact_into<R: std::io::Read>(reader: &mut R, length: u64, buffer: &mut [u8]) -> Result<usize, ModFsError> {
    if length > buffer.len() as u64 {
        return Err(ModFsError::BufferTooSmall {
            needed: length as usize,
            available: buffer.len(),
        });
    }
    let length = length as usize;
    reader.read_exact(&mut buffer[..length])?;
    Ok(length)
}

/// A mod file by the length of the open handle, never by a recorded size.
pub fn file_into(file: &mut std::fs::File, buffer: &mut [u8]) -> Result<usize, ModFsError> {
    let length = file.metadata()?.len();
    exact_into(file, length, buffer)
}

/// Bytes offered to the game when returning a whole external stream path.
pub(super) fn stream_size(path: &std::path::Path, advertised: usize) -> Result<usize, ModFsError> {
    let actual = std::fs::metadata(path)?.len();
    if actual > advertised as u64 {
        Err(ModFsError::BufferTooSmall { needed: actual as usize, available: advertised })
    } else {
        Ok(actual as usize)
    }
}

pub fn copy_into(bytes: &[u8], buffer: &mut [u8]) -> Result<usize, ModFsError> {
    if bytes.len() > buffer.len() {
        return Err(ModFsError::BufferTooSmall {
            needed: bytes.len(),
            available: buffer.len(),
        });
    }
    buffer[..bytes.len()].copy_from_slice(bytes);
    Ok(bytes.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Seek, SeekFrom};

    struct TempFile(std::path::PathBuf);
    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn the_guarantee_version_is_one() {
        assert_eq!(arcrop_refuses_cut_files(), 1);
    }

    #[test]
    fn a_file_longer_than_the_buffer_leaves_it_untouched() {
        let mut reader = Cursor::new([1, 2, 3]);
        let mut buffer = [0xaa; 2];
        assert!(matches!(exact_into(&mut reader, 3, &mut buffer),
            Err(ModFsError::BufferTooSmall { needed: 3, available: 2 })));
        assert_eq!(buffer, [0xaa; 2]);
    }

    #[test]
    fn a_file_that_fits_is_copied_and_the_rest_stays() {
        let mut exact = [0xaa; 2];
        assert_eq!(exact_into(&mut Cursor::new([1, 2]), 2, &mut exact).unwrap(), 2);
        assert_eq!(exact, [1, 2]);
        let mut larger = [0xaa; 4];
        assert_eq!(exact_into(&mut Cursor::new([1, 2]), 2, &mut larger).unwrap(), 2);
        assert_eq!(larger, [1, 2, 0xaa, 0xaa]);
        let mut empty = [0xaa; 4];
        assert_eq!(exact_into(&mut Cursor::new([]), 0, &mut empty).unwrap(), 0);
        assert_eq!(empty, [0xaa; 4]);
    }

    #[test]
    fn the_length_comes_from_the_open_file() {
        let path = TempFile(std::env::temp_dir().join(format!("arcrop-fill-{}", std::process::id())));
        std::fs::write(&path.0, [1, 2, 3, 4, 5]).unwrap();
        let mut file = std::fs::File::open(&path.0).unwrap();
        let mut short = [0xaa; 4];
        assert!(matches!(file_into(&mut file, &mut short),
            Err(ModFsError::BufferTooSmall { needed: 5, available: 4 })));
        assert_eq!(short, [0xaa; 4]);
        file.seek(SeekFrom::Start(0)).unwrap();
        let mut exact = [0xaa; 5];
        assert_eq!(file_into(&mut file, &mut exact).unwrap(), 5);
        assert_eq!(exact, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_stream_that_grew_is_not_offered_as_a_prefix() {
        let path = TempFile(std::env::temp_dir().join(format!("arcrop-stream-size-{}", std::process::id())));
        std::fs::write(&path.0, b"whole").unwrap();
        assert_eq!(stream_size(&path.0, 5).unwrap(), 5);
        assert!(matches!(stream_size(&path.0, 3), Err(ModFsError::BufferTooSmall { needed: 5, available: 3 })));
        assert_eq!(stream_size(&path.0, 8).unwrap(), 5);
    }
}
