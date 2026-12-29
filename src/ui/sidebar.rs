use gpui::{
    App, ClickEvent, FontWeight, IntoElement, StatefulInteractiveElement, Window, div, prelude::*,
    px, rgb,
};

pub struct Sidebar;

impl Sidebar {
    pub fn render_panel(
        recent_files: Vec<(String, String)>,
        open_recent: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let recent_items = recent_files.into_iter().enumerate().map(|(index, (title, path))| {
            div()
                .id(format!("recent-file-{index}"))
                .w_full()
                .p(px(8.))
                .rounded_md()
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0xff343a43)))
                .on_click({
                    let callback = open_recent.clone();
                    move |_: &ClickEvent, window, cx| callback(&index, window, cx)
                })
                .child(div().text_sm().child(title))
                .child(div().text_xs().text_color(rgb(0xff929aa5)).child(path))
        });

        div()
            .w(px(248.))
            .h_full()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .bg(rgb(0xff252a31))
            .border_r_1()
            .border_color(rgb(0xff343a43))
            .text_color(rgb(0xffe3e7eb))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_sm()
                    .child("Recent files"),
            )
            .children(recent_items)
            .when(recent_files_empty_placeholder(), |panel| {
                panel.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xff929aa5))
                        .child("Files you open will appear here."),
                )
            })
    }
}

fn recent_files_empty_placeholder() -> bool {
    true
}
