use gpui::{div, prelude::*, px, rgb, IntoElement};

pub struct StatusBar;

impl StatusBar {
    pub fn render_bar() -> impl IntoElement {
        div()
            .h(px(28.))
            .w_full()
            .px(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(0xff202329))
            .text_xs()
            .text_color(rgb(0xffb5bbc4))
            .child("Ln 1, Col 1")
            .child("Markdown · UTF-8")
    }
}
