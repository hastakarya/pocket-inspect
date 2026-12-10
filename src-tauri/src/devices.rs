//! Commands for the Connected screen: devices, their pages in Chrome and in app WebViews,
//! and disconnecting.

use std::collections::HashSet;
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;

use crate::adb::{Adb, CHROME_SOCKET, DeviceEntry};
use crate::devtools::{self, PageGroup, WEBVIEW_SOCKET};
use crate::proxy::DevtoolsProxies;

const MDNS_SUFFIX: &str = "._adb-tls-connect._tcp";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    serial: String,
    name: String,
    /// adb's state: `device` when usable, else `offline` or `unauthorized`.
    state: String,
    wireless: bool,
}

/// Runs adb work off the async runtime, since every adb call blocks until the process exits.
pub async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|err| format!("Stopped unexpectedly: {err}"))?
}

#[tauri::command]
pub async fn list_devices() -> Result<Vec<Device>, String> {
    blocking(|| {
        let adb = Adb::locate()?;
        let phones = group_by_phone(adb.devices()?, |serial| phone_id(&adb, serial));
        Ok(phones
            .into_iter()
            // Show the IP address & port over adb's mDNS name, which means nothing to people
            .filter_map(|links| {
                links
                    .into_iter()
                    .min_by_key(|e| e.serial.ends_with(MDNS_SUFFIX))
            })
            .map(|entry| Device {
                name: entry.model.unwrap_or_else(|| entry.serial.clone()),
                wireless: entry.serial.contains(':') || entry.serial.ends_with(MDNS_SUFFIX),
                state: entry.state,
                serial: entry.serial,
            })
            .collect())
    })
    .await
}

#[tauri::command]
pub async fn android_version(serial: String) -> Result<String, String> {
    blocking(move || Adb::locate()?.android_version(&serial)).await
}

/// Sockets named like DevTools that gave no page list, such as an app's JavaScript engine or a
/// Stetho inspector. Some never answer, so asking them again would slow every refresh.
#[derive(Default)]
pub struct SkippedSockets(Mutex<HashSet<String>>);

/// Chrome's and WebView sockets always serve pages, so a failure there is passing, not a reason
/// to stop asking.
fn serves_pages(socket: &str) -> bool {
    socket == CHROME_SOCKET || socket.starts_with(WEBVIEW_SOCKET)
}

#[tauri::command]
pub async fn list_pages(
    serial: String,
    proxies: State<'_, DevtoolsProxies>,
    skipped: State<'_, SkippedSockets>,
) -> Result<Vec<PageGroup>, String> {
    let lock_failed = |_| "The page list is unavailable.".to_string();
    let skip = skipped.0.lock().map_err(lock_failed)?.clone();
    let (ports, foreground) = blocking(move || {
        let adb = Adb::locate()?;
        let mut sockets = adb.devtools_sockets(&serial)?;
        sockets.retain(|socket| !skip.contains(socket));
        // Without it no page is marked active, which beats hiding the list
        let foreground = adb.foreground_app(&serial).ok().flatten();
        Ok((adb.devtools_ports(&serial, &sockets)?, foreground))
    })
    .await?;

    // Every socket is asked at once, so a slow one doesn't hold up the rest
    let mut jobs = Vec::new();
    for (socket, port) in ports {
        // shortcut: proxies for WebView sockets that have closed keep listening until the app
        // quits; clean them up if long sessions show many of them
        let proxy = proxies.port_for(port)?;
        let foreground = foreground.clone();
        let name = socket.clone();
        let fetch = move || devtools::fetch_group(&name, port, proxy, foreground.as_deref());
        jobs.push((socket, tauri::async_runtime::spawn(blocking(fetch))));
    }

    let mut groups = Vec::new();
    let mut first_error = None;
    for (socket, job) in jobs {
        let result = job
            .await
            .map_err(|err| format!("Stopped unexpectedly: {err}"))?;
        match result {
            Ok(group) if !group.pages.is_empty() => groups.push(group),
            Ok(_) => {}
            // One app closing between the listing and the read shouldn't hide the others
            Err(err) if serves_pages(&socket) => {
                first_error.get_or_insert(err);
            }
            Err(_) => {
                skipped.0.lock().map_err(lock_failed)?.insert(socket);
            }
        }
    }
    match first_error {
        Some(err) if groups.is_empty() => Err(err),
        _ => Ok(groups),
    }
}

#[tauri::command]
pub async fn disconnect_device(serial: String) -> Result<(), String> {
    blocking(move || {
        let adb = Adb::locate()?;
        let phones = group_by_phone(adb.devices()?, |serial| phone_id(&adb, serial));
        let links = phones
            .into_iter()
            .find(|links| links.iter().any(|entry| entry.serial == serial))
            .map(|links| links.into_iter().map(|entry| entry.serial).collect())
            .unwrap_or_else(|| vec![serial]);
        links.iter().try_for_each(|link| adb.disconnect(link))
    })
    .await
}

/// Groups adb's entries by phone, since one phone can be reached twice: by `adb connect` and by
/// adb's own mDNS reconnect. Only usable entries sharing a model are asked for `phone_id`, so a
/// lone phone costs no extra adb call.
fn group_by_phone(
    entries: Vec<DeviceEntry>,
    phone_id: impl Fn(&str) -> Option<String>,
) -> Vec<Vec<DeviceEntry>> {
    fn usable_model(entry: &DeviceEntry) -> Option<&str> {
        (entry.state == "device")
            .then_some(entry.model.as_deref())
            .flatten()
    }
    let ids: Vec<Option<String>> = entries
        .iter()
        .map(|entry| {
            let model = usable_model(entry)?;
            let twins = entries
                .iter()
                .filter(|other| usable_model(other) == Some(model));
            (twins.count() > 1)
                .then(|| phone_id(&entry.serial))
                .flatten()
        })
        .collect();

    let mut phones: Vec<(Option<String>, Vec<DeviceEntry>)> = Vec::new();
    for (id, entry) in ids.into_iter().zip(entries) {
        match phones
            .iter_mut()
            .find(|(other, _)| id.is_some() && *other == id)
        {
            Some((_, links)) => links.push(entry),
            None => phones.push((id, vec![entry])),
        }
    }
    phones.into_iter().map(|(_, links)| links).collect()
}

/// The phone's own serial, read from the mDNS name when there is one.
fn phone_id(adb: &Adb, serial: &str) -> Option<String> {
    serial_in_mdns_name(serial).or_else(|| adb.hardware_serial(serial).ok())
}

/// adb names phones it found by mDNS `adb-<serial>-<random>._adb-tls-connect._tcp`.
fn serial_in_mdns_name(name: &str) -> Option<String> {
    let (serial, _) = name
        .strip_suffix(MDNS_SUFFIX)?
        .strip_prefix("adb-")?
        .rsplit_once('-')?;
    Some(serial.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(serial: &str, state: &str, model: &str) -> DeviceEntry {
        DeviceEntry {
            serial: serial.into(),
            state: state.into(),
            model: Some(model.into()),
        }
    }

    #[test]
    fn groups_two_links_to_one_phone() {
        let mdns = format!("adb-abc123-D5pPfu{MDNS_SUFFIX}");
        let entries = vec![
            entry("192.168.0.156:42313", "device", "Redmi"),
            entry(&mdns, "device", "Redmi"),
            entry("192.168.0.157:5555", "device", "Pixel"),
            entry("192.168.0.158:5555", "offline", "Redmi"),
        ];
        let asked = std::cell::RefCell::new(Vec::new());

        let phones = group_by_phone(entries, |serial| {
            asked.borrow_mut().push(serial.to_string());
            Some("abc123".to_string())
        });

        let sizes: Vec<usize> = phones.iter().map(Vec::len).collect();
        assert_eq!(sizes, vec![2, 1, 1]);
        assert_eq!(
            *asked.borrow(),
            vec!["192.168.0.156:42313".to_string(), mdns]
        );
    }

    #[test]
    fn reads_the_serial_from_an_mdns_name() {
        let name = format!("adb-wsy9vwlrkrjjv4cm-D5pPfu{MDNS_SUFFIX}");
        assert_eq!(
            serial_in_mdns_name(&name).as_deref(),
            Some("wsy9vwlrkrjjv4cm")
        );
        assert_eq!(serial_in_mdns_name("192.168.0.156:42313"), None);
    }
}
