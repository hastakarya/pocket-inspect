//! Reads the page list from a DevTools HTTP endpoint on the phone (Chrome's, or an app's
//! WebView), reached through an adb forward.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::adb::CHROME_SOCKET;

const TIMEOUT: Duration = Duration::from_secs(3);
const HOSTED_FRONTEND: &str = "https://chrome-devtools-frontend.appspot.com/";
pub const WEBVIEW_SOCKET: &str = "webview_devtools_remote_";

/// The pages of one app on the phone: Chrome, or an app showing pages in a WebView.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageGroup {
    /// "Chrome", else the app's package name, such as `com.example.app`.
    pub app: String,
    pub webview: bool,
    pub pages: Vec<Page>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub id: String,
    pub title: String,
    pub url: String,
    /// Missing while another DevTools window is attached to the page.
    pub devtools_url: Option<String>,
    pub favicon_url: Option<String>,
    /// On the phone's screen right now.
    pub active: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    id: String,
    title: String,
    url: String,
    #[serde(rename = "type")]
    kind: String,
    devtools_frontend_url: Option<String>,
    favicon_url: Option<String>,
    /// JSON text from WebViews, such as `{"visible":true,"empty":false,…}`; empty from Chrome.
    #[serde(default)]
    description: String,
}

#[derive(Default, Deserialize)]
struct Description {
    #[serde(default)]
    visible: bool,
    #[serde(default)]
    empty: bool,
}

#[derive(Deserialize)]
struct Version {
    #[serde(rename = "Android-Package")]
    package: Option<String>,
}

/// Pages behind `socket`'s adb forward on `port`, with DevTools links routed through `proxy`.
/// `foreground` is the package of the app on the phone's screen, which marks the active page.
pub fn fetch_group(
    socket: &str,
    port: u16,
    proxy: u16,
    foreground: Option<&str>,
) -> Result<PageGroup, String> {
    let mut pages = match get(port, "/json/list")? {
        Some(body) => parse_pages(&body, port, proxy)?,
        None => Vec::new(),
    };
    let package = if pages.is_empty() {
        None
    } else {
        get(port, "/json/version")
            .ok()
            .flatten()
            .and_then(|body| serde_json::from_str::<Version>(&body).ok()?.package)
    };
    let on_screen = package.is_some() && package.as_deref() == foreground;
    if !on_screen {
        pages.iter_mut().for_each(|page| page.active = false);
    } else if socket == CHROME_SOCKET {
        // Chrome flags no tab as visible, but lists the tab it shows first
        pages
            .iter_mut()
            .enumerate()
            .for_each(|(i, page)| page.active = i == 0);
    }
    Ok(PageGroup {
        app: match package {
            _ if socket == CHROME_SOCKET => "Chrome".to_string(),
            Some(package) => package,
            None => socket.to_string(),
        },
        webview: socket.starts_with(WEBVIEW_SOCKET),
        pages,
    })
}

/// The body of a GET to the DevTools endpoint; `None` when the socket on the phone is gone.
fn get(port: u16, path: &str) -> Result<Option<String>, String> {
    let fail = |err: std::io::Error| format!("Could not read pages from the phone: {err}");
    let mut stream = TcpStream::connect(("127.0.0.1", port)).map_err(fail)?;
    stream.set_read_timeout(Some(TIMEOUT)).map_err(fail)?;
    // Chrome only answers when Host is an IP or localhost, and builds its URLs from it.
    // Chrome 158 drops HTTP/1.0 requests unanswered, so ask with HTTP/1.1.
    let request =
        format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).map_err(fail)?;
    let response = read_response(&mut stream).map_err(fail)?;

    // With the browser or app closed its socket is gone, so adb hangs up without a reply
    if response.is_empty() {
        return Ok(None);
    }
    let response = String::from_utf8_lossy(&response);
    let (_, body) = response
        .split_once("\r\n\r\n")
        .ok_or("The phone sent an unexpected reply.")?;
    Ok(Some(body.to_string()))
}

/// Reads one HTTP reply. Chrome keeps the socket open after answering, so stop at Content-Length.
fn read_response(stream: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut response = Vec::new();
    let mut chunk = [0; 8192];
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Ok(response);
        }
        response.extend_from_slice(&chunk[..read]);
        if let Some(total) = reply_length(&response)
            && response.len() >= total
        {
            return Ok(response);
        }
    }
}

/// Header length plus Content-Length, once the whole header has arrived.
fn reply_length(response: &[u8]) -> Option<usize> {
    let header_end = response.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    let header = String::from_utf8_lossy(&response[..header_end]);
    let body_length = header.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())?
    })?;
    Some(header_end + body_length)
}

fn parse_pages(body: &str, port: u16, proxy: u16) -> Result<Vec<Page>, String> {
    let targets: Vec<Target> = serde_json::from_str(body)
        .map_err(|err| format!("The phone sent an unexpected page list: {err}"))?;
    let upstream = format!("127.0.0.1:{port}");
    let local = format!("http://{upstream}/");

    Ok(targets
        .into_iter()
        .filter(|target| target.kind == "page")
        .map(|target| Page {
            devtools_url: target
                .devtools_frontend_url
                .map(|url| {
                    if let Some(path) = url.strip_prefix('/') {
                        format!("{local}{path}")
                    } else {
                        url
                    }
                })
                // Only ever hand Chrome's own DevTools pages to the browser
                .filter(|url| url.starts_with(HOSTED_FRONTEND) || url.starts_with(&local))
                // Chrome refuses the frontend's origin, so connect through the proxy that drops it
                .map(|url| url.replace(&upstream, &format!("127.0.0.1:{proxy}"))),
            // Only web addresses, so a page can't point the app at a local file
            favicon_url: target
                .favicon_url
                .filter(|url| url.starts_with("https://") || url.starts_with("http://")),
            title: if target.title.is_empty() {
                target.url.clone()
            } else {
                target.title
            },
            // A WebView hidden behind the app's own screens can still say visible; such ones
            // are empty, like an ad loaded off screen
            active: serde_json::from_str::<Description>(&target.description)
                .map(|state| state.visible && !state.empty)
                .unwrap_or_default(),
            id: target.id,
            url: target.url,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_reading_at_content_length() {
        let reply = b"HTTP/1.1 200 OK\r\nContent-Length:2\r\n\r\n[]";
        assert_eq!(reply_length(reply), Some(reply.len()));
        assert_eq!(reply_length(b"HTTP/1.1 200 OK\r\nContent-Len"), None);
        assert_eq!(read_response(&mut &reply[..]).unwrap(), reply);
    }

    #[test]
    fn keeps_pages_and_their_devtools_links() {
        let body = r#"[
            {"id": "1", "title": "Shop", "type": "page", "url": "http://10.0.0.2:5173/",
             "faviconUrl": "http://10.0.0.2:5173/favicon.ico",
             "devtoolsFrontendUrl": "https://chrome-devtools-frontend.appspot.com/serve_rev/@abc/inspector.html?ws=127.0.0.1:9000/devtools/page/1"},
            {"id": "2", "title": "", "type": "page", "url": "chrome://newtab/",
             "faviconUrl": "file:///sdcard/icon.png",
             "devtoolsFrontendUrl": "/devtools/inspector.html?ws=127.0.0.1:9000/devtools/page/2"},
            {"id": "3", "title": "Attached", "type": "page", "url": "https://a.test/",
             "description": "{\"visible\":true,\"empty\":false}"},
            {"id": "4", "title": "Worker", "type": "service_worker", "url": "https://a.test/sw.js"},
            {"id": "5", "title": "Odd", "type": "page", "url": "https://b.test/",
             "devtoolsFrontendUrl": "https://evil.test/inspector.html"}
        ]"#;

        let pages = parse_pages(body, 9000, 9100).unwrap();

        assert_eq!(pages.len(), 4);
        let hosted = pages[0].devtools_url.as_deref().unwrap();
        assert!(hosted.starts_with(HOSTED_FRONTEND));
        assert!(hosted.ends_with("?ws=127.0.0.1:9100/devtools/page/1"));
        assert_eq!(
            pages[0].favicon_url.as_deref(),
            Some("http://10.0.0.2:5173/favicon.ico")
        );
        assert_eq!(pages[1].favicon_url, None);
        assert_eq!(pages[1].title, "chrome://newtab/");
        assert_eq!(
            pages[1].devtools_url.as_deref(),
            Some("http://127.0.0.1:9100/devtools/inspector.html?ws=127.0.0.1:9100/devtools/page/2")
        );
        assert_eq!(pages[2].devtools_url, None);
        assert!(pages[2].active);
        assert!(!pages[0].active);
        assert_eq!(pages[3].devtools_url, None);
    }
}
