mod app;
mod ui;

use gpui::{App, AppContext, WindowOptions};

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| app::ArtemisApp::default())
        })
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
