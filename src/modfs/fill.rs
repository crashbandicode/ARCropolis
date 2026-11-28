use super::ModFsError;

pub fn exact_into<R: std::io::Read>(reader: &mut R, length: u64, buffer: &mut [u8]) -> Result<usize, ModFsError> {
    let mut read = 0;
    loop {
        if read == buffer.len() {
            let mut probe = [0u8; 1];
            if reader.read(&mut probe)? == 0 {
                return Ok(read);
            }
            return Err(ModFsError::BufferTooSmall {
                needed: length as usize,
                available: buffer.len(),
            });
        }
        let n = reader.read(&mut buffer[read..])?;
        if n == 0 {
            return Ok(read);
        }
        read += n;
    }
}

pub fn file_into(file: &mut std::fs::File, buffer: &mut [u8]) -> Result<usize, ModFsError> {
    let length = file.metadata()?.len();
    exact_into(file, length, buffer)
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
}
