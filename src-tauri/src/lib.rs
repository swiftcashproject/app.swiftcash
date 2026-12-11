
use std::{thread, time::Duration};

use tauri::{Manager, WebviewWindowBuilder};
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

            let handle = app.handle().clone();

            // Linux: force a fresh native resize cycle before showing the WebView.
            #[cfg(target_os = "linux")]
            WebviewWindowBuilder::from_config(app.handle(), &windows[1])?
                .on_page_load(|main, payload| {
                    if matches!(payload.event(), PageLoadEvent::Finished) {
                        let main = main.clone();

                        thread::spawn(move || {
                            // Restore the hidden window.
                            let _ = main.unmaximize();

                            thread::sleep(Duration::from_millis(150));

                            // Maximize again to trigger a fresh GTK allocation.
                            let _ = main.maximize();

                            thread::sleep(Duration::from_millis(300));

                            // Show only after the resize cycle.
                            let _ = main.show();
                            let _ = main.set_focus();
                        });
                    }
                })
                .build()?;

            // Windows and macOS: preserve the existing startup behaviour.
            #[cfg(not(target_os = "linux"))]
            {
                WebviewWindowBuilder::from_config(app.handle(), &windows[1])?
                    .build()?;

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

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
