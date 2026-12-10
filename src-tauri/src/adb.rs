//! The one place that finds and runs the adb binary, so swapping in a bundled adb later is local.

use std::path::PathBuf;
use std::process::Command;

pub const PAIRING_SERVICE: &str = "_adb-tls-pairing._tcp";
pub const CONNECT_SERVICE: &str = "_adb-tls-connect._tcp";
const CHROME_SOCKET: &str = "localabstract:chrome_devtools_remote";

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

    pub fn mdns_services(&self) -> Result<Vec<MdnsService>, String> {
        Ok(parse_mdns_services(&self.run(&["mdns", "services"])?))
    }

    pub fn pair(&self, address: &str, password: &str) -> Result<(), String> {
        let output = self.run(&["pair", address, password])?;
        if output.contains("Successfully paired") {
            Ok(())
        } else {
            Err(output.trim().to_string())
        }
    }

    pub fn connect(&self, address: &str) -> Result<(), String> {
        let output = self.run(&["connect", address])?;
        // adb connect exits with 0 even when it fails, so only its output tells
        if output.contains("connected to") {
            Ok(())
        } else {
            Err(output.trim().to_string())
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

    /// Local port forwarded to Chrome's DevTools socket on the phone, reusing an earlier one
    /// so DevTools windows that are already open keep working.
    pub fn devtools_port(&self, serial: &str) -> Result<u16, String> {
        if let Some(port) = parse_forward_port(&self.run(&["forward", "--list"])?, serial) {
            return Ok(port);
        }
        let output = self.run(&["-s", serial, "forward", "tcp:0", CHROME_SOCKET])?;
        output
            .lines()
            .find_map(|line| line.trim().parse().ok())
            .ok_or_else(|| format!("adb forward gave no port: {}", output.trim()))
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        let output = Command::new(&self.path)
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

/// Reads `adb forward --list`: `serial  tcp:PORT  localabstract:NAME` per forward.
fn parse_forward_port(output: &str, serial: &str) -> Option<u16> {
    output.lines().find_map(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        match fields.as_slice() {
            [owner, local, remote] if *owner == serial && *remote == CHROME_SOCKET => {
                local.strip_prefix("tcp:")?.parse().ok()
            }
            _ => None,
        }
    })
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
    fn finds_the_chrome_forward_for_one_device() {
        let output = "R5CT tcp:5000 localabstract:chrome_devtools_remote\n\
            10.0.0.5:42509 tcp:6000 localabstract:other\n\
            10.0.0.5:42509 tcp:60549 localabstract:chrome_devtools_remote\n";

        assert_eq!(parse_forward_port(output, "10.0.0.5:42509"), Some(60549));
        assert_eq!(parse_forward_port(output, "missing"), None);
    }
}
