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
            {
                use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};
                let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyD);
                app.handle().plugin(
                    tauri_plugin_global_shortcut::Builder::new()
                        .with_shortcut(shortcut)?
                        .with_handler(move |app, sc, event| {
                            if event.state() == ShortcutState::Pressed && sc == &shortcut {
                                tray::toggle_main_window(app);
                            }
                        })
                        .build(),
                )?;
            }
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
                tray::on_window_destroyed(window.app_handle());
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| match event {
        RunEvent::ExitRequested {
            code: None, api, ..
        } => {
            let Ok(path) = commands::settings_path(app_handle) else {
                return;
            };
            let settings = settings::load(&path);
            if settings.background_resident {
                api.prevent_exit();
            }
        }
        RunEvent::Reopen { .. } => tray::show_main_window(app_handle),
        _ => {}
    });
}
