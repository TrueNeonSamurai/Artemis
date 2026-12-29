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
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_sm()
                            .child("Library"),
                    )
                    .child(div().text_color(rgb(0xffaeb5bf)).child("+")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .rounded_md()
                    .bg(rgb(0xff39414b))
                    .p(px(9.))
                    .child(div().text_sm().child("▤"))
                    .child(div().text_sm().child("Untitled.md")),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0xffaeb5bf))
                    .child("WORKSPACE"),
            )
            .child(div().text_sm().child("◷   Recent"))
            .child(div().text_sm().child("▰   Documents"))
            .child(div().text_sm().child("☆   Favorites"))
            .child(div().text_sm().child("⌕   Search"))
    }
}
