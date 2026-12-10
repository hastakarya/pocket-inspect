//! The iPhone setup screens: whether an iPhone is plugged in and trusts this Mac, and opening
//! the Mac apps the setup steps happen in. Debugging itself is Safari's Web Inspector.

use serde::Serialize;

use crate::devices::blocking;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum IphoneStatus {
    None,
    /// Plugged in, but no one has tapped Trust on it for this Mac yet.
    Untrusted,
    Trusted,
}

#[tauri::command]
pub async fn iphone_status() -> Result<IphoneStatus, String> {
    blocking(usbmuxd::status).await
}

/// Opens one of the Mac apps the setup steps point to. Only these two, since the name comes
/// from the web view.
#[tauri::command]
pub async fn open_mac_app(app: String) -> Result<(), String> {
    if app != "Finder" && app != "Safari" {
        return Err(format!("Can't open {app}."));
    }
    let status = std::process::Command::new("open")
        .args(["-a", &app])
        .status()
        .map_err(|err| format!("Couldn't open {app}: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Couldn't open {app}."))
    }
}

/// usbmuxd is the macOS service that lists Apple devices on USB or Wi-Fi and keeps the pairing
/// record each one gets when the user taps Trust.
#[cfg(target_os = "macos")]
mod usbmuxd {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;

    use serde::Deserialize;

    use super::IphoneStatus;

    const SOCKET: &str = "/var/run/usbmuxd";
    const HEADER_LEN: usize = 16;
    const VERSION_PLIST: u32 = 1;
    const MESSAGE_PLIST: u32 = 8;

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct DeviceList {
        device_list: Vec<Attached>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Attached {
        properties: Properties,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Properties {
        serial_number: String,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct PairRecord {
        pair_record_data: Option<plist::Data>,
    }

    pub fn status() -> Result<IphoneStatus, String> {
        let list: DeviceList = request("ListDevices", None)?;
        let mut status = IphoneStatus::None;
        for device in list.device_list {
            let record: PairRecord =
                request("ReadPairRecord", Some(&device.properties.serial_number))?;
            if record.pair_record_data.is_some() {
                return Ok(IphoneStatus::Trusted);
            }
            status = IphoneStatus::Untrusted;
        }
        Ok(status)
    }

    fn request<T: for<'de> Deserialize<'de>>(
        message: &str,
        pair_record: Option<&str>,
    ) -> Result<T, String> {
        let failed = |err: std::io::Error| format!("Couldn't ask macOS for iPhones: {err}");
        let mut body = plist::Dictionary::new();
        body.insert("MessageType".into(), message.into());
        body.insert("ProgName".into(), "pocket-inspect".into());
        body.insert(
            "ClientVersionString".into(),
            env!("CARGO_PKG_VERSION").into(),
        );
        if let Some(id) = pair_record {
            body.insert("PairRecordID".into(), id.into());
        }
        let mut payload = Vec::new();
        plist::to_writer_xml(&mut payload, &body).map_err(|err| err.to_string())?;

        let mut stream = UnixStream::connect(SOCKET).map_err(failed)?;
        stream.write_all(&frame(&payload, 1)).map_err(failed)?;
        let mut header = [0u8; HEADER_LEN];
        stream.read_exact(&mut header).map_err(failed)?;
        let len = u32::from_le_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let mut reply = vec![0u8; len.saturating_sub(HEADER_LEN)];
        stream.read_exact(&mut reply).map_err(failed)?;
        plist::from_bytes(&reply).map_err(|err| format!("macOS sent an unexpected reply: {err}"))
    }

    /// usbmuxd's header: total length, protocol version, message type and a tag that the reply
    /// echoes, each a little-endian u32.
    fn frame(payload: &[u8], tag: u32) -> Vec<u8> {
        let len = (HEADER_LEN + payload.len()) as u32;
        [len, VERSION_PLIST, MESSAGE_PLIST, tag]
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .chain(payload.iter().copied())
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn frames_a_request_and_reads_replies() {
            let framed = frame(b"<plist/>", 1);
            assert_eq!(&framed[..4], &24u32.to_le_bytes());
            assert_eq!(&framed[8..12], &8u32.to_le_bytes());
            assert_eq!(&framed[16..], b"<plist/>");

            let list: DeviceList = plist::from_bytes(
                br#"<?xml version="1.0"?><plist version="1.0"><dict><key>DeviceList</key><array>
                <dict><key>DeviceID</key><integer>3</integer><key>Properties</key><dict>
                <key>ConnectionType</key><string>USB</string>
                <key>SerialNumber</key><string>00008110-001A</string></dict></dict>
                </array></dict></plist>"#,
            )
            .unwrap();
            assert_eq!(
                list.device_list[0].properties.serial_number,
                "00008110-001A"
            );

            let untrusted: PairRecord = plist::from_bytes(
                br#"<?xml version="1.0"?><plist version="1.0"><dict><key>MessageType</key>
                <string>Result</string><key>Number</key><integer>2</integer></dict></plist>"#,
            )
            .unwrap();
            assert!(untrusted.pair_record_data.is_none());
        }
    }
}

/// The setup screens are only offered on macOS, where Safari's Web Inspector does the debugging.
#[cfg(not(target_os = "macos"))]
mod usbmuxd {
    use super::IphoneStatus;

    pub fn status() -> Result<IphoneStatus, String> {
        Ok(IphoneStatus::None)
    }
}
