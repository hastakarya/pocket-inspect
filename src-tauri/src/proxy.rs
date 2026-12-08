//! A local proxy in front of the adb forward to Chrome's DevTools socket.
//!
//! Chrome refuses WebSocket upgrades from origins it was not started to allow, and the
//! hosted DevTools frontend always sends its origin. The proxy drops that one origin so Chrome
//! accepts the connection, and refuses every other origin so a website can't drive the phone.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Mutex;
use std::thread;

const FRONTEND_ORIGIN: &str = "https://chrome-devtools-frontend.appspot.com";
const MAX_HEAD: usize = 16 * 1024;
const FORBIDDEN: &[u8] =
    b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

/// Proxy port for each adb forward port, so every poll reuses the same proxy.
#[derive(Default)]
pub struct DevtoolsProxies(Mutex<HashMap<u16, u16>>);

impl DevtoolsProxies {
    pub fn port_for(&self, upstream: u16) -> Result<u16, String> {
        let mut ports = self
            .0
            .lock()
            .map_err(|_| "The DevTools proxy is unavailable.")?;
        if let Some(port) = ports.get(&upstream) {
            return Ok(*port);
        }
        let port =
            start(upstream).map_err(|err| format!("Could not start the DevTools proxy: {err}"))?;
        ports.insert(upstream, port);
        Ok(port)
    }
}

fn start(upstream: u16) -> io::Result<u16> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    thread::spawn(move || {
        for client in listener.incoming().flatten() {
            thread::spawn(move || relay(client, upstream, port));
        }
    });
    Ok(port)
}

fn relay(mut client: TcpStream, upstream: u16, own_port: u16) -> io::Result<()> {
    let (head, rest) = read_head(&mut client)?;
    let Some(head) = drop_allowed_origin(&head, own_port) else {
        return client.write_all(FORBIDDEN);
    };
    let mut server = TcpStream::connect(("127.0.0.1", upstream))?;
    server.write_all(head.as_bytes())?;
    server.write_all(&rest)?;
    pipe(client, server)
}

/// Splits off the request head; whatever arrived after it is returned as the rest.
fn read_head(stream: &mut impl Read) -> io::Result<(String, Vec<u8>)> {
    let mut buffer = Vec::new();
    let mut chunk = [0; 4096];
    loop {
        if let Some(end) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            let rest = buffer.split_off(end + 4);
            return Ok((String::from_utf8_lossy(&buffer).into_owned(), rest));
        }
        let read = stream.read(&mut chunk)?;
        if read == 0 || buffer.len() > MAX_HEAD {
            return Err(io::ErrorKind::InvalidData.into());
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
}

/// Removes the Origin header when it is the DevTools frontend; `None` for any other origin.
fn drop_allowed_origin(head: &str, own_port: u16) -> Option<String> {
    let own_origin = format!("http://127.0.0.1:{own_port}");
    let mut kept = String::with_capacity(head.len());
    for line in head.split_inclusive("\r\n") {
        match line.split_once(':') {
            Some((name, value)) if name.eq_ignore_ascii_case("origin") => {
                let origin = value.trim();
                if origin != FRONTEND_ORIGIN && origin != own_origin {
                    return None;
                }
            }
            _ => kept.push_str(line),
        }
    }
    Some(kept)
}

/// Copies both ways until either side hangs up, then closes both so neither thread lingers.
fn pipe(client: TcpStream, server: TcpStream) -> io::Result<()> {
    let (mut client_in, mut server_out) = (client.try_clone()?, server.try_clone()?);
    let upload = thread::spawn(move || {
        let _ = io::copy(&mut client_in, &mut server_out);
        let _ = server_out.shutdown(Shutdown::Both);
    });
    let (mut server_in, mut client_out) = (server, client);
    let _ = io::copy(&mut server_in, &mut client_out);
    let _ = client_out.shutdown(Shutdown::Both);
    let _ = upload.join();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "GET /devtools/page/1 HTTP/1.1\r\nHost: 127.0.0.1:9\r\n";

    #[test]
    fn drops_only_the_frontend_origin() {
        let frontend = format!("{HEAD}Origin: {FRONTEND_ORIGIN}\r\n\r\n");
        assert_eq!(
            drop_allowed_origin(&frontend, 9).as_deref(),
            Some(format!("{HEAD}\r\n").as_str())
        );
        let local = format!("{HEAD}origin: http://127.0.0.1:9\r\n\r\n");
        assert!(drop_allowed_origin(&local, 9).is_some());
        let other = format!("{HEAD}Origin: https://evil.test\r\n\r\n");
        assert_eq!(drop_allowed_origin(&other, 9), None);
        let none = format!("{HEAD}\r\n");
        assert_eq!(
            drop_allowed_origin(&none, 9).as_deref(),
            Some(none.as_str())
        );
    }

    #[test]
    fn relays_to_upstream_without_the_origin() {
        let upstream = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let upstream_port = upstream.local_addr().unwrap().port();
        thread::spawn(move || {
            let (mut server, _) = upstream.accept().unwrap();
            let (head, _) = read_head(&mut server).unwrap();
            server.write_all(head.as_bytes()).unwrap();
        });

        let proxy_port = DevtoolsProxies::default().port_for(upstream_port).unwrap();
        let mut client = TcpStream::connect(("127.0.0.1", proxy_port)).unwrap();
        let request = format!("{HEAD}Origin: {FRONTEND_ORIGIN}\r\n\r\n");
        client.write_all(request.as_bytes()).unwrap();
        let mut echoed = String::new();
        client.read_to_string(&mut echoed).unwrap();

        assert_eq!(echoed, format!("{HEAD}\r\n"));
    }
}
