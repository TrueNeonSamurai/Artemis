use gpui::{Entity, IntoElement, div, prelude::*, px, rgb};
use gpui_kit::component::input::{Textarea, TextareaState};

pub struct Editor;

impl Editor {
    pub fn render_panel(document: &Entity<TextareaState>) -> impl IntoElement {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .p(px(36.))
            .bg(rgb(0xfff3f1eb))
            .child(
                div()
                    .size_full()
                    .text_color(rgb(0xff343630))
                    .child(Textarea::new(document).h_full().w_full()),
            )
    }
}
