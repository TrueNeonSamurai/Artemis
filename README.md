# Artemis

Artemis is a native Rust Markdown editor built with GPUI and GPUI Kit. It pairs a Markdown source editor with a live preview and keeps documents in plain-text Markdown files.

> **Project status:** actively developed. Windows x64 installer packages are built by GitHub Actions; versioned GitHub Releases are published when a matching version tag is pushed.

## Features

- **Source editor:** Markdown syntax highlighting, line numbers, and code/section folding.
- **Live preview:** rendered Markdown preview with a toggle to give the source editor more room.
- **Markdown V3:** headings, lists, checklists, tables, links, images, footnotes, callouts, fenced code with syntax highlighting, spoilers, and more. See [the Markdown V3 guide](docs/MARKDOWN_V3.md).
- **Formatting toolbar:** Bold, Italic, Underline, Strikethrough, Inline Code, Link, and Spoiler. Select text first to wrap it; with no selection, the insertion point is placed between the markers.
- **Multiple tabs:** independent documents, dirty-state indicators, and per-tab close controls.
- **File workflow:** Open, Save, Save As, Save All, recent files, and standalone HTML export.
- **Find and replace:** search within the active document and replace matches.
- **Recovery:** open tabs and unsaved content are saved to a local session snapshot and restored when Artemis starts again.
- **Status bar:** line, word, and character counts, plus save-state feedback.

## Windows installer

The [Windows Installer Build workflow](https://github.com/TrueNeonSamurai/Artemis/actions/workflows/windows-release.yml) builds a Windows x64 setup executable on every push to `main` and can also be started manually from the Actions tab.

To install a build:

1. Open the [Windows Installer Build workflow](https://github.com/TrueNeonSamurai/Artemis/actions/workflows/windows-release.yml).
2. Open a successful run and download the **Artemis-Windows-Installer** artifact.
3. Run `Artemis-Setup.exe` and follow the setup wizard.

The installer creates a Start-menu shortcut, offers an optional desktop shortcut, and registers Artemis in Windows Installed Apps so it can be uninstalled normally. It installs for the current Windows account and does not require a separate portable ZIP.

Pushing a tag that matches the version in `Cargo.toml` (for example, `v0.1.0`) publishes `Artemis-Setup.exe` and its SHA-256 checksum as a GitHub Release.

## Keyboard shortcuts

`secondary` means **Ctrl** on Windows/Linux and **Cmd** on macOS.

| Action | Shortcut |
| --- | --- |
| New tab | `Ctrl/Cmd + N` |
| Open file | `Ctrl/Cmd + O` |
| Save | `Ctrl/Cmd + S` |
| Save As | `Ctrl/Cmd + Shift + S` |
| Close active tab | `Ctrl/Cmd + W` |
| Toggle live preview | `Ctrl/Cmd + Shift + P` |
| Undo | `Ctrl + Z` on Windows/Linux; `Cmd + Z` on macOS |
| Redo | `Ctrl + Y` on Windows/Linux; `Cmd + Shift + Z` on macOS |

Undo and redo are provided by the focused GPUI editor.

## Build from source

### Requirements

- Rust stable toolchain (including Cargo).
- A native build environment supported by GPUI.
- On Windows, the x64 MSVC C++ build tools and Windows SDK.
- To compile the Windows installer locally, install Inno Setup 6.
- On Debian/Ubuntu Linux, install the same system libraries used by CI:

```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential pkg-config libfontconfig-dev libwayland-dev \
  libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1
```

### Run

Clone the repository, enter its directory, and run:

```sh
cargo run
```

The first build downloads and compiles the Rust dependencies.

## Development checks

Run the same checks used by GitHub Actions before submitting changes:

```sh
cargo fmt --all -- --check
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
```

The CI workflow currently runs on Ubuntu Linux. The Windows installer workflow separately builds and packages the x64 Windows application.

## Markdown reference

See [docs/MARKDOWN_V3.md](docs/MARKDOWN_V3.md) for the supported syntax, examples, and current renderer limitations.

## License

Artemis is licensed under the [MIT License](LICENSE). Third-party dependencies retain their own licenses; see [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
