//! The one place that finds and runs the adb binary, so swapping in a bundled adb later is local.

use std::path::PathBuf;
use std::process::Command;

pub const PAIRING_SERVICE: &str = "_adb-tls-pairing._tcp";
pub const CONNECT_SERVICE: &str = "_adb-tls-connect._tcp";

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
}
