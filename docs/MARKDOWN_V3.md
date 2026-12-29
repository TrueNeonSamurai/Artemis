# Artemis Markdown V3

Artemis Markdown V3 is a writing-oriented Markdown dialect. It combines the
basic formatting expected from a lightweight notes editor with Discord-style
inline formatting and a small set of richer document features.

The source remains plain text Markdown. Rendering is handled by the independent
Rust document engine, not by the GPUI view.

## Formatting

| Feature | Syntax |
| --- | --- |
| Headings | `#` through `######` |
| Bold | `**text**` |
| Italic | `*text*` |
| Underline | `__text__` |
| Strikethrough | `~~text~~` |
| Spoiler | `||text||` |
| Inline code | `\`\`code\`\`` |
| Fenced code | Triple backticks, optionally followed by a language |
| Blockquote | `> text` |
| Unordered list | `- item`, `* item`, or `+ item` |
| Ordered list | `1. item` |
| Checklist | `- [ ] item` and `- [x] item` |
| Link | `[label](https://example.com)` |
| Image | `![alt](https://example.com/image.png)` |
| Horizontal rule | `---`, `***`, or `___` |
| Table | GitHub-Flavored Markdown table syntax |
| Footnote | `Text[^note]` with a matching `[^note]: Definition` |

## Code blocks

Fenced code blocks can name a language:

```markdown
\`\`\`rust
fn main() {
    println!("Hello, Artemis!");
}
\`\`\`
```

Artemis uses Syntect through Comrak to generate syntax-highlighted HTML for
known language identifiers. Unknown identifiers remain readable as ordinary
code blocks.

## Callouts

Callouts use the familiar blockquote form:

```markdown
> [!NOTE]
> A useful detail.

> [!TIP]
> A helpful suggestion.

> [!WARNING]
> Something that deserves attention.
```

Supported callout labels are NOTE, TIP, IMPORTANT, WARNING, and CAUTION.

## Tenor GIF embeds

A standalone HTTPS Tenor link is rendered as an embedded Tenor player:

```text
https://tenor.com/view/example-123456
```

Only links on `tenor.com` with a numeric media ID are embedded. Other links
remain ordinary Markdown text or links. The embed is lazy-loaded.

## Compatibility rules

- Double underscores mean **underline** in Artemis, not bold.
- Bold uses double asterisks.
- Spoilers use double vertical bars.
- Triple backticks create fenced code blocks; a language label enables
  language-aware highlighting.
- Raw HTML is not enabled by the parser. This keeps pasted Markdown safer and
  prevents arbitrary HTML from being treated as trusted document markup.

## Not in the first V3 parser pass

LaTeX/math rendering and Mermaid diagrams are intentionally reserved for a
later renderer milestone. Their syntax and rendering dependencies will be
added separately rather than pretending the current HTML output can display
them already.
