<div align="center">

# LiquidGUI

### The GPU-Accelerated Liquid Template Workbench

**A native desktop studio for the Liquid template language — write, test, and debug templates with live rendering, powered by [Fluid-rs](https://github.com/jcardoso13/Fluid-rs).**

[![License: MIT](https://img.shields.io/badge/License-MIT-0574BF.svg?style=flat-square)](LICENSE)
[![Version](https://img.shields.io/badge/version-1.0.1-FFC400.svg?style=flat-square)](Cargo.toml)
[![Rust](https://img.shields.io/badge/rust-1.88%2B-070F26.svg?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![GPUI](https://img.shields.io/badge/GPUI-GPU%20accelerated-38BDF8.svg?style=flat-square)](https://www.gpui.rs/)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-0574BF.svg?style=flat-square)](#-installation)

[📖 **Full Documentation**](docs/index.html) · [🚀 Quick Start](#-quick-start) · [⌨️ Shortcuts](#-keyboard-shortcuts) · [🎨 Features](#-features) · [📦 Installation](#-installation)

---

![LiquidGUI Workspace](packaging/liquid-gui.png)

</div>

## 💧 What is LiquidGUI?

LiquidGUI is a **professional desktop workbench** for the [Liquid template language](https://shopify.github.io/liquid/). Whether you're building Shopify themes, generating documents, or debugging template logic, LiquidGUI gives you a fast, visual, GPU-accelerated environment with **live rendering as you type**.

Built with [GPUI](https://www.gpui.rs/) (the same framework powering Zed editor) and powered by [Fluid-rs](https://github.com/jcardoso13/Fluid-rs) — the most behaviorally-accurate Liquid engine for Rust.

```
┌──────────────────────────────────────────────────────────────────────┐
│ ◉ LiquidGUI [STUDIO]  │  File  Edit  View  Help  │ [Pipeline|Dual|Tabs] ▶ │
├──────────────────────┬───────────────────────┬───────────────────────┤
│ 01 INPUT JSON        │ 02 LIQUID TEMPLATE    │ 03 RENDERED OUTPUT    │
│ ✓ 3 top-level keys   │ untitled.liquid       │ ✓ 0.12 ms · 433 B     │
├──────────────────────┼───────────────────────┼───────────────────────┤
│ {                    │ Hello {{ user.name }} │ Hello Ada!            │
│   "user": {          │ You have {{ orders.   │ You have 3 orders.    │
│     "name": "ada"    │   size }} orders.     │                       │
│   },                 │                       │                       │
│   "orders": [1,2,3]  │                       │                       │
│ }                    │                       │                       │
├──────────────────────┴───────────────────────┴───────────────────────┤
│ ● Ready · drop .json/.liquid   ● Live Render │ Wrap: On │ Ln 1, C1  │
└──────────────────────────────────────────────────────────────────────┘
```

---

## 🌟 Why LiquidGUI?

| Challenge | LiquidGUI Solution |
|---|---|
| **Blind template development** | Live rendering with debounced updates as you type |
| **No Liquid tooling for desktop** | Native GPU-accelerated app with syntax highlighting |
| **Debugging is guesswork** | Inline error banners with staged diagnostics |
| **Context switching to docs** | Built-in searchable Liquid reference with click-to-insert |
| **Format conversion tedium** | Output as TXT / CSV / JSON / XML with pretty-print options |

---

## ✨ Features

### 🎨 Three Workspace Layouts

Switch seamlessly between layouts with `Ctrl+Shift+L`:

| Layout | Description | Best For |
|---|---|---|
| **Pipeline** | 3-pane split: Input → Template → Output | Full workflow visibility |
| **Dual** | Editor + live output side-by-side | Focused template editing |
| **Tabs** | Single-pane with tab switching | Maximum editor space |

### 📝 Professional Editors

<details>
<summary><b>JSON Input Editor</b></summary>

- Pure-Rust syntax highlighting (no external dependencies)
- Code folding with indent guides
- Live JSON validity telemetry (`✓ 3 top-level keys: page, customer, orders`)
- One-click pretty-printing (`Ctrl+Space`)
- Drag & drop `.json` files onto the window

</details>

<details>
<summary><b>Liquid + HTML Template Editor</b></summary>

- Syntax highlighting for Liquid tags, output delimiters, filters
- String, number, and comment highlighting
- `{% comment %}` and `{% raw %}` block detection
- Inline HTML highlighting
- Block code folding
- Snippet insertion from the reference panel

</details>

<details>
<summary><b>Output Pane</b></summary>

- Live rendered output with timing and size telemetry
- **Format selection**: TXT / CSV / JSON / XML
- Format-aware syntax highlighting and code folding
- Pretty-print options:
  - Indentation control
  - JSON key sorting
  - XML empty-tag collapsing
  - CSV aligned table with delimiter detection
  - TXT blank-line cleanup
- One-click copy (`Ctrl+Shift+C`)
- Format-aware Save defaults
- Inline error and format-warning banners

</details>

### 🎨 NTT DATA-Inspired Design System

Two curated color palettes, toggle with `Ctrl+Shift+T`:

| Theme | Palette |
|---|---|
| **Deep Future (Dark)** | Black Pearl `#070F26` · Future Blue `#0574BF` · Sky `#38BDF8` · Amber `#FFC400` |
| **Crisp Architecture (Light)** | Ice White `#F3F6FB` · Pure White `#FFFFFF` · Deep Navy `#070F26` · Future Blue `#0574BF` · Amber `#FFC400` |

### 📚 Interactive Liquid Reference

Press `F1` to open the searchable reference:

- All Liquid tags with syntax and examples
- Language semantics (truthiness, equality, scoping)
- All **68 built-in filters** with descriptions
- CloudLiquid extra filters (toggleable)
- **Clickable chips** that insert syntax directly into the editor

### ⚙️ Engine Settings

Press `Ctrl+,` to configure:

| Setting | Description |
|---|---|
| Strict variables | Error on undefined variables |
| Strict filters | Error on unknown filters |
| `{% liquid %}` support | Enable compact tag syntax |
| Parenthesized expressions | Enable `(expr)` grouping |
| Execution step limit | Prevent infinite loops |
| Include/render root | Custom folder for template resolution |
| Extra data filters | Enable CloudLiquid DataFilters |

### 💾 Persistent Sessions

Everything is automatically saved and restored:

- Open documents and file paths
- Recent files history
- Workspace layout preference
- Theme selection (Dark/Light)
- Zoom level
- Parser and engine preferences

---

## 🚀 Quick Start

### From Source

```shell
# Clone
.git clone https://github.com/jcardoso13/LiquidGUI.git
cd LiquidGUI

# Run (development)
cargo run --release

# Or build and run the binary
cargo build --release
./target/release/liquid-gui [template.liquid] [input.json]
```

### Linux (Debian/Ubuntu)

```shell
# Build the .deb package
./packaging/build-deb.sh

# Install
sudo dpkg -i dist/liquid-gui_1.0.1-1_amd64.deb
# or for ARM64:
sudo dpkg -i dist/liquid-gui_1.0.1-1_arm64.deb
```

### Linux (Arch / AUR)

```shell
cd packaging
makepkg -si
```

### Pre-built Releases

Download from [GitHub Releases](https://github.com/jcardoso13/LiquidGUI/releases):

| Platform | Package |
|---|---|
| Windows x64 | `.exe` (portable) |
| Windows ARM64 | `.exe` (portable) |
| Linux x64 | `.deb` |
| Linux ARM64 | `.deb`, `.pkg.tar.zst` (Arch), `.AppImage` |

### Building from Source — Linux Dependencies

```shell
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

---

## ⌨️ Keyboard Shortcuts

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

📖 **[Complete shortcut reference →](docs/keyboard-shortcuts.html)**

---

## 🔗 How JSON Maps to Liquid

Identical to Fluid-rs's test harness — every top-level JSON key becomes a variable, and the whole document is exposed as `data`:

**Input JSON:**
```json
{
  "customer": { "name": "ada" },
  "orders": [1, 2, 3]
}
```

**Liquid Template:**
```liquid
Hello {{ customer.name | capitalize }}!
You have {{ orders.size }} orders.

{{ data.orders.size }}  ← whole document as `data`
{{ data.customer.name }} ← nested access via `data`
```

**Output:**
```
Hello Ada!
You have 3 orders.

3
ada
```

`{% include %}` and `{% render %}` resolve files relative to the template's folder (configurable in Settings).

---

## 🏗️ Architecture

```mermaid
flowchart TB
    subgraph App["LiquidGUI Application"]
        direction TB
        MAIN["main.rs<br/>GPUI bootstrap"]
        APP["app.rs (3,667 lines)<br/>LiquidApp workbench"]
        
        subgraph Editors["Editors"]
            direction LR
            ED["editor.rs<br/>EditorState setup"]
            HL["highlight.rs (1,349 lines)<br/>JSON/Liquid/HTML highlighter"]
        end
        
        subgraph Render["Rendering"]
            direction LR
            R["render.rs<br/>fluid-rs bridge"]
            OF["output_format.rs (1,153 lines)<br/>TXT/CSV/JSON/XML formatting"]
        end
        
        subgraph Support["Support Systems"]
            direction LR
            FD["file_dialog.rs (729 lines)<br/>Open/Save browser"]
            HELP["help.rs (905 lines)<br/>Liquid reference"]
            P["persistence.rs<br/>JSON session state"]
            S["samples.rs<br/>bundled examples"]
            T["theme.rs<br/>NTT DATA palettes"]
        end
    end
    
    subgraph Engine["Fluid-rs Engine"]
        direction TB
        PARSE["Parser"]
        RENDER["Renderer"]
        FILTERS["Filters (68+)"]
        PARSE --> RENDER --> FILTERS
    end
    
    MAIN --> APP
    APP --> Editors
    APP --> Render
    APP --> Support
    R -->|"Template + JSON"| Engine
    Engine -->|"Rendered output"| OF
```

### Module Overview

| Module | Lines | Role |
|---|---:|---|
| `app.rs` | 3,667 | Main workbench, menus, layouts, status bar, settings |
| `highlight.rs` | 1,349 | Pure-Rust JSON/Liquid/HTML syntax highlighter |
| `output_format.rs` | 1,153 | TXT/CSV/JSON/XML output formatting |
| `help.rs` | 905 | Searchable Liquid reference with insert chips |
| `file_dialog.rs` | 729 | In-app Open/Save file browser |
| `samples.rs` | 418 | Welcome workspace and bundled examples |
| `theme.rs` | 440 | NTT DATA color palettes |
| `render.rs` | 337 | Bridge to fluid-rs engine |
| `persistence.rs` | 102 | Cross-platform JSON session persistence |
| `editor.rs` | 64 | EditorState configuration |
| `assets.rs` | 66 | Embedded brand logo and icons |
| `main.rs` | 64 | GPUI application bootstrap |

---

## 🎁 Bundled Examples

Access via **File ▸ Import Example**:

| Example | Description |
|---|---|
| Welcome | Interactive tour of LiquidGUI features |
| Customer Orders | E-commerce order summary with loops |
| Invoice | PDF-ready invoice template |
| HTML Email | Responsive HTML email template |
| CSV Export | Data transformation to CSV |
| XML Sitemap | XML generation from JSON data |
| JSON Transform | JSON-to-JSON mapping |

---

## 📖 Documentation

| Resource | Link |
|---|---|
| 📘 Full documentation site | [docs/index.html](docs/index.html) |
| 🚀 Getting started | [docs/getting-started.html](docs/getting-started.html) |
| ✨ Features guide | [docs/features.html](docs/features.html) |
| ⌨️ Keyboard shortcuts | [docs/keyboard-shortcuts.html](docs/keyboard-shortcuts.html) |
| 📚 Liquid reference | [docs/liquid-reference.html](docs/liquid-reference.html) |
| ⚙️ Settings guide | [docs/settings.html](docs/settings.html) |
| 📦 Installation | [docs/installation.html](docs/installation.html) |

---

## 🧪 Tests

```shell
cargo test
```

Covers the render bridge (welcome sample, JSON/parse error staging) and the highlighter (source-text preservation, raw/comment block handling).

---

## 🌐 Ecosystem

LiquidGUI is part of the opencodelab Liquid project family:

```mermaid
flowchart LR
    LG["🖥️ LiquidGUI<br/>desktop workbench"] --> FR["💧 Fluid-rs<br/>template engine"]
    FR --> LC["⌨️ LiquidConsole<br/>CLI tool"]
    FR --> RCL["☁️ RustCloudLiquid<br/>transform service"]
    RCL --> AZ["🔷 AzureLiquid"]
    RCL --> OS["🔶 OpenshiftLiquid"]
    FR --> LF["⚡ LogicForge<br/>workflow engine"]
```

| Project | Description |
|---|---|
| [Fluid-rs](https://github.com/jcardoso13/Fluid-rs) | The Liquid template engine powering LiquidGUI |
| [LiquidConsole](https://github.com/jcardoso13/LiquidConsole-rs) | CLI for testing and diffing Liquid implementations |
| [RustCloudLiquid](https://github.com/jcardoso13/RustCloudLiquid) | HTTP transform service for JSON/CSV/XML → Liquid |
| [logicforge](https://github.com/jcardoso13/logicforge) | Workflow engine with Liquid activity support |

---

## 📄 License

MIT — see [LICENSE](LICENSE) for details.

---

<div align="center">

**Built with 💙 in Rust + GPUI**

[Report an issue](https://github.com/jcardoso13/LiquidGUI/issues) · [Contribute](https://github.com/jcardoso13/LiquidGUI/pulls) · [Star on GitHub](https://github.com/jcardoso13/LiquidGUI)

</div>
