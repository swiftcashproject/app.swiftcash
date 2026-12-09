
use std::{thread, time::Duration};
use tauri::{Manager, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let windows = &app.config().app.windows;

            // Keep the separate splash window on Windows and macOS.
            #[cfg(not(target_os = "linux"))]
            WebviewWindowBuilder::from_config(app.handle(), &windows[0])?
                .center()
                .build()?;

            // Create the main window on all platforms.
            WebviewWindowBuilder::from_config(app.handle(), &windows[1])?
                .build()?;

            let handle = app.handle().clone();

            #[cfg(target_os = "linux")]
            {
                // Linux uses the splash overlay inside the main window.
                if let Some(main) = handle.get_webview_window("main") {
                    let _ = main.show();
                    let _ = main.set_focus();
                }
            }

            #[cfg(not(target_os = "linux"))]
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(2500));

                if let Some(main) = handle.get_webview_window("main") {
                    let _ = main.show();
                    let _ = main.set_focus();
                }

                if let Some(splash) = handle.get_webview_window("splash") {
                    let _ = splash.close();
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
