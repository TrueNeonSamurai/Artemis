extern crate gpui_kit as gpui;

mod app;
mod ui;

use gpui_kit::assets::Assets;
use gpui_kit::*;

fn main() {
    gpui_kit::application()
        .with_assets(Assets)
        .run(|cx| {
            gpui_kit::init(cx);

            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| app::ArtemisApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
