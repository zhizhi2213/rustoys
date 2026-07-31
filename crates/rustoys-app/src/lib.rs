pub mod commands;
pub mod settings;
mod tray;

use tauri::{Manager, RunEvent, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            tray::setup_tray(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_tools,
            commands::invoke_tool,
            commands::get_settings,
            commands::set_settings
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::Destroyed = event {
                tray::on_window_destroyed(&window.app_handle().clone());
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { code, api, .. } = event {
            let Ok(path) = commands::settings_path(app_handle) else {
                return;
            };
            let settings = settings::load(&path);
            if code.is_none() && settings.background_resident {
                api.prevent_exit();
            }
        }
    });
}
