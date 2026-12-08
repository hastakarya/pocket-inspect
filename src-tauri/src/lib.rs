mod adb;
mod devices;
mod devtools;
mod pairing;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(pairing::PairingSessions::default())
        .invoke_handler(tauri::generate_handler![
            pairing::start_pairing,
            pairing::pair_manually,
            devices::list_devices,
            devices::android_version,
            devices::list_pages,
            devices::disconnect_device
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
