
#[cfg(not(target_os = "linux"))]
use std::{thread, time::Duration};

use tauri::{Manager, webview::PageLoadEvent};
use tauri_plugin_opener::OpenerExt;

#[cfg(not(target_os = "linux"))]
use tauri::WebviewWindowBuilder;

#[cfg(target_os = "linux")]
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

#[cfg(target_os = "linux")]
use tauri::{LogicalPosition, LogicalSize, PhysicalPosition, WindowEvent};

#[cfg(target_os = "linux")]
fn centered_splash_position(
    width: u32,
    height: u32,
    scale_factor: f64,
) -> LogicalPosition<f64> {
    let logical_width = width as f64 / scale_factor;
    let logical_height = height as f64 / scale_factor;

    LogicalPosition::new(
        ((logical_width - 420.0).max(0.0)) / 2.0,
        ((logical_height - 280.0).max(0.0)) / 2.0,
    )
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be registered first.
        .plugin(tauri_plugin_single_instance::init(
            |app, _args, _cwd| {
                #[cfg(target_os = "linux")]
                if let Some(window) = app.get_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }

                #[cfg(not(target_os = "linux"))]
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            },
        ))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Linux: one native window with two independent child WebViews.
            #[cfg(target_os = "linux")]
            {
                let windows = &app.config().app.windows;

                let main_config = windows
                    .iter()
                    .find(|window| window.label == "main")
                    .expect("Main window configuration not found");

                let splash_config = windows
                    .iter()
                    .find(|window| window.label == "splash")
                    .expect("Splash window configuration not found");

                // Create the native window without an automatically attached WebView.
                let window = tauri::Window::builder(app, "main")
                    .title("SwiftCash Wallet")
                    .maximized(true)
                    .resizable(true)
                    .fullscreen(false)
                    .visible(true)
                    .background_color(tauri::window::Color(2, 6, 24, 255))
                    .build()?;

                let splash_webview: Arc<Mutex<Option<tauri::Webview>>> =
                    Arc::new(Mutex::new(None));

                let main_loaded = Arc::new(AtomicBool::new(false));

                // Handle links requesting a new window.
                let opener_handle = app.handle().clone();

                // Create the main application WebView first.
                let splash_for_load = Arc::clone(&splash_webview);
                let loaded_flag = Arc::clone(&main_loaded);

                let main_builder =
                    tauri::webview::WebviewBuilder::from_config(main_config)
                        .auto_resize()
                        .on_new_window(move |url, _features| {
                            if matches!(
                                url.scheme(),
                                "http" | "https" | "mailto"
                            ) {
                                if let Err(error) = opener_handle
                                    .opener()
                                    .open_url(url.as_str(), None::<&str>)
                                {
                                    log::error!(
                                        "Failed to open external URL: {error}"
                                    );
                                }
                            }

                            tauri::webview::NewWindowResponse::Deny
                        })
                        .on_page_load(move |_webview, payload| {
                            if matches!(payload.event(), PageLoadEvent::Finished) {
                                loaded_flag.store(true, Ordering::SeqCst);

                                if let Ok(mut splash) = splash_for_load.lock() {
                                    if let Some(splash) = splash.take() {
                                        let _ = splash.close();
                                    }
                                }
                            }
                        });

                let initial_size = window.inner_size()?;

                let _main = window.add_child(
                    main_builder,
                    PhysicalPosition::new(0, 0),
                    initial_size,
                )?;

                // Calculate the splash position using the native window dimensions.
                let scale_factor = window.scale_factor()?;

                let splash_position = centered_splash_position(
                    initial_size.width,
                    initial_size.height,
                    scale_factor,
                );

                // Create the independent splash WebView above the main WebView.
                let splash_builder =
                    tauri::webview::WebviewBuilder::from_config(splash_config);

                let splash = window.add_child(
                    splash_builder,
                    splash_position,
                    LogicalSize::new(420.0, 280.0),
                )?;

                *splash_webview.lock().unwrap() = Some(splash.clone());

                // Reposition the splash whenever the native window changes size.
                let resize_window = window.clone();
                let resize_splash = splash.clone();

                window.on_window_event(move |event| {
                    let (size, scale_factor) = match event {
                        WindowEvent::Resized(size) => (
                            *size,
                            resize_window.scale_factor().unwrap_or(1.0),
                        ),

                        WindowEvent::ScaleFactorChanged {
                            scale_factor,
                            new_inner_size,
                            ..
                        } => (*new_inner_size, *scale_factor),

                        _ => return,
                    };

                    let position = centered_splash_position(
                        size.width,
                        size.height,
                        scale_factor,
                    );

                    let _ = resize_splash.set_position(position);
                });

                // Recalculate once more after both WebViews have been attached.
                let current_size = window.inner_size()?;
                let current_scale = window.scale_factor()?;

                let _ = splash.set_position(centered_splash_position(
                    current_size.width,
                    current_size.height,
                    current_scale,
                ));

                // Handle the possibility that the main page loaded before
                // the splash WebView was registered.
                if main_loaded.load(Ordering::SeqCst) {
                    if let Some(splash) = splash_webview.lock().unwrap().take() {
                        let _ = splash.close();
                    }
                }

                let _ = window.set_focus();
            }

            // Windows and macOS: preserve the existing startup behaviour.
            #[cfg(not(target_os = "linux"))]
            {
                let windows = &app.config().app.windows;
                let handle = app.handle().clone();

                // Handle links requesting a new window.
                let opener_handle = handle.clone();

                WebviewWindowBuilder::from_config(app.handle(), &windows[1])?
                    .on_new_window(move |url, _features| {
                        if matches!(
                            url.scheme(),
                            "http" | "https" | "mailto"
                        ) {
                            if let Err(error) = opener_handle
                                .opener()
                                .open_url(url.as_str(), None::<&str>)
                            {
                                log::error!(
                                    "Failed to open external URL: {error}"
                                );
                            }
                        }

                        tauri::webview::NewWindowResponse::Deny
                    })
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
