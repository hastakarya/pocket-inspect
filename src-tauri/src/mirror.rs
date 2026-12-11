//! Mirror screen: the bundled scrcpy shows the phone's whole screen in its own window and sends
//! clicks and typing back to the phone, over the same adb connection.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::adb::{Adb, hidden_command};

/// One scrcpy per phone serial. The number tells a mirror apart from a newer one for the same
/// phone, so a closing window never forgets a mirror started after it.
#[derive(Default)]
pub struct Mirrors {
    running: Arc<Mutex<HashMap<String, (u64, Child)>>>,
    started: AtomicU64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct MirrorStopped {
    serial: String,
    error: Option<String>,
}

impl Mirrors {
    pub fn stop_all(&self) {
        if let Ok(mut running) = self.running.lock() {
            for (_, (_, mut child)) in running.drain() {
                stop(&mut child);
            }
        }
    }
}

#[tauri::command]
pub fn start_mirror(
    serial: String,
    app: AppHandle,
    mirrors: State<'_, Mirrors>,
) -> Result<(), String> {
    let mut running = lock(&mirrors.running)?;
    if running.contains_key(&serial) {
        return Ok(());
    }
    let server = app
        .path()
        .resource_dir()
        .map_err(|err| format!("Screen mirroring isn't available: {err}"))?
        .join("scrcpy-server");
    let adb = Adb::locate()?;
    // Audio stays on the phone: scrcpy would otherwise move it to this computer
    let mut child = hidden_command(scrcpy()?)
        .args([&format!("--serial={serial}"), "--no-audio"])
        .env("ADB", adb.path())
        .env("SCRCPY_SERVER_PATH", server)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("Couldn't start screen mirroring: {err}"))?;

    let id = mirrors.started.fetch_add(1, Ordering::Relaxed);
    let stderr = child.stderr.take();
    running.insert(serial.clone(), (id, child));
    let all = Arc::clone(&mirrors.running);
    std::thread::spawn(move || {
        // scrcpy closes stderr only when it exits, so reading to the end waits for that
        let error = stderr.and_then(last_error);
        let ended = all.lock().ok().and_then(|mut running| {
            let ours = running
                .get(&serial)
                .is_some_and(|(current, _)| *current == id);
            ours.then(|| running.remove(&serial)).flatten()
        });
        if let Some((_, mut child)) = ended {
            let _ = child.wait();
            let _ = app.emit("mirror-stopped", MirrorStopped { serial, error });
        }
    });
    Ok(())
}

#[tauri::command]
pub fn stop_mirror(serial: String, mirrors: State<'_, Mirrors>) -> Result<(), String> {
    if let Some((_, mut child)) = lock(&mirrors.running)?.remove(&serial) {
        stop(&mut child);
    }
    Ok(())
}

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, String> {
    mutex
        .lock()
        .map_err(|_| "Screen mirroring stopped working. Restart the app.".to_string())
}

/// The scrcpy Tauri bundles beside the app, matching the bundled scrcpy-server.
fn scrcpy() -> Result<PathBuf, String> {
    let exe = if cfg!(windows) {
        "scrcpy.exe"
    } else {
        "scrcpy"
    };
    std::env::current_exe()
        .ok()
        .and_then(|app| app.parent().map(|dir| dir.join(exe)))
        .filter(|path| path.is_file())
        .ok_or_else(|| "Screen mirroring isn't available: scrcpy is missing from the app.".into())
}

/// scrcpy prints failures as `ERROR: …` lines on stderr; the last one says why it stopped.
fn last_error(stderr: impl Read) -> Option<String> {
    BufReader::new(stderr)
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| {
            line.strip_prefix("ERROR:")
                .map(|rest| rest.trim().to_string())
        })
        .last()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_scrcpy_error() {
        let stderr = "INFO: scrcpy 5.0.1\nERROR: Could not find any ADB device\n\
                      ERROR: Server connection failed\nWARN: done\n";
        assert_eq!(
            last_error(stderr.as_bytes()).as_deref(),
            Some("Server connection failed")
        );
        assert_eq!(last_error("INFO: Renderer: metal\n".as_bytes()), None);
    }
}
