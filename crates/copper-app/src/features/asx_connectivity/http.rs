//! One-shot HTTP connectivity probe for user-forced re-checks when NM
//! portal checks are disabled/unavailable. Never used for ambient polling.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Host/path matching NM's classic check URI class (`nmcheck.gnome.org`).
const HOST: &str = "nmcheck.gnome.org";
const PATH: &str = "/check_network_status.txt";
const TIMEOUT: Duration = Duration::from_secs(5);

/// HEAD against the check URI (GET fallback if the status line is missing).
/// Returns `(transport_ok, status_code)`.
pub fn probe() -> (bool, Option<u16>) {
    match request("HEAD") {
        (true, Some(code)) => (true, Some(code)),
        (true, None) => request("GET"),
        other => other,
    }
}

fn request(method: &str) -> (bool, Option<u16>) {
    let Ok(addr) = (HOST, 80).to_socket_addrs().and_then(|mut a| {
        a.next()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "dns"))
    }) else {
        return (false, None);
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, TIMEOUT) else {
        return (false, None);
    };
    let _ = stream.set_read_timeout(Some(TIMEOUT));
    let _ = stream.set_write_timeout(Some(TIMEOUT));
    let req = format!(
        "{method} {PATH} HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\nUser-Agent: ASX-Satellite-Connectivity/1\r\n\r\n"
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return (false, None);
    }
    let mut buf = [0u8; 512];
    let n = match stream.read(&mut buf) {
        Ok(0) | Err(_) => return (false, None),
        Ok(n) => n,
    };
    let text = String::from_utf8_lossy(&buf[..n]);
    (true, parse_status_line(&text))
}

fn parse_status_line(response: &str) -> Option<u16> {
    let line = response.lines().next()?;
    let mut parts = line.split_whitespace();
    let _http = parts.next()?;
    parts.next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_status_line() {
        assert_eq!(
            parse_status_line("HTTP/1.1 200 OK\r\nHost: x\r\n"),
            Some(200)
        );
        assert_eq!(parse_status_line("HTTP/1.0 204 No Content\n"), Some(204));
        assert_eq!(parse_status_line("not http"), None);
    }
}
