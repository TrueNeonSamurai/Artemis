#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

extern crate gpui_kit as gpui;

mod app;
mod document;
mod formatting;
mod markdown;
mod recent;
mod session;
mod ui;

use gpui_kit::assets::Assets;
use gpui_kit::*;

#[cfg(target_os = "windows")]
fn append_startup_log(message: &str) {
    use std::fs::{OpenOptions, create_dir_all};
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    let root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let log_dir = root.join("Artemis").join("logs");

    if create_dir_all(&log_dir).is_ok() {
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_dir.join("startup.log"))
        {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let _ = writeln!(file, "[{timestamp}] {message}");
        }
    }
}

#[cfg(target_os = "windows")]
fn show_startup_error(message: &str) {
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let caption: Vec<u16> = "Artemis - Startup Error"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    // A native Windows dialog remains visible even though the app uses the GUI subsystem.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
    }
}

#[cfg(target_os = "windows")]
fn install_panic_file_logger() {
    std::panic::set_hook(Box::new(|info| {
        let message = format!("Artemis encountered a startup/runtime panic: {info}");
        append_startup_log(&message);
        show_startup_error(&message);
    }));
}

fn main() {
    #[cfg(target_os = "windows")]
    {
        install_panic_file_logger();
        append_startup_log("Artemis process started.");
        append_startup_log("Entering GPUI application event loop.");
    }

    gpui_kit::application().with_assets(Assets).run(|cx| {
        #[cfg(target_os = "windows")]
        append_startup_log("GPUI application callback entered.");

        gpui_kit::init(cx);

        #[cfg(target_os = "windows")]
        append_startup_log("GPUI initialized.");

        app::bind_keys(cx);

        #[cfg(target_os = "windows")]
        append_startup_log("Keyboard bindings registered; requesting the main window.");

        let opening = gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            #[cfg(target_os = "windows")]
            append_startup_log("Main window creation callback entered.");

            let app = cx.new(|cx| app::ArtemisApp::new(window, cx));

            #[cfg(target_os = "windows")]
            append_startup_log("Artemis app state created.");

            let app_for_close = app.clone();
            window.on_window_should_close(cx, move |_window, cx| {
                app_for_close.update(cx, |app, _cx| app.confirm_window_close())
            });
            app
        });

        // Do not send startup failures only to stderr: Windows GUI builds have no console.
        cx.spawn(async move |_cx| match opening.await {
            Ok(_) => {
                #[cfg(target_os = "windows")]
                append_startup_log("Main window opened successfully.");
            }
            Err(error) => {
                let message = format!("Artemis could not open its main window: {error}");
                #[cfg(target_os = "windows")]
                {
                    append_startup_log(&message);
                    show_startup_error(&message);
                }
                #[cfg(not(target_os = "windows"))]
                eprintln!("{message}");
            }
        })
        .detach();
    });
}
