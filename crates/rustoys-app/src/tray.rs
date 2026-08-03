use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

pub fn show_main_window(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    } else {
        let Some(config) = app
            .config()
            .app
            .windows
            .iter()
            .find(|w| w.label == "main")
        else {
            log::error!("main window config missing");
            return;
        };
        match tauri::WebviewWindowBuilder::from_config(app, config) {
            Ok(builder) => match builder.build() {
                Ok(win) => {
                    let _ = win.set_focus();
                }
                Err(e) => {
                    log::error!("failed to rebuild main window: {e}");
                }
            },
            Err(e) => {
                log::error!("invalid main window config: {e}");
            }
        }
    }
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_focused().unwrap_or(false) {
            let _ = win.close();
            return;
        }
    }
    show_main_window(app);
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "打开 Rustoys", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let tray_icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;
    TrayIconBuilder::with_id("main-tray")
        .icon(tray_icon)
        .icon_as_template(true)
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub fn on_window_destroyed(app: &AppHandle) {
    if !app.webview_windows().is_empty() {
        return;
    }
    let Ok(path) = crate::commands::settings_path(app) else {
        return;
    };
    let settings = crate::settings::load(&path);
    #[cfg(target_os = "macos")]
    if settings.hide_dock_when_closed {
        let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = settings;
}
