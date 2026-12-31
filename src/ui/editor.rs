use gpui::{Entity, IntoElement, div, prelude::*, px, rgb};
use gpui_kit::component::{
    input::{Editor as GpuiEditor, EditorState},
    text::TextView,
};

pub struct Editor;

impl Editor {
    pub fn render_panel(
        document: &Entity<EditorState>,
        preview_html: String,
        preview_visible: bool,
    ) -> impl IntoElement {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .bg(rgb(0xfff3f1eb))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .p(px(24.))
                    .gap(px(12.))
                    .child(
                        div()
                            .h(px(22.))
                            .text_xs()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(rgb(0xff85877f))
                            .child("MARKDOWN SOURCE"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h(px(0.))
                            .text_color(rgb(0xff343630))
                            .child(GpuiEditor::new(document).h_full().w_full()),
                    ),
            )
            .when(!preview_visible, |layout| layout.w_full())
            .when(preview_visible, |layout| {
                layout
                    .child(div().w(px(1.)).h_full().bg(rgb(0xffd8d6cf)))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .h_full()
                            .flex()
                            .flex_col()
                            .p(px(24.))
                            .gap(px(12.))
                            .child(
                                div()
                                    .h(px(22.))
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(rgb(0xff85877f))
                                    .child("LIVE PREVIEW"),
                            )
                            .child(
                                div().flex_1().min_h(px(0.)).child(
                                    TextView::html("artemis-live-preview", preview_html)
                                        .scrollable(true),
                                ),
                            ),
                    )
            })
    }
}
