//! Switch TLS failures as ordinary I/O errors.
//!
//! `imp/nnsdk.rs` returns these from connect, read and write. A panic there
//! aborts the game, because release builds use `panic = "abort"`.

use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchTlsFail {
    Dns,
    Ipv6Only,
    Socket(u32),
    Connect(u32),
    Context(i32),
    Connection(u32),
    SetSocketDescriptor(u32),
    SetOption(u32),
    SetVerify(u32),
    SetHostName(i32),
    Handshake(u32),
    Read(u32),
    Write(u32),
}

impl SwitchTlsFail {
    pub fn message(self) -> String {
        match self {
            SwitchTlsFail::Dns => "tls connect: dns lookup failed".to_string(),
            SwitchTlsFail::Ipv6Only => "tls connect: dns answer was not ipv4".to_string(),
            SwitchTlsFail::Socket(code) => format!("tls connect: socket failed: {}", code),
            SwitchTlsFail::Connect(code) => format!("tls connect: tcp connect failed: {}", code),
            SwitchTlsFail::Context(code) => format!("tls connect: ssl context create failed: {}", code),
            SwitchTlsFail::Connection(code) => format!("tls connect: ssl connection create failed: {}", code),
            SwitchTlsFail::SetSocketDescriptor(code) => format!("tls connect: set socket descriptor failed: {}", code),
            SwitchTlsFail::SetOption(code) => format!("tls connect: set option failed: {}", code),
            SwitchTlsFail::SetVerify(code) => format!("tls connect: set verify option failed: {}", code),
            SwitchTlsFail::SetHostName(code) => format!("tls connect: set host name failed: {}", code),
            SwitchTlsFail::Handshake(code) => format!("tls connect: handshake failed: {}", code),
            SwitchTlsFail::Read(code) => format!("tls read failed: {}", code),
            SwitchTlsFail::Write(code) => format!("tls write failed: {}", code),
        }
    }

    pub fn into_io(self) -> io::Error {
        io::Error::other(self.message())
    }
}

#[cfg(test)]
mod tests {
    use super::SwitchTlsFail;

    fn function_body<'a>(src: &'a str, signature: &str) -> &'a str {
        let start = src
            .find(signature)
            .unwrap_or_else(|| panic!("missing {}", signature));
        let bytes = &src.as_bytes()[start..];
        let mut depth = 0i32;
        let mut begun = false;
        for (index, byte) in bytes.iter().enumerate() {
            match byte {
                b'{' => {
                    depth += 1;
                    begun = true;
                }
                b'}' => {
                    depth -= 1;
                    if begun && depth == 0 {
                        return &src[start..start + index + 1];
                    }
                }
                _ => {}
            }
        }
        panic!("unclosed {}", signature);
    }

    fn function_bodies<'a>(src: &'a str, signature: &str) -> Vec<&'a str> {
        let mut search_from = 0;
        let mut found = Vec::new();
        while let Some(relative) = src[search_from..].find(signature) {
            let start = search_from + relative;
            let body = function_body(&src[start..], signature);
            found.push(&src[start..start + body.len()]);
            search_from = start + signature.len();
        }
        found
    }

    #[test]
    fn vendored_tls_failures_map_to_errors() {
        let failures = [
            SwitchTlsFail::Dns,
            SwitchTlsFail::Ipv6Only,
            SwitchTlsFail::Socket(7),
            SwitchTlsFail::Connect(11),
            SwitchTlsFail::Context(-3),
            SwitchTlsFail::Connection(4),
            SwitchTlsFail::SetSocketDescriptor(12),
            SwitchTlsFail::SetOption(5),
            SwitchTlsFail::SetVerify(6),
            SwitchTlsFail::SetHostName(8),
            SwitchTlsFail::Handshake(40),
            SwitchTlsFail::Read(9),
            SwitchTlsFail::Write(10),
        ];
        let mut seen = Vec::new();
        for failure in failures {
            let error = failure.into_io();
            assert_eq!(error.kind(), std::io::ErrorKind::Other);
            let message = error.to_string();
            assert!(!message.is_empty());
            assert!(seen.iter().all(|prior| prior != &message));
            seen.push(message);
        }
    }

    #[test]
    fn vendored_connect_sets_hostname_before_handshake() {
        let src = include_str!("imp/nnsdk.rs");
        let connect = function_body(src, "pub fn connect<S>");
        let mut bodies = vec![connect];
        bodies.extend(function_bodies(src, "fn read("));
        bodies.extend(function_bodies(src, "fn write("));
        assert!(function_bodies(src, "fn read(").len() >= 1);
        assert!(function_bodies(src, "fn write(").len() >= 2);
        for body in &bodies {
            assert!(!body.contains("panic!"));
            assert!(!body.contains(".unwrap("));
        }
        let host = connect
            .find("Connection::SetHostName")
            .expect("SetHostName");
        let handshake = connect.find("Connection::DoHandshake").expect("DoHandshake");
        assert!(host < handshake);
        assert!(connect[..host].contains("domain.as_bytes()"));
        for site in [
            "SwitchTlsFail::Dns",
            "SwitchTlsFail::Ipv6Only",
            "SwitchTlsFail::Socket",
            "SwitchTlsFail::Connect",
            "SwitchTlsFail::Context",
            "SwitchTlsFail::Connection",
            "SwitchTlsFail::SetSocketDescriptor",
            "SwitchTlsFail::SetVerify",
            "SwitchTlsFail::SetHostName",
            "SwitchTlsFail::Handshake",
        ] {
            assert!(connect.contains(site), "{}", site);
        }
        assert!(function_bodies(src, "fn read(")
            .iter()
            .any(|body| body.contains("SwitchTlsFail::Read") || body.contains(".read(")));
        assert!(function_bodies(src, "fn write(")
            .iter()
            .all(|body| body.contains("SwitchTlsFail::Write")));
    }
}
