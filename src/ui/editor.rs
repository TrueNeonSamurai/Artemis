use gpui::{FontWeight, IntoElement, div, prelude::*, px, rgb};

pub struct Editor;

impl Editor {
    pub fn render_panel() -> impl IntoElement {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .p(px(56.))
            .flex()
            .flex_col()
            .gap(px(20.))
            .bg(rgb(0xfff3f1eb))
            .text_color(rgb(0xff343630))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0xff85867f))
                    .child("MARKDOWN"),
            )
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("A quiet place to write."),
            )
            .child(
                div()
                    .text_base()
                    .text_color(rgb(0xff686a63))
                    .child("A little space for your thoughts, ideas, and everything else."),
            )
            .child(div().h(px(1.)).w_full().bg(rgb(0xffdedcd4)))
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::MEDIUM)
                    .child("Your next chapter"),
            )
            .child(
                div()
                    .text_base()
                    .text_color(rgb(0xff777970))
                    .child("Start writing something wonderful..."),
            )
    }
}
