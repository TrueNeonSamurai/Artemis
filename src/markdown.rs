//! Artemis Markdown V3 dialect.
//!
//! V3 combines the familiar heading, paragraph, link, image and list syntax
//! with Discord-style inline formatting and selected writing-focused
//! extensions. Parsing is kept separate from GPUI so it can be tested alone.

use comrak::options::Plugins;
use comrak::plugins::syntect::SyntectAdapter;
use comrak::{Options, markdown_to_html_with_plugins};

/// Render Markdown V3 source to HTML.
///
/// Syntax rules:
/// - \`**bold**\`, \`*italic*\`, \`__underline__\`, \`~~strike~~\`,
///   \`||spoiler||\`, and backtick inline code.
/// - Triple-backtick fenced code blocks accept language identifiers.
/// - GFM tables, task lists, autolinks and footnotes are enabled.
/// - GitHub-style callouts use \`> [!NOTE]\`, \`> [!TIP]\`,
///   \`> [!IMPORTANT]\`, \`> [!WARNING]\`, or \`> [!CAUTION]\`.
/// - A standalone Tenor URL is rendered as an embedded Tenor player.
///
/// Raw HTML remains disabled. Tenor embeds are generated only from validated
/// HTTPS Tenor URLs with a numeric media identifier.
pub fn render(source: &str) -> String {
    let (prepared, embeds) = extract_tenor_embeds(source);

    let mut options = Options::default();
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.extension.inline_footnotes = true;
    options.extension.underline = true;
    options.extension.spoiler = true;
    options.extension.alerts = true;

    let highlighter = SyntectAdapter::new(None);
    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(&highlighter);

    let mut html = markdown_to_html_with_plugins(&prepared, &options, &plugins);

    for (marker, embed) in embeds {
        let paragraph = format!("<p>{marker}</p>\n");
        html = html.replace(&paragraph, &embed);
        html = html.replace(&marker, &embed);
    }

    html
}

/// Replaces standalone, valid Tenor links with parser-safe marker paragraphs.
fn extract_tenor_embeds(source: &str) -> (String, Vec<(String, String)>) {
    let mut embeds = Vec::new();
    let mut output = String::with_capacity(source.len());

    for line in source.lines() {
        if let Some(id) = tenor_media_id(line.trim()) {
            let marker = format!("ARTEMIS_TENOR_EMBED_{}TOKEN", embeds.len());
            let embed = format!(
                "<div class=\"artemis-tenor-embed\"><iframe src=\"https://tenor.com/embed/{id}\" title=\"Tenor GIF\" loading=\"lazy\" allowfullscreen></iframe></div>"
            );
            embeds.push((marker.clone(), embed));
            output.push_str(&marker);
        } else {
            output.push_str(line);
        }
        output.push('\n');
    }

    if !source.ends_with('\n') {
        output.pop();
    }

    (output, embeds)
}

/// Accepts only HTTPS links on tenor.com and extracts a numeric media ID.
fn tenor_media_id(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = rest.split_once('/')?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    if host != "tenor.com" {
        return None;
    }

    let last_segment = path.split(['?', '#']).next()?.rsplit('/').next()?;
    let id = last_segment.rsplit('-').next()?;
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(id)
}

#[cfg(test)]
mod tests {
    use super::{render, tenor_media_id};

    #[test]
    fn discord_inline_formatting_is_supported() {
        let html = render("**bold** *italic* __underlined__ ~~gone~~ ||hidden||");
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<em>italic</em>"));
        assert!(html.contains("<u>underlined</u>"));
        assert!(html.contains("<del>gone</del>"));
        assert!(html.contains("class=\"spoiler\""));
    }

    #[test]
    fn fenced_code_blocks_keep_language_and_get_highlighted() {
        let html = render("```rust\nfn main() {}\n```");
        assert!(html.contains("language-rust"));
        assert!(html.contains("span"));
    }

    #[test]
    fn tables_and_checklists_are_enabled() {
        let table_html = render("| Task |\n| --- |\n| Done |");
        let checklist_html = render("- [x] Done");

        assert!(table_html.contains("<table>"));
        assert!(checklist_html.contains("type=\"checkbox\""));
    }

    #[test]
    fn callouts_are_enabled() {
        let html = render("> [!NOTE]\n> Remember this");
        assert!(html.contains("markdown-alert-note"));
    }

    #[test]
    fn footnotes_are_enabled() {
        let html = render("A note[^one].\n\n[^one]: Footnote text.");
        assert!(html.contains("footnote-ref"));
        assert!(html.contains("Footnote text."));
    }

    #[test]
    fn valid_tenor_links_are_embedded() {
        let html = render("https://tenor.com/view/example-123456");
        assert!(html.contains("https://tenor.com/embed/123456"));
        assert!(html.contains("iframe"));
    }

    #[test]
    fn non_tenor_or_non_https_links_are_not_embedded() {
        assert_eq!(tenor_media_id("https://example.com/view-123"), None);
        assert_eq!(tenor_media_id("http://tenor.com/view-123"), None);
        assert_eq!(tenor_media_id("https://tenor.com/view-no-id"), None);
    }

    #[test]
    fn raw_html_is_not_enabled() {
        let html = render("<script>alert(1)</script>");
        assert!(!html.contains("<script>"));
    }
}
