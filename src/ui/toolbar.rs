use gpui::{
    App, ClickEvent, FontWeight, IntoElement, StatefulInteractiveElement, Window, div, prelude::*,
    px, rgb,
};

pub struct Toolbar;

impl Toolbar {
    pub fn render_bar(
        sidebar_collapsed: bool,
        preview_visible: bool,
        active_title: String,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        find: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        save: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        save_all: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        save_as: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        export_html: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        toggle_preview: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .h(px(46.))
            .w_full()
            .px(px(16.))
            .flex()
            .items_center()
            .gap(px(12.))
            .bg(rgb(0xff202329))
            .border_b_1()
            .border_color(rgb(0xff343a43))
            .child(
                div()
                    .id("sidebar-toggle")
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .cursor_pointer()
                    .on_click(toggle)
                    .child(if sidebar_collapsed { "☰" } else { "◧" }),
            )
            .child(
                div()
                    .text_color(rgb(0xffe9ecef))
                    .font_weight(FontWeight::MEDIUM)
                    .text_sm()
                    .child("Artemis"),
            )
            .child(
                div()
                    .flex_1()
                    .text_center()
                    .text_color(rgb(0xffaeb5bf))
                    .text_xs()
                    .child(active_title),
            )
            .child(
                div()
                    .id("find-in-document")
                    .px(px(10.))
                    .py(px(6.))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .hover(|style| style.bg(rgb(0xff343a43)))
                    .on_click(find)
                    .child("Find"),
            )
            .child(
                div()
                    .id("open-markdown-file")
                    .px(px(10.))
                    .py(px(6.))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .hover(|style| style.bg(rgb(0xff343a43)))
                    .on_click(open)
                    .child("Open"),
            )
            .child(
                div()
                    .id("save-markdown-file")
                    .px(px(10.))
                    .py(px(6.))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .hover(|style| style.bg(rgb(0xff343a43)))
                    .on_click(save)
                    .child("Save"),
            )
            .child(
                div()
                    .id("save-all-markdown-files")
                    .px(px(10.))
                    .py(px(6.))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .hover(|style| style.bg(rgb(0xff343a43)))
                    .on_click(save_all)
                    .child("Save All"),
            )
            .child(
                div()
                    .id("save-markdown-file-as")
                    .px(px(10.))
                    .py(px(6.))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .hover(|style| style.bg(rgb(0xff343a43)))
                    .on_click(save_as)
                    .child("Save As"),
            )
            .child(
                div()
                    .id("toggle-live-preview")
                    .px(px(10.))
                    .py(px(6.))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .hover(|style| style.bg(rgb(0xff343a43)))
                    .on_click(toggle_preview)
                    .child(if preview_visible {
                        "Hide Preview"
                    } else {
                        "Show Preview"
                    }),
            )
            .child(
                div()
                    .id("export-markdown-html")
                    .px(px(10.))
                    .py(px(6.))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffd9dde3))
                    .text_sm()
                    .hover(|style| style.bg(rgb(0xff343a43)))
                    .on_click(export_html)
                    .child("Export HTML"),
            )
    }
}
