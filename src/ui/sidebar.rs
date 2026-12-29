use gpui::{FontWeight, IntoElement, div, prelude::*, px, rgb};

pub struct Sidebar;

impl Sidebar {
    pub fn render_panel() -> impl IntoElement {
        div()
            .w(px(248.))
            .h_full()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .bg(rgb(0xff252a31))
            .border_r_1()
            .border_color(rgb(0xff343a43))
            .text_color(rgb(0xffe3e7eb))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_sm()
                    .child("Library"),
            )
    }
}
