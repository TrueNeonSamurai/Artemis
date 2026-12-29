# Artemis

A calm, lightweight native text editor built with **Rust** and **GPUI**.

Artemis is designed around local files, a distraction-free writing surface, and a customizable macOS-inspired sidebar. Its long-term goal is to provide a thoughtfully extended Markdown dialect ("Markdown V3") without the weight of a large knowledge-management application.

## Project status

**Early development — first UI shell.**

The initial milestone is a native GPUI window with:
- A collapsible navigation sidebar.
- Independent sidebar and editor surface settings.
- A writing-first layout and status bar.
- A cross-platform foundation, with native Windows backdrop integration planned separately.

Material names are currently represented by UI surface styles. Real Windows Mica, Mica Alt, and Acrylic integration is planned for the Windows platform layer.

## Development

Artemis uses the official GPUI crates from crates.io.

On Debian/Ubuntu-based Linux environments, install the native dependencies:

```sh
sudo apt update
sudo apt install build-essential pkg-config libfontconfig-dev \
  libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1
```

Then run:

```sh
cargo check
cargo run
```

## License

Artemis is licensed under the MIT License. See [LICENSE](LICENSE).

GPUI and other third-party dependencies retain their respective licenses.
