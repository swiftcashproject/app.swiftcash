
#[cfg(not(target_os = "linux"))]
use std::{thread, time::Duration};

use tauri::{Manager, WebviewWindowBuilder};

#[cfg(not(target_os = "linux"))]
use tauri::webview::PageLoadEvent;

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

            // Create the main window first, initially hidden.
            WebviewWindowBuilder::from_config(app.handle(), &windows[1])?
                .build()?;

            let handle = app.handle().clone();

            // Windows and macOS: show splash only after its page loads.
            #[cfg(not(target_os = "linux"))]
            {
                let splash_handle = handle.clone();

                WebviewWindowBuilder::from_config(app.handle(), &windows[0])?
                    .center()
                    .visible(false)
                    .on_page_load(move |splash, payload| {
                        if matches!(payload.event(), PageLoadEvent::Finished) {
                            let _ = splash.show();

                            let handle = splash_handle.clone();

                            thread::spawn(move || {
                                thread::sleep(Duration::from_millis(2500));

                                if let Some(main) = handle.get_webview_window("main") {
                                    let _ = main.maximize();
                                    let _ = main.show();
                                    let _ = main.set_focus();
                                }

                                if let Some(splash) = handle.get_webview_window("splash") {
                                    let _ = splash.close();
                                }
                            });
                        }
                    })
                    .build()?;
            }

            // Linux: use the in-window overlay instead.
            #[cfg(target_os = "linux")]
            {
                if let Some(main) = handle.get_webview_window("main") {
                    let _ = main.maximize();
                    let _ = main.show();
                    let _ = main.set_focus();
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
