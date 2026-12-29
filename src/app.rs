use gpui::{
    App, ClickEvent, IntoElement, KeyBinding, Render, Subscription, Window, div, prelude::*, px,
    rgb,
};
use gpui_kit::component::input::TextareaState;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::path::{Path, PathBuf};

gpui::actions!(
    artemis_actions,
    [NewFile, OpenFile, SaveFile, SaveFileAs, CloseTab]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("secondary-n", NewFile, Some("Artemis")),
        KeyBinding::new("secondary-o", OpenFile, Some("Artemis")),
        KeyBinding::new("secondary-s", SaveFile, Some("Artemis")),
        KeyBinding::new("secondary-shift-s", SaveFileAs, Some("Artemis")),
        KeyBinding::new("secondary-w", CloseTab, Some("Artemis")),
    ]);
}

use crate::ui::{editor::Editor, sidebar::Sidebar, status_bar::StatusBar, toolbar::Toolbar};

struct OpenDocument {
    title: String,
    state: gpui::Entity<TextareaState>,
    document: crate::document::Document,
}

pub struct ArtemisApp {
    sidebar_collapsed: bool,
    documents: Vec<OpenDocument>,
    active_document: usize,
    file_message: String,
    _subscriptions: Vec<Subscription>,
}

impl ArtemisApp {
    pub fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let initial_source = "# A quiet place to write.\n\nStart writing something wonderful...";
        let first_document =
            cx.new(|cx| TextareaState::new(window, cx).default_value(initial_source));

        let first_subscription = cx.observe(&first_document, |this, state, cx| {
            if let Some(document) = this.documents.first_mut() {
                document
                    .document
                    .set_source(state.read(cx).value().to_string());
            }
            cx.notify();
        });

        Self {
            sidebar_collapsed: false,
            documents: vec![OpenDocument {
                title: "Untitled.md".to_string(),
                state: first_document,
                document: crate::document::Document::new(initial_source),
            }],
            active_document: 0,
            file_message: "Ready".to_string(),
            _subscriptions: vec![first_subscription],
        }
    }

    fn open_document(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        if self.documents[self.active_document].document.is_dirty() {
            let result = MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description(
                    "This document has unsaved changes. Discard them and open another file?",
                )
                .set_buttons(MessageButtons::YesNo)
                .show();

            if result != MessageDialogResult::Yes {
                self.file_message = "Open cancelled; unsaved changes kept".to_string();
                cx.notify();
                return;
            }
        }

        let Some(path) = FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "mdown"])
            .pick_file()
        else {
            return;
        };

        match crate::document::Document::open(&path) {
            Ok(document) => {
                let source = document.source().to_string();
                let title = file_title(&path);
                let index = self.active_document;
                let state = self.documents[index].state.clone();

                self.documents[index].document = document;
                self.documents[index].title = title.clone();
                state.update(cx, |state, cx| state.set_value(source, window, cx));

                self.file_message = format!("Opened {title}");
            }
            Err(error) => {
                self.file_message = format!("Open failed: {error}");
            }
        }
        cx.notify();
    }

    fn save_active_document(&mut self, cx: &mut gpui::Context<Self>) {
        let index = self.active_document;
        if self.documents[index].document.path().is_none() {
            self.save_active_document_as(cx);
            return;
        }

        let title = self.documents[index].title.clone();
        match self.documents[index].document.save() {
            Ok(()) => self.file_message = format!("Saved {title}"),
            Err(error) => self.file_message = format!("Save failed: {error}"),
        }
        cx.notify();
    }

    fn save_active_document_as(&mut self, cx: &mut gpui::Context<Self>) {
        let suggested_name = self.documents[self.active_document].title.clone();
        let Some(path) = FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "mdown"])
            .set_file_name(&suggested_name)
            .save_file()
        else {
            return;
        };

        let document = &mut self.documents[self.active_document].document;
        match document.save_to(&path) {
            Ok(()) => {
                let title = file_title(&path);
                self.documents[self.active_document].title = title.clone();
                self.file_message = format!("Saved {title}");
            }
            Err(error) => {
                self.file_message = format!("Save failed: {error}");
            }
        }
        cx.notify();
    }

    fn close_active_document(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let index = self.active_document;
        if self.documents[index].document.is_dirty() {
            let result = MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description("Save changes before closing this tab?")
                .set_buttons(MessageButtons::YesNoCancel)
                .show();

            match result {
                MessageDialogResult::Yes => {
                    let save_result = if self.documents[index].document.path().is_some() {
                        self.documents[index].document.save()
                    } else {
                        let suggested_name = self.documents[index].title.clone();
                        let Some(path) = FileDialog::new()
                            .add_filter("Markdown", &["md", "markdown", "mdown"])
                            .set_file_name(&suggested_name)
                            .save_file()
                        else {
                            self.file_message = "Close cancelled; changes kept".to_string();
                            cx.notify();
                            return;
                        };
                        self.documents[index].document.save_to(&path)
                    };

                    match save_result {
                        Ok(()) => {
                            if let Some(path) = self.documents[index].document.path() {
                                self.documents[index].title = file_title(path);
                            }
                        }
                        Err(error) => {
                            self.file_message = format!("Close cancelled; save failed: {error}");
                            cx.notify();
                            return;
                        }
                    }
                }
                MessageDialogResult::No => {}
                MessageDialogResult::Cancel => {
                    self.file_message = "Close cancelled; changes kept".to_string();
                    cx.notify();
                    return;
                }
                _ => {
                    self.file_message = "Close cancelled; changes kept".to_string();
                    cx.notify();
                    return;
                }
            }
        }

        self.documents.remove(index);

        if self.documents.is_empty() {
            let state = cx.new(|cx| TextareaState::new(window, cx));
            self.documents.push(OpenDocument {
                title: "Untitled.md".to_string(),
                state,
                document: crate::document::Document::default(),
            });
        }

        self.active_document = self.active_document.min(self.documents.len() - 1);

        self._subscriptions.clear();
        for (index, document) in self.documents.iter().enumerate() {
            let state = document.state.clone();
            let subscription = cx.observe(&state, move |this, state, cx| {
                if let Some(document) = this.documents.get_mut(index) {
                    document
                        .document
                        .set_source(state.read(cx).value().to_string());
                }
                cx.notify();
            });
            self._subscriptions.push(subscription);
        }

        self.file_message = "Tab closed".to_string();
        cx.notify();
    }

    pub(crate) fn confirm_window_close(&mut self) -> bool {
        for document in &mut self.documents {
            if !document.document.is_dirty() {
                continue;
            }

            let result = MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description(format!(
                    "Save changes to {} before closing Artemis?",
                    document.title
                ))
                .set_buttons(MessageButtons::YesNoCancel)
                .show();

            match result {
                MessageDialogResult::Yes => {
                    let save_result =
                        if let Some(path) = document.document.path().map(Path::to_path_buf) {
                            document.document.save_to(&path)
                        } else {
                            let Some(path) = FileDialog::new()
                                .add_filter("Markdown", &["md", "markdown", "mdown"])
                                .set_file_name(&document.title)
                                .save_file()
                            else {
                                return false;
                            };
                            document.document.save_to(&path)
                        };

                    match save_result {
                        Ok(()) => {
                            if let Some(path) = document.document.path() {
                                document.title = file_title(path);
                            }
                        }
                        Err(error) => {
                            MessageDialog::new()
                                .set_title("Could not save document")
                                .set_description(format!("Artemis will remain open.\n\n{error}"))
                                .set_buttons(MessageButtons::Ok)
                                .show();
                            return false;
                        }
                    }
                }
                MessageDialogResult::No => {}
                MessageDialogResult::Cancel => return false,
                _ => return false,
            }
        }

        true
    }

    fn add_document(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let number = self.documents.len() + 1;
        let state = cx.new(|cx| TextareaState::new(window, cx));
        let index = self.documents.len();
        let subscription = cx.observe(&state, move |this, state, cx| {
            if let Some(document) = this.documents.get_mut(index) {
                document
                    .document
                    .set_source(state.read(cx).value().to_string());
            }
            cx.notify();
        });
        self.documents.push(OpenDocument {
            title: format!("Untitled {number}.md"),
            state,
            document: crate::document::Document::default(),
        });
        self._subscriptions.push(subscription);
        self.active_document = self.documents.len() - 1;
        self.file_message = "New document".to_string();
        cx.notify();
    }
}

fn file_title(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled.md")
        .to_string()
}

impl Render for ArtemisApp {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let collapsed = self.sidebar_collapsed;
        let active_document = self.active_document;

        let tabs = div()
            .w_full()
            .h(px(42.))
            .px(px(12.))
            .flex()
            .items_end()
            .gap(px(4.))
            .bg(rgb(0xff202329))
            .border_b_1()
            .border_color(rgb(0xff343a43))
            .children(self.documents.iter().enumerate().map(|(index, document)| {
                let selected = index == active_document;
                div()
                    .id(format!("document-tab-{index}"))
                    .h(px(34.))
                    .min_w(px(112.))
                    .max_w(px(190.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_t_md()
                    .cursor_pointer()
                    .text_sm()
                    .text_color(if selected {
                        rgb(0xfff0f2f5)
                    } else {
                        rgb(0xffaeb5bf)
                    })
                    .bg(if selected {
                        rgb(0xff303640)
                    } else {
                        rgb(0xff252a31)
                    })
                    .when(selected, |tab| {
                        tab.border_t_1().border_color(rgb(0xff8da8c8))
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.active_document = index;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .max_w(px(164.))
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(if document.document.is_dirty() {
                                format!("{} •", document.title)
                            } else {
                                document.title.clone()
                            }),
                    )
            }))
            .child(
                div()
                    .id("close-document-tab")
                    .size(px(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffc4cad2))
                    .text_lg()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_active_document(window, cx);
                    }))
                    .child("×"),
            )
            .child(
                div()
                    .id("new-document-tab")
                    .size(px(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xffc4cad2))
                    .text_lg()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.add_document(window, cx);
                    }))
                    .child("+"),
            );

        let active_document = &self.documents[active_document];
        let active_state = &active_document.state;
        let active_title = active_document.title.clone();
        let preview_html = active_document.document.render_html();

        div()
            .key_context("Artemis")
            .on_action(cx.listener(|this, _: &NewFile, window, cx| {
                this.add_document(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenFile, window, cx| {
                this.open_document(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveFile, _, cx| {
                this.save_active_document(cx);
            }))
            .on_action(cx.listener(|this, _: &SaveFileAs, _, cx| {
                this.save_active_document_as(cx);
            }))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| {
                this.close_active_document(window, cx);
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xff17191d))
            .child(Toolbar::render_bar(
                collapsed,
                active_title,
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.sidebar_collapsed = !this.sidebar_collapsed;
                    cx.notify();
                }),
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_document(window, cx);
                }),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.save_active_document(cx);
                }),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.save_active_document_as(cx);
                }),
            ))
            .child(tabs)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .min_h(px(0.))
                    .when(!collapsed, |this| this.child(Sidebar::render_panel()))
                    .child(Editor::render_panel(active_state, preview_html)),
            )
            .child(StatusBar::render_bar(
                active_document.document.line_count(),
                active_document.document.word_count(),
                active_document.document.character_count(),
                active_document.document.is_dirty(),
                self.file_message.clone(),
            ))
    }
}
