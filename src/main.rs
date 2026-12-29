use std::{collections::BTreeMap, io::{self, BufRead, Write}, os::unix::net::UnixStream};
fn main() {
    let mut map = BTreeMap::new();
    let path = std::env::args().nth(1).unwrap_or_else(|| "/tmp/tls.sock".into());
    if let Ok(s) = UnixStream::connect(path) {
        for l in io::BufReader::new(s).lines().map_while(Result::ok) {
            if let Some((k, v)) = l.split_once('=') { map.insert(k.trim().to_owned(), v.trim().to_owned()); }
        }
    }
    for (k, v) in map { if writeln!(io::stdout(), "{k},{v}").is_err() { break; } }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
