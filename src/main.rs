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

fn main() {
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
