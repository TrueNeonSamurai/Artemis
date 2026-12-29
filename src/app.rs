use gpui::{ClickEvent, IntoElement, Render, Window, div, prelude::*, px, rgb};
use gpui_kit::component::input::TextareaState;

use crate::ui::{editor::Editor, sidebar::Sidebar, status_bar::StatusBar, toolbar::Toolbar};

pub struct ArtemisApp {
    sidebar_collapsed: bool,
    document: gpui::Entity<TextareaState>,
}

impl ArtemisApp {
    pub fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let document = cx.new(|cx| {
            TextareaState::new(window, cx)
                .default_value("# A quiet place to write.\n\nStart writing something wonderful...")
        });

        Self {
            sidebar_collapsed: false,
            document,
        }
    }
}

impl Render for ArtemisApp {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let collapsed = self.sidebar_collapsed;

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xff17191d))
            .child(Toolbar::render_bar(
                collapsed,
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.sidebar_collapsed = !this.sidebar_collapsed;
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .min_h(px(0.))
                    .when(!collapsed, |this| this.child(Sidebar::render_panel()))
                    .child(Editor::render_panel(&self.document)),
            )
            .child(StatusBar::render_bar())
    }
}
