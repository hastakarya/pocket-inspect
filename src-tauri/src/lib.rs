mod adb;
mod devices;
mod devtools;
mod iphone;
mod mirror;
mod pairing;
mod proxy;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(pairing::PairingSessions::default())
        .manage(proxy::DevtoolsProxies::default())
        .manage(devices::SkippedSockets::default())
        .manage(mirror::Mirrors::default())
        .invoke_handler(tauri::generate_handler![
            pairing::start_pairing,
            pairing::pair_manually,
            devices::list_devices,
            devices::android_version,
            devices::list_pages,
            devices::disconnect_device,
            iphone::iphone_status,
            iphone::open_mac_app,
            mirror::start_mirror,
            mirror::stop_mirror
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // Mirror windows are separate processes, so they would outlive the app
            if let tauri::RunEvent::Exit = event {
                app.state::<mirror::Mirrors>().stop_all();
            }
        });
}
