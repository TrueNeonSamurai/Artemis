use gpui::{
    App, ClickEvent, IntoElement, KeyBinding, Render, Subscription, Window, div, prelude::*, px,
    rgb,
};
use gpui_kit::component::input::{EditorState, InputEvent};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::path::{Path, PathBuf};

gpui::actions!(
    artemis_actions,
    [
        NewFile,
        OpenFile,
        SaveFile,
        SaveFileAs,
        CloseTab,
        TogglePreview
    ]
);

#[cfg(target_os = "macos")]
fn platform_key_bindings() -> [KeyBinding; 6] {
    [
        KeyBinding::new("cmd-n", NewFile, Some("Artemis")),
        KeyBinding::new("cmd-o", OpenFile, Some("Artemis")),
        KeyBinding::new("cmd-s", SaveFile, Some("Artemis")),
        KeyBinding::new("cmd-shift-s", SaveFileAs, Some("Artemis")),
        KeyBinding::new("cmd-w", CloseTab, Some("Artemis")),
        KeyBinding::new("cmd-shift-p", TogglePreview, Some("Artemis")),
    ]
}

#[cfg(not(target_os = "macos"))]
fn platform_key_bindings() -> [KeyBinding; 6] {
    [
        KeyBinding::new("ctrl-n", NewFile, Some("Artemis")),
        KeyBinding::new("ctrl-o", OpenFile, Some("Artemis")),
        KeyBinding::new("ctrl-s", SaveFile, Some("Artemis")),
        KeyBinding::new("ctrl-shift-s", SaveFileAs, Some("Artemis")),
        KeyBinding::new("ctrl-w", CloseTab, Some("Artemis")),
        KeyBinding::new("ctrl-shift-p", TogglePreview, Some("Artemis")),
    ]
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(platform_key_bindings());
}

#[cfg(test)]
mod keybinding_tests {
    use super::*;

    #[test]
    fn explicit_windows_and_macos_shortcuts_are_valid() {
        let _windows = [
            KeyBinding::new("ctrl-n", NewFile, Some("Artemis")),
            KeyBinding::new("ctrl-o", OpenFile, Some("Artemis")),
            KeyBinding::new("ctrl-s", SaveFile, Some("Artemis")),
            KeyBinding::new("ctrl-shift-s", SaveFileAs, Some("Artemis")),
            KeyBinding::new("ctrl-w", CloseTab, Some("Artemis")),
            KeyBinding::new("ctrl-shift-p", TogglePreview, Some("Artemis")),
        ];

        let _macos = [
            KeyBinding::new("cmd-n", NewFile, Some("Artemis")),
            KeyBinding::new("cmd-o", OpenFile, Some("Artemis")),
            KeyBinding::new("cmd-s", SaveFile, Some("Artemis")),
            KeyBinding::new("cmd-shift-s", SaveFileAs, Some("Artemis")),
            KeyBinding::new("cmd-w", CloseTab, Some("Artemis")),
            KeyBinding::new("cmd-shift-p", TogglePreview, Some("Artemis")),
        ];
    }
}

use crate::ui::{
    editor::Editor,
    status_bar::StatusBar,
    toolbar::{MarkdownFormatActions, Toolbar, ToolbarActions},
};

struct OpenDocument {
    title: String,
    state: gpui::Entity<EditorState>,
    document: crate::document::Document,
}

pub struct ArtemisApp {
    sidebar_collapsed: bool,
    preview_visible: bool,
    documents: Vec<OpenDocument>,
    active_document: usize,
    file_message: String,
    recent_files: Vec<PathBuf>,
    _subscriptions: Vec<Subscription>,
}

impl ArtemisApp {
    pub fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let restored = crate::session::load().ok().flatten();
        let recovered = restored.is_some();
        let (saved_documents, active_document) = match restored {
            Some(snapshot) if !snapshot.documents.is_empty() => {
                (snapshot.documents, snapshot.active_document)
            }
            _ => (
                vec![crate::session::SessionDocument {
                    title: "Untitled.md".to_string(),
                    source: "# A quiet place to write.\n\nStart writing something wonderful..."
                        .to_string(),
                    path: None,
                    dirty: false,
                }],
                0,
            ),
        };

        let mut documents = Vec::with_capacity(saved_documents.len());
        let mut subscriptions = Vec::with_capacity(saved_documents.len());

        for (index, saved) in saved_documents.into_iter().enumerate() {
            let source = saved.source.clone();
            let state = cx.new(|cx| {
                EditorState::new(window, cx)
                    .language("markdown")
                    .line_number(true)
                    .folding(true)
                    .default_value(&source)
            });
            let document = crate::document::Document::restore(source, saved.path, saved.dirty);
            documents.push(OpenDocument {
                title: saved.title,
                state: state.clone(),
                document,
            });

            let subscription = cx.subscribe(&state, move |this, state, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Some(document) = this.documents.get_mut(index) {
                        document
                            .document
                            .set_source(state.read(cx).value().to_string());
                    }
                    this.persist_session();
                    cx.notify();
                }
            });
            subscriptions.push(subscription);
        }

        Self {
            sidebar_collapsed: false,
            preview_visible: true,
            documents,
            active_document,
            recent_files: crate::recent::load(),
            file_message: if recovered {
                "Recovered previous session".to_string()
            } else {
                "Ready".to_string()
            },
            _subscriptions: subscriptions,
        }
    }

    fn persist_session(&self) {
        let documents = self
            .documents
            .iter()
            .map(|document| crate::session::SessionDocument {
                title: document.title.clone(),
                source: document.document.source().to_string(),
                path: document.document.path().map(Path::to_path_buf),
                dirty: document.document.is_dirty(),
            })
            .collect();
        let snapshot = crate::session::SessionSnapshot::new(self.active_document, documents);
        let _ = crate::session::save(&snapshot);
    }

    fn confirm_active_document_before_open(&mut self, cx: &mut gpui::Context<Self>) -> bool {
        if !self.documents[self.active_document].document.is_dirty() {
            return true;
        }

        let result = MessageDialog::new()
            .set_title("Unsaved changes")
            .set_description("Save changes before opening another file?")
            .set_buttons(MessageButtons::YesNoCancel)
            .show();

        match result {
            MessageDialogResult::Yes => self.save_active_document(cx),
            MessageDialogResult::No => true,
            MessageDialogResult::Cancel => {
                self.file_message = "Open cancelled; changes kept".to_string();
                cx.notify();
                false
            }
            _ => {
                self.file_message = "Open cancelled; changes kept".to_string();
                cx.notify();
                false
            }
        }
    }

    fn open_document(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let Some(path) = FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "mdown"])
            .pick_file()
        else {
            return;
        };

        match crate::document::Document::open(&path) {
            Ok(_) => {
                if !self.confirm_active_document_before_open(cx) {
                    return;
                }

                // Reload after the save decision: Save may have written to
                // the same path that was selected for opening.
                let document = match crate::document::Document::open(&path) {
                    Ok(document) => document,
                    Err(error) => {
                        self.file_message = format!("Open failed after saving: {error}");
                        self.persist_session();
                        cx.notify();
                        return;
                    }
                };
                let source = document.source().to_string();
                let title = file_title(&path);
                let index = self.active_document;
                let state = self.documents[index].state.clone();

                self.documents[index].document = document;
                self.documents[index].title = title.clone();
                state.update(cx, |state, cx| state.set_value(source, window, cx));

                self.file_message = format!("Opened {title}");
                crate::recent::record(&path);
                self.recent_files = crate::recent::load();
                self.persist_session();
            }
            Err(error) => {
                self.file_message = format!("Open failed: {error}");
            }
        }
        self.persist_session();
        cx.notify();
    }

    fn open_recent_document(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let Some(path) = self.recent_files.get(index).cloned() else {
            return;
        };

        match crate::document::Document::open(&path) {
            Ok(_) => {
                if !self.confirm_active_document_before_open(cx) {
                    return;
                }

                // Reload after the save decision so reopening the current
                // file cannot replace freshly saved content with stale bytes.
                let document = match crate::document::Document::open(&path) {
                    Ok(document) => document,
                    Err(error) => {
                        self.file_message = format!("Could not reopen recent file: {error}");
                        self.persist_session();
                        cx.notify();
                        return;
                    }
                };
                let source = document.source().to_string();
                let title = file_title(&path);
                let active = self.active_document;
                self.documents[active].document = document;
                self.documents[active].title = title.clone();
                self.documents[active]
                    .state
                    .update(cx, |state, cx| state.set_value(source, window, cx));
                crate::recent::record(&path);
                self.recent_files = crate::recent::load();
                self.file_message = format!("Opened {title}");
                self.persist_session();
            }
            Err(error) => {
                self.file_message = format!("Could not open recent file: {error}");
            }
        }
        self.persist_session();
        cx.notify();
    }

    fn save_active_document(&mut self, cx: &mut gpui::Context<Self>) -> bool {
        let index = self.active_document;
        if self.documents[index].document.path().is_none() {
            return self.save_active_document_as(cx);
        }

        let title = self.documents[index].title.clone();
        let saved = match self.documents[index].document.save() {
            Ok(()) => {
                self.file_message = format!("Saved {title}");
                true
            }
            Err(error) => {
                self.file_message = format!("Save failed: {error}");
                false
            }
        };
        self.persist_session();
        cx.notify();
        saved
    }

    fn save_active_document_as(&mut self, cx: &mut gpui::Context<Self>) -> bool {
        let suggested_name = self.documents[self.active_document].title.clone();
        let Some(path) = FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "mdown"])
            .set_file_name(&suggested_name)
            .save_file()
        else {
            self.file_message = "Save cancelled; changes kept".to_string();
            cx.notify();
            return false;
        };

        let save_result = self.documents[self.active_document].document.save_to(&path);
        let saved = match save_result {
            Ok(()) => {
                let title = file_title(&path);
                self.documents[self.active_document].title = title.clone();
                self.file_message = format!("Saved {title}");
                crate::recent::record(&path);
                self.recent_files = crate::recent::load();
                true
            }
            Err(error) => {
                self.file_message = format!("Save failed: {error}");
                false
            }
        };
        self.persist_session();
        cx.notify();
        saved
    }

    fn save_all_documents(&mut self, cx: &mut gpui::Context<Self>) {
        let mut saved_count = 0usize;

        for index in 0..self.documents.len() {
            if !self.documents[index].document.is_dirty() {
                continue;
            }

            let suggested_name = self.documents[index].title.clone();
            let save_result = if self.documents[index].document.path().is_some() {
                self.documents[index].document.save().map(|()| None)
            } else {
                let Some(path) = FileDialog::new()
                    .add_filter("Markdown", &["md", "markdown", "mdown"])
                    .set_file_name(&suggested_name)
                    .save_file()
                else {
                    self.recent_files = crate::recent::load();
                    self.file_message = if saved_count == 0 {
                        "Save All cancelled; changes kept".to_string()
                    } else {
                        format!("Save All cancelled after saving {saved_count} document(s)")
                    };
                    self.persist_session();
                    cx.notify();
                    return;
                };

                self.documents[index]
                    .document
                    .save_to(&path)
                    .map(|()| Some(path))
            };

            match save_result {
                Ok(save_as_path) => {
                    if let Some(path) = save_as_path.as_deref() {
                        self.documents[index].title = file_title(path);
                    }
                    if let Some(path) = self.documents[index].document.path().map(Path::to_path_buf)
                    {
                        crate::recent::record(&path);
                    }
                    saved_count += 1;
                }
                Err(error) => {
                    let title = self.documents[index].title.clone();
                    self.recent_files = crate::recent::load();
                    self.file_message = format!("Save All stopped at {title}: {error}");
                    self.persist_session();
                    cx.notify();
                    return;
                }
            }
        }

        self.recent_files = crate::recent::load();
        self.file_message = if saved_count == 0 {
            "All documents are already saved".to_string()
        } else {
            format!("Saved {saved_count} document(s)")
        };
        self.persist_session();
        cx.notify();
    }

    fn export_active_document_html(&mut self, cx: &mut gpui::Context<Self>) {
        let title = self.documents[self.active_document].title.clone();
        let stem = Path::new(&title)
            .file_stem()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("Untitled");
        let suggested_name = format!("{stem}.html");

        let Some(path) = FileDialog::new()
            .add_filter("HTML", &["html", "htm"])
            .set_file_name(&suggested_name)
            .save_file()
        else {
            self.file_message = "HTML export cancelled".to_string();
            cx.notify();
            return;
        };

        let body = self.documents[self.active_document].document.render_html();
        let html = build_export_html(&title, &body);
        match std::fs::write(&path, html) {
            Ok(()) => {
                self.file_message = format!("Exported {}", file_title(&path));
            }
            Err(error) => {
                self.file_message = format!("HTML export failed: {error}");
            }
        }
        cx.notify();
    }

    fn toggle_preview(&mut self, cx: &mut gpui::Context<Self>) {
        self.preview_visible = !self.preview_visible;
        cx.notify();
    }

    fn wrap_active_selection(
        &mut self,
        prefix: &str,
        suffix: &str,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) {
        let index = self.active_document;
        let state = self.documents[index].state.clone();
        let did_format = state.update(cx, |state, cx| {
            let source = state.value().to_string();
            let selection = state.selected_range();
            let Some(wrapped) =
                crate::formatting::wrap_selection(&source, selection.clone(), prefix, suffix)
            else {
                return false;
            };

            let selected_range =
                selection.start + wrapped.selection.start..selection.start + wrapped.selection.end;
            state.replace(wrapped.replacement, window, cx);
            state.set_selected_range(selected_range, cx);
            true
        });

        if did_format {
            let source = self.documents[index].state.read(cx).value().to_string();
            self.documents[index].document.set_source(source);
            self.file_message = "Markdown formatting applied".to_string();
            self.persist_session();
            cx.notify();
        }
    }

    fn close_active_document(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let index = self.active_document;
        self.close_document(index, window, cx);
    }

    fn close_document(&mut self, index: usize, window: &mut Window, cx: &mut gpui::Context<Self>) {
        if index >= self.documents.len() {
            return;
        }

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

        let previously_active = self.active_document;
        self.documents.remove(index);

        if self.documents.is_empty() {
            let state = cx.new(|cx| {
                EditorState::new(window, cx)
                    .language("markdown")
                    .line_number(true)
                    .folding(true)
            });
            self.documents.push(OpenDocument {
                title: "Untitled.md".to_string(),
                state,
                document: crate::document::Document::default(),
            });
            self.active_document = 0;
        } else if index < previously_active {
            self.active_document = previously_active - 1;
        } else if index == previously_active {
            self.active_document = previously_active.min(self.documents.len() - 1);
        }

        self._subscriptions.clear();
        for (document_index, document) in self.documents.iter().enumerate() {
            let state = document.state.clone();
            let subscription = cx.subscribe(&state, move |this, state, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Some(document) = this.documents.get_mut(document_index) {
                        document
                            .document
                            .set_source(state.read(cx).value().to_string());
                    }
                    this.persist_session();
                    cx.notify();
                }
            });
            self._subscriptions.push(subscription);
        }

        self.file_message = "Tab closed".to_string();
        self.persist_session();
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

        let _ = crate::session::clear();
        true
    }

    fn add_document(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let number = self.documents.len() + 1;
        let state = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("markdown")
                .line_number(true)
                .folding(true)
        });
        let index = self.documents.len();
        let subscription = cx.subscribe(&state, move |this, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                if let Some(document) = this.documents.get_mut(index) {
                    document
                        .document
                        .set_source(state.read(cx).value().to_string());
                }
                this.persist_session();
                cx.notify();
            }
        });
        self.documents.push(OpenDocument {
            title: format!("Untitled {number}.md"),
            state,
            document: crate::document::Document::default(),
        });
        self._subscriptions.push(subscription);
        self.active_document = self.documents.len() - 1;
        self.file_message = "New document".to_string();
        self.persist_session();
        cx.notify();
    }
}

fn file_title(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled.md")
        .to_string()
}

fn escape_html_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn build_export_html(title: &str, body: &str) -> String {
    let safe_title = escape_html_text(title);
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{safe_title}</title>
<style>
:root {{ color-scheme: light; }}
* {{ box-sizing: border-box; }}
body {{
    margin: 0;
    padding: 40px 20px;
    background: #f2f3f0;
    color: #272b25;
    font: 16px/1.7 system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}}
main {{
    max-width: 900px;
    margin: 0 auto;
    padding: 52px 64px;
    background: #fff;
    border: 1px solid #e2e5de;
    border-radius: 16px;
    box-shadow: 0 12px 36px rgba(25, 32, 21, .07);
    overflow-wrap: anywhere;
}}
h1, h2, h3, h4, h5, h6 {{
    color: #20251e;
    line-height: 1.25;
    margin: 1.6em 0 .65em;
}}
h1 {{ margin-top: 0; font-size: 2.25rem; }}
p {{ margin: 0 0 1em; }}
a {{ color: #236b43; text-decoration-thickness: 1px; text-underline-offset: 3px; }}
img {{ max-width: 100%; height: auto; border-radius: 8px; }}
hr {{ border: 0; border-top: 1px solid #e1e5dc; margin: 2em 0; }}
blockquote {{
    margin: 1.4em 0;
    padding: .15em 1.1em;
    border-left: 4px solid #9ab99d;
    color: #535b50;
    background: #f6f8f4;
}}
ul, ol {{ padding-left: 1.7em; }}
li {{ margin: .25em 0; }}
input[type="checkbox"] {{ margin-right: .5em; accent-color: #318653; }}
code {{
    padding: .15em .38em;
    border-radius: 5px;
    background: #f0f2ed;
    color: #344537;
    font: .9em ui-monospace, SFMono-Regular, Consolas, monospace;
}}
pre {{
    overflow-x: auto;
    padding: 18px 20px;
    border: 1px solid #e2e6df;
    border-radius: 10px;
    background: #f7f8f5;
    line-height: 1.55;
}}
pre code {{ padding: 0; background: transparent; color: inherit; }}
table {{ width: 100%; border-collapse: collapse; margin: 1.4em 0; }}
th, td {{ padding: 9px 12px; border: 1px solid #dfe4da; text-align: left; }}
th {{ background: #f2f5ef; }}
tr:nth-child(even) td {{ background: #fafbf9; }}
.spoiler {{
    padding: 0 .2em;
    border-radius: 3px;
    background: #30352f;
    color: transparent;
    cursor: pointer;
}}
.spoiler:hover, .spoiler:focus {{ color: #fff; }}
.markdown-alert {{
    margin: 1.2em 0;
    padding: 12px 16px;
    border-left: 4px solid #8ba78f;
    border-radius: 6px;
    background: #f4f7f2;
}}
.markdown-alert-title {{ margin: 0 0 .4em; font-weight: 700; }}
.markdown-alert-warning, .markdown-alert-caution {{ border-left-color: #c58b43; }}
.markdown-alert-important {{ border-left-color: #8d7ac4; }}
.artemis-tenor-embed {{ margin: 1.5em 0; }}
.artemis-tenor-embed iframe {{
    width: min(100%, 560px);
    aspect-ratio: 16 / 9;
    border: 0;
    border-radius: 10px;
}}
@media (max-width: 640px) {{
    body {{ padding: 0; background: #fff; }}
    main {{ padding: 28px 20px; border: 0; border-radius: 0; box-shadow: none; }}
}}
</style>
</head>
<body>
<main>
{body}
</main>
</body>
</html>
"#
    )
}

impl Render for ArtemisApp {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let collapsed = self.sidebar_collapsed;
        let preview_visible = self.preview_visible;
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
                    .min_w(px(132.))
                    .max_w(px(210.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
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
                        this.persist_session();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(if document.document.is_dirty() {
                                format!("{} •", document.title)
                            } else {
                                document.title.clone()
                            }),
                    )
                    .child(
                        div()
                            .id(format!("close-document-tab-{index}"))
                            .size(px(22.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_sm()
                            .cursor_pointer()
                            .text_color(rgb(0xffaeb5bf))
                            .hover(|style| style.bg(rgb(0xff454c57)).text_color(rgb(0xfff0f2f5)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                cx.stop_propagation();
                                this.close_document(index, window, cx);
                            }))
                            .child("×"),
                    )
            }))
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
            .on_action(cx.listener(|this, _: &TogglePreview, _, cx| {
                this.toggle_preview(cx);
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xff17191d))
            .child(Toolbar::render_bar(
                collapsed,
                preview_visible,
                active_title,
                ToolbarActions {
                    toggle: cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.sidebar_collapsed = !this.sidebar_collapsed;
                        cx.notify();
                    }),
                    find: cx.listener(|this, _: &ClickEvent, _, cx| {
                        let state = this.documents[this.active_document].state.clone();
                        state.update(cx, |state, cx| state.open_search(false, cx));
                    }),
                    open: cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_document(window, cx);
                    }),
                    save: cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.save_active_document(cx);
                    }),
                    save_all: cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.save_all_documents(cx);
                    }),
                    save_as: cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.save_active_document_as(cx);
                    }),
                    export_html: cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.export_active_document_html(cx);
                    }),
                    toggle_preview: cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.toggle_preview(cx);
                    }),
                },
            ))
            .child(tabs)
            .child(Toolbar::render_markdown_format_bar(MarkdownFormatActions {
                bold: cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.wrap_active_selection("**", "**", window, cx);
                }),
                italic: cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.wrap_active_selection("*", "*", window, cx);
                }),
                underline: cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.wrap_active_selection("__", "__", window, cx);
                }),
                strikethrough: cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.wrap_active_selection("~~", "~~", window, cx);
                }),
                inline_code: cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.wrap_active_selection("`", "`", window, cx);
                }),
                link: cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.wrap_active_selection("[", "](url)", window, cx);
                }),
                spoiler: cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.wrap_active_selection("||", "||", window, cx);
                }),
            }))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .min_h(px(0.))
                    .when(!collapsed, |layout| {
                        let recent_items =
                            self.recent_files.iter().enumerate().map(|(index, path)| {
                                let title = file_title(path);
                                let location = path.display().to_string();
                                div()
                                    .id(format!("recent-file-{index}"))
                                    .w_full()
                                    .p(px(8.))
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(rgb(0xff343a43)))
                                    .on_click(cx.listener(
                                        move |this, _: &ClickEvent, window, cx| {
                                            this.open_recent_document(index, window, cx);
                                        },
                                    ))
                                    .child(div().text_sm().child(title))
                                    .child(
                                        div().text_xs().text_color(rgb(0xff929aa5)).child(location),
                                    )
                            });
                        layout.child(
                            div()
                                .w(px(248.))
                                .h_full()
                                .p(px(16.))
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .bg(rgb(0xff252a31))
                                .border_r_1()
                                .border_color(rgb(0xff343a43))
                                .text_color(rgb(0xffe3e7eb))
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_sm()
                                        .child("Recent files"),
                                )
                                .children(recent_items)
                                .when(self.recent_files.is_empty(), |panel| {
                                    panel.child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0xff929aa5))
                                            .child("Files you open will appear here."),
                                    )
                                }),
                        )
                    })
                    .child(Editor::render_panel(
                        active_state,
                        preview_html,
                        preview_visible,
                    )),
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

#[cfg(test)]
mod export_tests {
    use super::{build_export_html, escape_html_text};

    #[test]
    fn html_title_escapes_all_special_characters() {
        assert_eq!(
            escape_html_text("& < > \" '"),
            "&amp; &lt; &gt; &quot; &#39;"
        );
    }

    #[test]
    fn export_html_wraps_rendered_markdown_in_a_complete_document() {
        let html = build_export_html("Notes & <Draft>", "<h1>Hello</h1>");

        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("<meta charset=\"utf-8\">"));
        assert!(html.contains("<meta name=\"viewport\""));
        assert!(html.contains("<title>Notes &amp; &lt;Draft&gt;</title>"));
        assert!(html.contains("<main>\n<h1>Hello</h1>\n</main>"));
        assert!(html.ends_with("</html>\n"));
    }

    #[test]
    fn export_html_includes_responsive_document_styles() {
        let html = build_export_html("Notes", "<p>Body</p>");

        assert!(html.contains("max-width: 900px"));
        assert!(html.contains("@media (max-width: 640px)"));
        assert!(html.contains("<p>Body</p>"));
    }
}
