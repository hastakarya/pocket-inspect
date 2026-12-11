//! The one place that finds and runs the adb binary, so swapping in a bundled adb later is local.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const PAIRING_SERVICE: &str = "_adb-tls-pairing._tcp";
pub const CONNECT_SERVICE: &str = "_adb-tls-connect._tcp";
pub const CHROME_SOCKET: &str = "chrome_devtools_remote";
const DEVTOOLS_SOCKET: &str = "devtools_remote";

/// A command that opens no terminal window on Windows, where the release build has no console to
/// share. CREATE_NO_WINDOW rather than DETACHED_PROCESS, so the adb that scrcpy starts stays hidden too.
pub fn hidden_command(program: impl AsRef<OsStr>) -> Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

#[derive(Debug, PartialEq)]
pub struct DeviceEntry {
    pub serial: String,
    pub state: String,
    pub model: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct MdnsService {
    pub name: String,
    pub kind: String,
    pub address: String,
}

pub struct Adb {
    path: PathBuf,
}

impl Adb {
    pub fn locate() -> Result<Self, String> {
        find().map(|path| Self { path }).ok_or_else(|| {
            "adb not found. Install Android SDK Platform-Tools, then try again.".into()
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn mdns_services(&self) -> Result<Vec<MdnsService>, String> {
        Ok(parse_mdns_services(&self.run(&["mdns", "services"])?))
    }

    pub fn pair(&self, address: &str, password: &str) -> Result<(), String> {
        let output = self.run(&["pair", address, password]).map_err(explain)?;
        if output.contains("Successfully paired") {
            Ok(())
        } else {
            Err(explain(output.trim().to_string()))
        }
    }

    pub fn connect(&self, address: &str) -> Result<(), String> {
        let output = self.run(&["connect", address]).map_err(explain)?;
        // adb connect exits with 0 even when it fails, so only its output tells
        if output.contains("connected to") {
            Ok(())
        } else {
            Err(explain(output.trim().to_string()))
        }
    }

    pub fn devices(&self) -> Result<Vec<DeviceEntry>, String> {
        Ok(parse_devices(&self.run(&["devices", "-l"])?))
    }

    pub fn android_version(&self, serial: &str) -> Result<String, String> {
        self.getprop(serial, "ro.build.version.release")
    }

    /// The phone's own serial, the same whichever way adb reaches it.
    pub fn hardware_serial(&self, serial: &str) -> Result<String, String> {
        self.getprop(serial, "ro.serialno")
    }

    fn getprop(&self, serial: &str, property: &str) -> Result<String, String> {
        let output = self.run(&["-s", serial, "shell", "getprop", property])?;
        Ok(output.trim().to_string())
    }

    pub fn disconnect(&self, serial: &str) -> Result<(), String> {
        self.run(&["disconnect", serial]).map(|_| ())
    }

    /// Package of the app on the phone's screen, such as `com.android.chrome`.
    pub fn foreground_app(&self, serial: &str) -> Result<Option<String>, String> {
        let output = self.run(&["-s", serial, "shell", "dumpsys", "activity", "activities"])?;
        Ok(parse_foreground_app(&output))
    }

    /// DevTools sockets open on the phone: Chrome's, and one per app with WebView debugging on.
    pub fn devtools_sockets(&self, serial: &str) -> Result<Vec<String>, String> {
        let output = self.run(&["-s", serial, "shell", "cat", "/proc/net/unix"])?;
        Ok(parse_devtools_sockets(&output))
    }

    /// A local port forwarded to each socket, reusing earlier forwards so DevTools windows that
    /// are already open keep working. Forwards to sockets that are gone are removed.
    pub fn devtools_ports(
        &self,
        serial: &str,
        sockets: &[String],
    ) -> Result<Vec<(String, u16)>, String> {
        let forwards = parse_forwards(&self.run(&["forward", "--list"])?, serial);
        for (socket, port) in &forwards {
            if !sockets.contains(socket) {
                let _ = self.run(&["-s", serial, "forward", "--remove", &format!("tcp:{port}")]);
            }
        }
        sockets
            .iter()
            .map(|socket| {
                let known = forwards.iter().find(|(name, _)| name == socket);
                let port = match known {
                    Some((_, port)) => *port,
                    None => self.forward(serial, socket)?,
                };
                Ok((socket.clone(), port))
            })
            .collect()
    }

    fn forward(&self, serial: &str, socket: &str) -> Result<u16, String> {
        let remote = format!("localabstract:{socket}");
        let output = self.run(&["-s", serial, "forward", "tcp:0", &remote])?;
        output
            .lines()
            .find_map(|line| line.trim().parse().ok())
            .ok_or_else(|| format!("adb forward gave no port: {}", output.trim()))
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        let output = hidden_command(&self.path)
            .args(args)
            .output()
            .map_err(|err| format!("Could not run adb: {err}"))?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if output.status.success() {
            Ok(text)
        } else {
            Err(text.trim().to_string())
        }
    }
}

/// Apps opened from Finder or the Start menu don't get the shell's PATH, so the usual
/// install places are checked before PATH.
fn find() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "adb.exe" } else { "adb" };
    let env_dir = |key: &str| std::env::var_os(key).map(PathBuf::from);
    let mut candidates = Vec::new();

    for key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        candidates.extend(env_dir(key).map(|dir| dir.join("platform-tools")));
    }
    if let Some(home) = env_dir("HOME") {
        candidates.push(home.join("Library/Android/sdk/platform-tools"));
        candidates.push(home.join("Android/Sdk/platform-tools"));
    }
    candidates.extend(env_dir("LOCALAPPDATA").map(|dir| dir.join("Android/Sdk/platform-tools")));
    candidates.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    if let Some(path) = std::env::var_os("PATH") {
        candidates.extend(std::env::split_paths(&path));
    }
    // The adb bundled beside the app comes last: one already installed may be running its server
    // on port 5037, and two adb versions keep killing each other's server
    candidates.extend(
        std::env::current_exe()
            .ok()
            .and_then(|app| app.parent().map(PathBuf::from)),
    );

    candidates
        .into_iter()
        .map(|dir| dir.join(exe))
        .find(|path| path.is_file())
}

/// Turns adb's replies for a blocked network into steps people can follow, keeping adb's words.
/// macOS's Local Network permission blocks only phones on the Mac's own network, and a long-running
/// adb server started by an app without that permission stays blocked until it restarts.
fn explain(error: String) -> String {
    let blocked = error.contains("No route to host");
    let dropped = error.contains("protocol fault (couldn't read status message)");
    if !cfg!(target_os = "macos") || !(blocked || dropped) {
        return error;
    }
    let keep_open = if dropped {
        "Keep \"Pair device with pairing code\" open on the phone while pairing. "
    } else {
        ""
    };
    format!(
        "{keep_open}If it still fails, macOS may be blocking adb from your local network: turn \
        on Pocket Inspect in System Settings → Privacy & Security → Local Network, run \
        `adb kill-server` in Terminal, then try again. (adb said: {error})"
    )
}

/// Reads `adb mdns services`: a header line, then `name  service-type  ip:port` per service.
fn parse_mdns_services(output: &str) -> Vec<MdnsService> {
    output
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (name, kind, address) = (fields.next()?, fields.next()?, fields.next()?);
            let kind = kind.trim_end_matches('.');
            kind.starts_with("_adb").then(|| MdnsService {
                name: name.to_string(),
                kind: kind.to_string(),
                address: address.to_string(),
            })
        })
        .collect()
}

/// Reads `adb devices -l`: `serial  state  product:… model:Redmi_Note_8_Pro …` per device.
fn parse_devices(output: &str) -> Vec<DeviceEntry> {
    output
        .lines()
        .skip_while(|line| !line.starts_with("List of devices"))
        .skip(1)
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (serial, state) = (fields.next()?, fields.next()?);
            let model = fields.find_map(|field| field.strip_prefix("model:"));
            Some(DeviceEntry {
                serial: serial.to_string(),
                state: state.to_string(),
                model: model.map(|model| model.replace('_', " ")),
            })
        })
        .collect()
}

/// Reads the resumed activity, `ActivityRecord{982a8e0 u0 com.android.chrome/.Main t3255}`.
/// Android 11 calls the line `mResumedActivity:`, later versions `topResumedActivity=`.
fn parse_foreground_app(output: &str) -> Option<String> {
    let line = output
        .lines()
        .find(|line| line.contains("ResumedActivity"))?;
    let component = line.split_whitespace().find(|field| field.contains('/'))?;
    component.split('/').next().map(String::from)
}

/// Reads `/proc/net/unix`, whose last field is the socket path; abstract ones start with `@`.
/// Chrome's socket comes first, then the rest by name.
fn parse_devtools_sockets(output: &str) -> Vec<String> {
    let mut sockets: Vec<String> = output
        .lines()
        .filter_map(|line| line.split_whitespace().last()?.strip_prefix('@'))
        .filter(|name| name.contains(DEVTOOLS_SOCKET))
        .map(String::from)
        .collect();
    sockets.sort_by_key(|name| (name != CHROME_SOCKET, name.clone()));
    sockets.dedup();
    sockets
}

/// Reads `adb forward --list`: `serial  tcp:PORT  localabstract:NAME` per forward, keeping
/// this device's forwards to DevTools sockets.
fn parse_forwards(output: &str, serial: &str) -> Vec<(String, u16)> {
    output
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let [owner, local, remote] = fields.as_slice() else {
                return None;
            };
            let socket = remote.strip_prefix("localabstract:")?;
            let port = local.strip_prefix("tcp:")?.parse().ok()?;
            (*owner == serial && socket.contains(DEVTOOLS_SOCKET)).then(|| (socket.into(), port))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mdns_services_and_skips_the_header() {
        let output = "List of discovered mdns services\n\
            adb-R5CT-x1Y2\t_adb-tls-connect._tcp.\t192.168.1.20:37451\n\
            wd-abc123\t_adb-tls-pairing._tcp\t192.168.1.20:40123\n";

        assert_eq!(
            parse_mdns_services(output),
            vec![
                MdnsService {
                    name: "adb-R5CT-x1Y2".into(),
                    kind: CONNECT_SERVICE.into(),
                    address: "192.168.1.20:37451".into(),
                },
                MdnsService {
                    name: "wd-abc123".into(),
                    kind: PAIRING_SERVICE.into(),
                    address: "192.168.1.20:40123".into(),
                },
            ]
        );
    }

    #[test]
    fn empty_list_gives_no_services() {
        assert!(parse_mdns_services("List of discovered mdns services\n").is_empty());
    }

    #[test]
    fn parses_devices_after_daemon_noise() {
        let output = "* daemon started successfully\n\
            List of devices attached\n\
            10.0.0.5:42509 device product:begonia model:Redmi_Note_8_Pro transport_id:1\n\
            R5CT unauthorized usb:1-1 transport_id:2\n";

        assert_eq!(
            parse_devices(output),
            vec![
                DeviceEntry {
                    serial: "10.0.0.5:42509".into(),
                    state: "device".into(),
                    model: Some("Redmi Note 8 Pro".into()),
                },
                DeviceEntry {
                    serial: "R5CT".into(),
                    state: "unauthorized".into(),
                    model: None,
                },
            ]
        );
    }

    #[test]
    fn finds_devtools_forwards_for_one_device() {
        let output = "R5CT tcp:5000 localabstract:chrome_devtools_remote\n\
            10.0.0.5:42509 tcp:6000 localabstract:other\n\
            10.0.0.5:42509 tcp:60549 localabstract:chrome_devtools_remote\n\
            10.0.0.5:42509 tcp:60550 localabstract:webview_devtools_remote_20216\n";

        assert_eq!(
            parse_forwards(output, "10.0.0.5:42509"),
            vec![
                ("chrome_devtools_remote".into(), 60549),
                ("webview_devtools_remote_20216".into(), 60550),
            ]
        );
        assert!(parse_forwards(output, "missing").is_empty());
    }

    #[test]
    fn explains_a_blocked_local_network_on_macos() {
        let blocked = "failed to connect to '10.0.0.5:37589': No route to host".to_string();
        let dropped = "error: protocol fault (couldn't read status message): Undefined error: 0";
        let other = "Failed: Wrong password or connection was dropped.".to_string();

        assert_eq!(explain(other.clone()), other);
        if cfg!(target_os = "macos") {
            assert!(explain(blocked.clone()).contains("Local Network"));
            assert!(explain(blocked).ends_with("No route to host)"));
            assert!(explain(dropped.to_string()).starts_with("Keep \"Pair device"));
        } else {
            assert_eq!(explain(blocked.clone()), blocked);
        }
    }

    #[test]
    fn reads_the_foreground_app() {
        let android_11 = "  mResumedActivity: ActivityRecord{982a8e0 u0 \
            com.android.chrome/com.google.android.apps.chrome.Main t3255}\n";
        let android_14 =
            "  topResumedActivity=ActivityRecord{5c1 u0 com.example.app/.MainActivity t12}\n";

        assert_eq!(
            parse_foreground_app(android_11).as_deref(),
            Some("com.android.chrome")
        );
        assert_eq!(
            parse_foreground_app(android_14).as_deref(),
            Some("com.example.app")
        );
        assert_eq!(parse_foreground_app("nothing resumed\n"), None);
    }

    #[test]
    fn lists_devtools_sockets_with_chrome_first() {
        let output = "Num RefCount Protocol Flags Type St Inode Path\n\
            0000: 00000002 00000000 00010000 0001 01 1 @webview_devtools_remote_20216\n\
            0000: 00000003 00000000 00000000 0001 03 2 @webview_devtools_remote_20216\n\
            0000: 00000002 00000000 00010000 0001 01 3 @chrome_devtools_remote\n\
            0000: 00000002 00000000 00010000 0001 01 4 /dev/socket/zygote\n\
            0000: 00000002 00000000 00010000 0001 01 5 @jdwp-control\n\
            0000: 00000002 00000000 00010000 0001 01 6\n";

        assert_eq!(
            parse_devtools_sockets(output),
            vec!["chrome_devtools_remote", "webview_devtools_remote_20216"]
        );
    }
}
