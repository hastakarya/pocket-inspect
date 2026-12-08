//! QR pairing: show a code, wait for the phone to advertise it over mDNS, then pair and connect.

use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use rand::distr::{Alphanumeric, SampleString};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::adb::{Adb, CONNECT_SERVICE, MdnsService, PAIRING_SERVICE};

const POLL_INTERVAL: Duration = Duration::from_secs(1);
// The phone usually offers its connect service at once; this covers a slow Wi-Fi network
const CONNECT_ATTEMPTS: u32 = 10;

/// Counts pairing sessions so a running one can tell it has been replaced and stop.
#[derive(Default)]
pub struct PairingSessions(AtomicU64);

#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum PairingStatus {
    Pairing,
    Connected { address: String },
    Failed { message: String },
}

/// Starts a new pairing session and returns the QR payload for Android's
/// "Pair device with QR code". Progress arrives as `pairing-status` events.
#[tauri::command]
pub fn start_pairing(
    app: AppHandle,
    sessions: State<'_, PairingSessions>,
) -> Result<String, String> {
    let adb = Adb::locate()?;
    let session = sessions.0.fetch_add(1, Ordering::SeqCst) + 1;
    let name = format!("wd-{}", random_code(10));
    let password = random_code(12);
    let payload = format!("WIFI:T:ADB;S:{name};P:{password};;");

    thread::spawn(move || {
        let status = match pair_when_scanned(&app, session, &adb, &name, &password) {
            Ok(None) => return,
            Ok(Some(address)) => PairingStatus::Connected { address },
            Err(message) => PairingStatus::Failed { message },
        };
        emit(&app, session, status);
    });

    Ok(payload)
}

/// `Ok(None)` means a newer session replaced this one.
fn pair_when_scanned(
    app: &AppHandle,
    session: u64,
    adb: &Adb,
    name: &str,
    password: &str,
) -> Result<Option<String>, String> {
    let pairing = loop {
        if !is_current(app, session) {
            return Ok(None);
        }
        let services = adb.mdns_services()?;
        if let Some(found) = find(services, PAIRING_SERVICE, |service| service.name == name) {
            break found;
        }
        thread::sleep(POLL_INTERVAL);
    };

    emit(app, session, PairingStatus::Pairing);
    adb.pair(&pairing.address, password)?;

    let phone = host(&pairing.address);
    for _ in 0..CONNECT_ATTEMPTS {
        let services = adb.mdns_services()?;
        if let Some(found) = find(services, CONNECT_SERVICE, |service| {
            host(&service.address) == phone
        }) {
            adb.connect(&found.address)?;
            return Ok(Some(found.address));
        }
        thread::sleep(POLL_INTERVAL);
    }
    Err(
        "Paired, but the phone isn't offering a connection. Check Wireless debugging is still on."
            .into(),
    )
}

fn find(
    services: Vec<MdnsService>,
    kind: &str,
    matches: impl Fn(&MdnsService) -> bool,
) -> Option<MdnsService> {
    services
        .into_iter()
        .find(|service| service.kind == kind && matches(service))
}

/// `192.168.1.20:40123` → `192.168.1.20`; also works for `[fe80::1]:40123`.
fn host(address: &str) -> &str {
    address.rsplit_once(':').map_or(address, |(host, _)| host)
}

fn random_code(len: usize) -> String {
    Alphanumeric.sample_string(&mut rand::rng(), len)
}

fn is_current(app: &AppHandle, session: u64) -> bool {
    app.state::<PairingSessions>().0.load(Ordering::SeqCst) == session
}

fn emit(app: &AppHandle, session: u64, status: PairingStatus) {
    if is_current(app, session)
        && let Err(err) = app.emit("pairing-status", status)
    {
        eprintln!("Could not send pairing status: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_drops_the_port() {
        assert_eq!(host("192.168.1.20:40123"), "192.168.1.20");
        assert_eq!(host("[fe80::1]:40123"), "[fe80::1]");
    }

    #[test]
    fn random_code_has_the_asked_length() {
        let code = random_code(12);
        assert_eq!(code.len(), 12);
        assert!(code.chars().all(|c| c.is_ascii_alphanumeric()));
    }
}
