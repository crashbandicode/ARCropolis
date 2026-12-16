#[allow(dead_code)]
#[path = "../../src/fs/lutkey.rs"]
mod lutkey;

#[allow(dead_code)]
#[path = "../../src/replacement/indexmask.rs"]
mod indexmask;

#[path = "../../src/replacement/bufstate.rs"]
pub mod bufstate;

#[path = "../../src/replacement/replace_error.rs"]
pub mod replace_error;

#[path = "../../src/update/offer.rs"]
pub mod offer;

#[path = "../../crates/native-tls/src/failmap.rs"]
mod tls_fail;

#[path = "../../crates/arcadia/src/pending.rs"]
pub mod pending;

#[cfg(test)]
#[path = "../../src/replacement/stock_chunk.rs"]
mod stock_chunk;

#[test]
fn the_failure_writer_never_allocates_or_panics_by_source() {
    let source = include_str!("../../src/replacement/replace_error_log.rs");
    for forbidden in ["String", "format!", "Vec", "Box", "std::fs", "unwrap(", "expect(",
        "error!", "warn!", "info!", "debug!", "trace!", "log!"] {
        assert!(!source.contains(forbidden), "found {}", forbidden);
    }
}

fn rust_fn_body<'a>(source: &'a str, signature: &str) -> &'a str {
    let start = source.find(signature).expect(signature);
    let open = start + source[start..].find('{').expect(signature);
    let mut depth = 0i32;
    for (offset, byte) in source.as_bytes()[open..].iter().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &source[start..open + offset + 1];
                }
            }
            _ => {}
        }
    }
    panic!("unclosed {}", signature);
}

#[test]
fn upstream_config_failure_warns() {
    let source = include_str!("../../crates/config/src/lib.rs");
    let body = rust_fn_body(source, "fn generate_default_config");
    assert!(body.contains("warn!(\"Could not list the config storage, assuming it is empty: {}\""));
    assert!(body.contains("warn!(\"Could not remove outdated config entry '{}': {}\""));
    assert!(!body.contains("clear_storage()"));
    assert!(source.contains("could not create the config directory"));
}

#[test]
fn default_config_omits_auto_update() {
    let body = rust_fn_body(include_str!("../../crates/config/src/lib.rs"), "fn generate_default_config");
    assert!(!body.contains("set_flag(\"auto_update\""));
    assert!(body.contains("set_flag(\"arcadia_help_entry\", true)"));
    let settings = include_str!("../../crates/arcadia/src/data/settings.rs");
    assert!(settings.contains("(\"auto_update\", \"Check for updates on boot\")"));
}

#[test]
fn expected_release_members_are_the_nine_upstream_paths() {
    let expected = [
        "atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libarcropolis.nro",
        "ultimate/arcropolis/resources/config.json",
        "ultimate/arcropolis/resources/ui/layout/menu/arcadia/arcadia/layout.arc",
        "ultimate/arcropolis/resources/ui/layout/menu/arcadia/arcadia_changelog/layout.arc",
        "ultimate/arcropolis/resources/ui/layout/menu/arcadia/arcadia_config/layout.arc",
        "ultimate/arcropolis/resources/ui/layout/menu/arcadia/arcadia_loglevel/layout.arc",
        "ultimate/arcropolis/resources/ui/layout/menu/arcadia/arcadia_top/layout.arc",
        "ultimate/arcropolis/resources/ui/layout/menu/arcadia/arcadia_workspace/layout.arc",
        "ultimate/arcropolis/resources/ui/message/msg_menu.xmsbt",
    ];
    assert_eq!(expected.len(), 9);
    let manifest = include_str!("../../Cargo.toml");
    assert!(manifest.contains("local = \"resources/arcadia\""));
    assert!(manifest.contains("package = \"ultimate/arcropolis/resources\""));
    for path in expected.iter().skip(1) {
        let relative = path.trim_start_matches("ultimate/arcropolis/resources/");
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../resources/arcadia")
            .join(relative);
        assert!(file.is_file(), "{}", file.display());
    }
}

#[test]
fn the_guarantee_export_is_declared_with_the_fix() {
    let source = include_str!("../../src/modfs/fill.rs");
    assert_eq!(source.matches("#[no_mangle]\npub extern \"C\" fn arcrop_refuses_cut_files() -> u32 {").count(), 1);
    assert!(source.contains("pub fn exact_into"));
}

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

        /// Stands in for the main crate's UTF-8 path: a joined value converts into a `PathBuf`, as there.
        pub struct CachePath(PathBuf);

        impl CachePath {
            pub fn join(&self, name: &str) -> CachePath {
                CachePath(self.0.join(name))
            }
        }

        impl From<CachePath> for PathBuf {
            fn from(path: CachePath) -> PathBuf {
                path.0
            }
        }

        pub fn cache() -> CachePath {
            CachePath(PathBuf::from("sd:/unused"))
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

    pub mod fill {
        include!("../../src/modfs/fill.rs");
    }

    pub mod patched {
        include!("../../src/modfs/patched.rs");
    }
}
