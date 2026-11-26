#[allow(dead_code)]
#[path = "../../src/fs/lutkey.rs"]
mod lutkey;

#[allow(dead_code)]
#[path = "../../src/replacement/indexmask.rs"]
mod indexmask;

#[allow(dead_code)]
#[path = "../../src/replacement/bufstate.rs"]
mod bufstate;

#[test]
fn observer_never_consumes_or_allocates() {
    let source = include_str!("../../src/replacement/bufdiag.rs");
    let start = source.find("pub fn init()").unwrap();
    let open = start + source[start..].find('{').unwrap();
    let mut depth = 0;
    let mut end = open;
    for (offset, byte) in source.as_bytes()[open..].iter().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    end = open + offset + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    let outside = [&source[..start], &source[end..]].concat();
    for forbidden in ["get_incoming", "String", "format!", "Vec", "Box", "std::fs::File", "OpenOptions", "unwrap(", "expect("] {
        assert!(!outside.contains(forbidden), "found {}", forbidden);
    }
    let threads = include_str!("../../src/replacement/threads.rs");
    assert_eq!(threads.matches("call_original!(arg, out_decomp_data, comp_data)").count(), 1);
}

pub mod utils {
    pub mod paths {
        use std::path::PathBuf;

        pub fn cache() -> PathBuf {
            PathBuf::from("sd:/unused")
        }
    }
}

pub mod modfs {
    #[derive(Debug)]
    pub enum ModFsError {
        Handler(String),
        BufferTooSmall { needed: usize, available: usize },
        Io(std::io::Error),
    }

    impl From<std::io::Error> for ModFsError {
        fn from(error: std::io::Error) -> Self {
            ModFsError::Io(error)
        }
    }

    pub mod patched {
        include!("../../src/modfs/patched.rs");
    }
}
