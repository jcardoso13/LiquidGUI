# AGENTS.md — LiquidGUI

## Project Overview

**LiquidGUI** is a GPU-accelerated desktop workbench for the **Liquid template
language**, built with [**GPUI**](https://www.gpui.rs/) and powered by
[`fluid-rs`](https://crates.io/crates/fluid-rs). It features a refined interface
inspired by **NTT DATA** visual design.

Three live stages (Input JSON → Liquid Template → Rendered Output), three
resizable layouts (Pipeline / Dual / Tabs), and live rendering as you type.

- **Binary name:** `liquid-gui`
- **Version:** 1.0.1
- **License:** MIT
- **Repository:** https://github.com/jcardoso13/LiquidGUI
- **Rust:** 1.88+
- **Lines of code:** ~9,300 (src/)

## Build & Run Commands

```sh
cargo run --release          # Run (release mode)
cargo build --release        # Build binary only
cargo test                   # Run tests
./target/release/liquid-gui [template.liquid] [input.json]  # Run with files
```

### Linux Build Dependencies

```sh
# Debian/Ubuntu
sudo apt install pkg-config libfontconfig1-dev libfreetype6-dev \
  libxcb1-dev libxcb-xkb-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libvulkan-dev

# Fedora
sudo dnf install pkgconf-pkg-config fontconfig-devel freetype-devel \
  libxcb-devel libxkbcommon-devel libxkbcommon-x11-devel \
  wayland-devel vulkan-loader-devel

# Arch
sudo pacman -S pkgconf fontconfig freetype2 libxcb libxkbcommon \
  libxkbcommon-x11 wayland vulkan-icd-loader
```

### Runtime Requirements

| Platform | Graphics API |
|---|---|
| Linux | Vulkan, Wayland, or X11 |
| Windows | Direct3D 12 |
| macOS | Metal |

## Packaging

```sh
./packaging/build-deb.sh     # Build .deb package (Debian/Ubuntu)
cd packaging && makepkg -si  # Build Arch Linux package (PKGBUILD)
```

GitHub Actions release workflow (`.github/workflows/release.yml`) builds:
- Windows x64/ARM64: `.exe` (portable)
- Linux x64/ARM64: `.deb`
- Linux ARM64: `.pkg.tar.zst` (Arch), `.AppImage`

### Publishing a Release

```sh
# 1. Update version in Cargo.toml
# 2. Refresh lockfile
cargo update --package liquid-gui --offline
cargo test --locked

# 3. Commit and tag
git add Cargo.toml Cargo.lock
git commit -m "Bump version to X.Y.Z"
git tag liquidgui-vX.Y.Z
git push origin liquidgui-vX.Y.Z
```

The tag must match the package version (e.g., `liquidgui-v1.0.1` for version `1.0.1`).

## Project Structure

```
src/
├── main.rs           # GPUI bootstrap, frameless TitleBar window (64 lines)
├── app.rs            # LiquidApp workbench: menus, layouts, status bar, settings (3,667 lines)
├── assets.rs         # AppAssets, embedded brand logo PNG, Lucide icons (66 lines)
├── editor.rs         # EditorState setup: line numbers, folding, snippets (64 lines)
├── highlight.rs      # Pure-Rust JSON/Liquid/HTML syntax highlighter (1,349 lines)
├── render.rs         # Bridge to fluid-rs: JSON + template → output (337 lines)
├── output_format.rs  # TXT/CSV/JSON/XML output formatting (1,153 lines)
├── file_dialog.rs    # In-app Open/Save file browser with ~/ expansion (729 lines)
├── help.rs           # Searchable Liquid reference with insert chips (905 lines)
├── persistence.rs    # Cross-platform JSON session persistence (102 lines)
├── samples.rs        # Welcome workspace and bundled examples (418 lines)
└── theme.rs          # NTT DATA Dark/Light palettes & HighlightTheme (440 lines)

assets/
└── brand/
    └── liquid-gui.png    # Brand logo

packaging/
├── build-deb.sh           # .deb builder script
├── liquid-gui.desktop     # Freedesktop entry
├── liquid-gui.png         # Icon (PNG)
├── liquid-gui.svg         # Icon (SVG)
├── liquid-gui.sh          # Launcher script
├── make_icon.py           # Icon generator
└── PKGBUILD               # Arch Linux package recipe

docs/                      # Static documentation website
├── index.html
├── getting-started.html
├── installation.html
├── features.html
├── keyboard-shortcuts.html
├── settings.html
├── liquid-reference.html
├── css/style.css
└── js/main.js

.github/
└── workflows/
    └── release.yml        # Multi-platform release builds
```

## Code Conventions

- **Edition:** 2021
- **GUI framework:** GPUI 0.3 + gpui-component 1.0 + gpui-platform
- **Text buffer:** `ropey` (pinned to `=2.0.0-beta.1`)
- **Template engine:** `fluid-rs` from crates.io (not a path dependency)
- **Serialization:** `serde` + `serde_json` with `preserve_order`
- **Image handling:** `image` crate for icon loading
- **Error handling:** Staged diagnostics — parse errors and render errors are shown
  as inline banners, not panics
- **Formatting:** Standard `rustfmt`

## Key Architectural Decisions

### 1. fluid-rs from crates.io

The engine is the **published** `fluid-rs` crate, not a path dependency. This means
no sibling checkout is needed for builds. To upgrade the engine, bump the `fluid-rs`
version in `Cargo.toml`.

### 2. Pure-Rust Syntax Highlighting

`highlight.rs` implements JSON, Liquid, and HTML highlighting without external
highlighting libraries. It handles Liquid-specific constructs: `{% comment %}` blocks,
`{% raw %}` blocks, output delimiters, filters, and inline HTML.

### 3. JSON → Liquid Variable Mapping

Every top-level JSON key becomes a Liquid variable. The whole document is also
exposed as `data`. This matches Fluid-rs's own test harness:

```json
{ "customer": { "name": "ada" }, "orders": [1, 2, 3] }
```

```liquid
{{ customer.name }}    ← direct access
{{ data.customer.name }} ← via data
{{ orders.size }}      ← array property
```

### 4. Debounced Live Rendering

The output pane re-renders as you type (debounced). Rendering uses the same
Fluid-rs engine identically to the parity harness. Render timing and output size
are shown in the pane header.

### 5. Session Persistence

All state is saved to JSON and restored on restart:
- Linux: `~/.config/liquid-gui/session.json`
- Windows: `%APPDATA%\liquid-gui\session.json`
- macOS: `~/Library/Application Support/liquid-gui/session.json`

Persisted: documents, file paths, recent files, layout, theme, zoom, parser preferences.

### 6. NTT DATA Design System

Two curated color palettes:

| Theme | Key Colors |
|---|---|
| **Deep Future (Dark)** | Black Pearl `#070F26`, Future Blue `#0574BF`, Sky `#38BDF8`, Amber `#FFC400` |
| **Crisp Architecture (Light)** | Ice White `#F3F6FB`, Pure White `#FFFFFF`, Deep Navy `#070F26`, Future Blue `#0574BF`, Amber `#FFC400` |

Toggle with `Ctrl+Shift+T`.

## Keyboard Shortcuts

| Keys | Action |
|---|---|
| `Ctrl+N` | New template |
| `Ctrl+O` / `Ctrl+Shift+O` | Open template / input JSON |
| `Ctrl+S` / `Ctrl+Shift+S` | Save template / save as… |
| `Ctrl+Enter` | Render now |
| `Ctrl+Space` | Format JSON input |
| `Ctrl+Shift+C` | Copy rendered output |
| `Ctrl+1` / `Ctrl+2` / `Ctrl+3` | Focus Input / Template / Output pane |
| `Ctrl+Shift+L` | Cycle layout (Pipeline / Dual / Tabs) |
| `Ctrl+Shift+T` | Toggle Dark / Light theme |
| `Ctrl+,` | Open Settings |
| `F1` | Open Liquid Reference |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset |
| `Ctrl+Tab` | Next pane |
| `Ctrl+F` | Find / replace |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / redo |

## Output Formats

The output pane supports four formats with format-aware highlighting and pretty-printing:

| Format | Highlighting | Pretty-Print Options |
|---|---|---|
| TXT | Plain text | Blank-line cleanup |
| CSV | Delimiter detection | Aligned table, custom delimiter |
| JSON | Full JSON | Indentation, key sorting |
| XML | Full XML | Indentation, empty-tag collapsing |

## Tests

```sh
cargo test
```

Covers the render bridge (welcome sample, JSON/parse error staging) and the
highlighter (source-text preservation, raw/comment block handling).

## Related Projects

- [Fluid-rs](https://github.com/jcardoso13/Fluid-rs) — The Liquid template engine powering LiquidGUI
- [LiquidConsole](https://github.com/jcardoso13/LiquidConsole-rs) — CLI for testing/diffing Liquid implementations
- [RustCloudLiquid](https://github.com/jcardoso13/RustCloudLiquid) — HTTP transform service
- [logicforge](https://github.com/jcardoso13/logicforge) — Workflow engine with Liquid activity support
- [opencodelab](https://github.com/jcardoso13/opencodelab) — Umbrella workspace
