//! Reads the page list from Chrome's DevTools HTTP endpoint, reached through an adb forward.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const TIMEOUT: Duration = Duration::from_secs(3);
const HOSTED_FRONTEND: &str = "https://chrome-devtools-frontend.appspot.com/";

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub id: String,
    pub title: String,
    pub url: String,
    /// Missing while another DevTools window is attached to the page.
    pub devtools_url: Option<String>,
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
}

pub fn fetch_pages(port: u16) -> Result<Vec<Page>, String> {
    let fail = |err: std::io::Error| format!("Could not read pages from Chrome: {err}");
    let mut stream = TcpStream::connect(("127.0.0.1", port)).map_err(fail)?;
    stream.set_read_timeout(Some(TIMEOUT)).map_err(fail)?;
    // Chrome only answers when Host is an IP or localhost, and builds its URLs from it
    write!(
        stream,
        "GET /json/list HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n\r\n"
    )
    .map_err(fail)?;
    let mut response = Vec::new();
    stream.read_to_end(&mut response).map_err(fail)?;

    // With Chrome closed the socket on the phone is gone, so adb hangs up without a reply
    if response.is_empty() {
        return Ok(Vec::new());
    }
    let response = String::from_utf8_lossy(&response);
    let (_, body) = response
        .split_once("\r\n\r\n")
        .ok_or("Chrome sent an unexpected reply.")?;
    parse_pages(body, port)
}

fn parse_pages(body: &str, port: u16) -> Result<Vec<Page>, String> {
    let targets: Vec<Target> = serde_json::from_str(body)
        .map_err(|err| format!("Chrome sent an unexpected page list: {err}"))?;
    let local = format!("http://127.0.0.1:{port}/");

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
                .filter(|url| url.starts_with(HOSTED_FRONTEND) || url.starts_with(&local)),
            title: if target.title.is_empty() {
                target.url.clone()
            } else {
                target.title
            },
            id: target.id,
            url: target.url,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_pages_and_their_devtools_links() {
        let body = r#"[
            {"id": "1", "title": "Shop", "type": "page", "url": "http://10.0.0.2:5173/",
             "devtoolsFrontendUrl": "https://chrome-devtools-frontend.appspot.com/serve_rev/@abc/inspector.html?ws=127.0.0.1:9000/devtools/page/1"},
            {"id": "2", "title": "", "type": "page", "url": "chrome://newtab/",
             "devtoolsFrontendUrl": "/devtools/inspector.html?ws=127.0.0.1:9000/devtools/page/2"},
            {"id": "3", "title": "Attached", "type": "page", "url": "https://a.test/"},
            {"id": "4", "title": "Worker", "type": "service_worker", "url": "https://a.test/sw.js"},
            {"id": "5", "title": "Odd", "type": "page", "url": "https://b.test/",
             "devtoolsFrontendUrl": "https://evil.test/inspector.html"}
        ]"#;

        let pages = parse_pages(body, 9000).unwrap();

        assert_eq!(pages.len(), 4);
        assert!(
            pages[0]
                .devtools_url
                .as_deref()
                .unwrap()
                .starts_with(HOSTED_FRONTEND)
        );
        assert_eq!(pages[1].title, "chrome://newtab/");
        assert_eq!(
            pages[1].devtools_url.as_deref(),
            Some("http://127.0.0.1:9000/devtools/inspector.html?ws=127.0.0.1:9000/devtools/page/2")
        );
        assert_eq!(pages[2].devtools_url, None);
        assert_eq!(pages[3].devtools_url, None);
    }
}
