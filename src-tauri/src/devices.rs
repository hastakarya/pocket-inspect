//! Commands for the Connected screen: devices, their Chrome pages, and disconnecting.

use serde::Serialize;
use tauri::State;

use crate::adb::Adb;
use crate::devtools::{self, Page};
use crate::proxy::DevtoolsProxies;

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
        let devices = Adb::locate()?.devices()?;
        Ok(devices
            .into_iter()
            .map(|entry| Device {
                name: entry.model.unwrap_or_else(|| entry.serial.clone()),
                wireless: entry.serial.contains(':') || entry.serial.contains("._adb-tls-connect"),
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

#[tauri::command]
pub async fn list_pages(
    serial: String,
    proxies: State<'_, DevtoolsProxies>,
) -> Result<Vec<Page>, String> {
    let port = blocking(move || Adb::locate()?.devtools_port(&serial)).await?;
    let proxy = proxies.port_for(port)?;
    blocking(move || devtools::fetch_pages(port, proxy)).await
}

#[tauri::command]
pub async fn disconnect_device(serial: String) -> Result<(), String> {
    blocking(move || Adb::locate()?.disconnect(&serial)).await
}
