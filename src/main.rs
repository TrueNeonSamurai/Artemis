mod app;

use gpui::{App, Application, WindowOptions};

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| app::ArtemisApp::default())
        })
        .expect("failed to open Artemis window");
    });
}
