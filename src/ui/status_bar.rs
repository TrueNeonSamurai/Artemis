use gpui::{IntoElement, div, prelude::*, px, rgb};

pub struct StatusBar;

impl StatusBar {
    pub fn render_bar(
        line_count: usize,
        word_count: usize,
        character_count: usize,
        is_dirty: bool,
        file_message: String,
    ) -> impl IntoElement {
        div()
            .h(px(28.))
            .w_full()
            .px(px(12.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .bg(rgb(0xff202329))
            .text_xs()
            .text_color(rgb(0xffb5bbc4))
            .child(format!(
                "{} lines · {} words · {} characters",
                line_count, word_count, character_count
            ))
            .child(
                div()
                    .flex_1()
                    .text_center()
                    .text_color(rgb(0xff8fbd9a))
                    .child(file_message),
            )
            .child(if is_dirty {
                "Markdown · UTF-8 · Unsaved"
            } else {
                "Markdown · UTF-8 · Saved"
            })
    }
}
