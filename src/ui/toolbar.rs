use gpui::{
    App, ClickEvent, FontWeight, IntoElement, StatefulInteractiveElement, Window, div, prelude::*,
    px, rgb,
};

pub struct ToolbarActions<Toggle, Find, Open, Save, SaveAll, SaveAs, ExportHtml, TogglePreview> {
    pub toggle: Toggle,
    pub find: Find,
    pub open: Open,
    pub save: Save,
    pub save_all: SaveAll,
    pub save_as: SaveAs,
    pub export_html: ExportHtml,
    pub toggle_preview: TogglePreview,
}

pub struct MarkdownFormatActions<Bold, Italic, Underline, Strikethrough, InlineCode, Link, Spoiler>
{
    pub bold: Bold,
    pub italic: Italic,
    pub underline: Underline,
    pub strikethrough: Strikethrough,
    pub inline_code: InlineCode,
    pub link: Link,
    pub spoiler: Spoiler,
}

fn format_button<OnClick>(
    id: &'static str,
    label: &'static str,
    on_click: OnClick,
) -> impl IntoElement
where
    OnClick: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    div()
        .id(id)
        .px(px(10.))
        .py(px(5.))
        .rounded_md()
        .cursor_pointer()
        .text_color(rgb(0xffd9dde3))
        .text_sm()
        .hover(|style| style.bg(rgb(0xff343a43)))
        .on_click(on_click)
        .child(label)
}

pub struct Toolbar;

impl Toolbar {
    pub fn render_bar<Toggle, Find, Open, Save, SaveAll, SaveAs, ExportHtml, TogglePreview>(
        sidebar_collapsed: bool,
        preview_visible: bool,
        active_title: String,
        actions: ToolbarActions<
            Toggle,
            Find,
            Open,
            Save,
            SaveAll,
            SaveAs,
            ExportHtml,
            TogglePreview,
        >,
    ) -> impl IntoElement
    where
        Toggle: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Find: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Open: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Save: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        SaveAll: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        SaveAs: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        ExportHtml: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        TogglePreview: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    {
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
                    .on_click(actions.toggle)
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
                    .on_click(actions.find)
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
                    .on_click(actions.open)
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
                    .on_click(actions.save)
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
                    .on_click(actions.save_all)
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
                    .on_click(actions.save_as)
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
                    .on_click(actions.toggle_preview)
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
                    .on_click(actions.export_html)
                    .child("Export HTML"),
            )
    }

    pub fn render_markdown_format_bar<
        Bold,
        Italic,
        Underline,
        Strikethrough,
        InlineCode,
        Link,
        Spoiler,
    >(
        actions: MarkdownFormatActions<
            Bold,
            Italic,
            Underline,
            Strikethrough,
            InlineCode,
            Link,
            Spoiler,
        >,
    ) -> impl IntoElement
    where
        Bold: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Italic: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Underline: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Strikethrough: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        InlineCode: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Link: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        Spoiler: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    {
        div()
            .h(px(38.))
            .w_full()
            .px(px(14.))
            .flex()
            .items_center()
            .gap(px(6.))
            .bg(rgb(0xff252a31))
            .border_b_1()
            .border_color(rgb(0xff343a43))
            .child(
                div()
                    .mr(px(6.))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(0xff929aa5))
                    .child("FORMAT"),
            )
            .child(format_button("format-bold", "Bold", actions.bold))
            .child(format_button("format-italic", "Italic", actions.italic))
            .child(format_button(
                "format-underline",
                "Underline",
                actions.underline,
            ))
            .child(format_button(
                "format-strikethrough",
                "Strike",
                actions.strikethrough,
            ))
            .child(format_button(
                "format-inline-code",
                "Code",
                actions.inline_code,
            ))
            .child(format_button("format-link", "Link", actions.link))
            .child(format_button("format-spoiler", "Spoiler", actions.spoiler))
    }
}
