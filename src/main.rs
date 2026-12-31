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
fn install_panic_file_logger() {
    use std::fs::{create_dir_all, OpenOptions};
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    std::panic::set_hook(Box::new(|info| {
        let root = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let log_dir = root.join("Artemis").join("logs");

        if create_dir_all(&log_dir).is_ok() {
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(log_dir.join("crash.log"))
            {
                let timestamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                let _ = writeln!(file, "[{timestamp}] {info}");
            }
        }
    }));
}

fn main() {
    #[cfg(target_os = "windows")]
    install_panic_file_logger();

    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);
        app::bind_keys(cx);

        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let app = cx.new(|cx| app::ArtemisApp::new(window, cx));
            let app_for_close = app.clone();
            window.on_window_should_close(cx, move |_window, cx| {
                app_for_close.update(cx, |app, _cx| app.confirm_window_close())
            });
            app
        })
        .detach_and_log_err(cx);
    });
}
