# LiquidGUI

A GPU-accelerated desktop workbench for the **Liquid template language**,
built with [**GPUI**](https://www.gpui.rs/) and powered by
[`Fluid-rs`](../Fluid-rs) — the Rust port of
[Fluid](https://github.com/sebastienros/fluid) (the .NET Liquid
implementation), featuring a refined interface inspired by **NTT DATA**
visual design.

Three live stages, three resizable layouts:

```
┌──────────────────────────────────────────────────────────────────────┐
│ ━━━ NTT DATA signature rule ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━ │
│ ◉ LiquidGUI [STUDIO] | File Edit View Help | [Pipeline|Dual|Tabs] ▶  │
├──────────────────────┬───────────────────────┬───────────────────────┤
│ 01 INPUT JSON        │ 02 LIQUID TEMPLATE    │ 03 RENDERED OUTPUT    │
│ ✓ 3 top-level keys   │ untitled.liquid       │ ✓ 0.12 ms · 433 B     │
├──────────────────────┼───────────────────────┼───────────────────────┤
│  JSON data model  →  │  Liquid template   →  │  live output          │
├──────────────────────┴───────────────────────┴───────────────────────┤
│ ● Ready · drop .json / .liquid   ● Live Render | Wrap: On | Ln 1, C1 │
└──────────────────────────────────────────────────────────────────────┘
```

The output pane re-renders **as you type** (debounced), using the Fluid-rs
engine identically to the parity harness: every top-level key of the JSON
input becomes a variable, and the whole document is also exposed as `data`.

## Features

* **GPUI native performance** — 60/120 FPS GPU-accelerated rendering via
  `gpui` + `gpui-component`, native Wayland/X11/Windows/macOS integration,
  and a custom frameless title bar with responsive density
* **NTT DATA-inspired design system** — two curated color palettes:
  * **NTT DATA Deep Future (Dark)** — Black Pearl `#070F26`, NTT Future Blue
    `#0574BF`, Sky `#38BDF8`, and Amber `#FFC400`
  * **NTT DATA Crisp Architecture (Light)** — Ice White `#F3F6FB`, Pure White
    cards `#FFFFFF`, Deep Navy ink `#070F26`, Future Blue `#0574BF`, and Amber
    `#FFC400`
* **Three resizable workspace layouts** — switch seamlessly between
  **Pipeline** (3-pane split), **Dual** (editor + live output), and **Tabs**
  (focused single-pane view)
* **Input JSON editor** — custom pure-Rust syntax highlighting, code folding,
  indent guides, live JSON validity telemetry
  (`✓ 3 top-level keys: page, customer, orders`), and one-click pretty-printing
* **Liquid + HTML template editor** — syntax highlighting for Liquid tags,
  output delimiters, filters, strings, numbers, comments (`{% comment %}`),
  `{% raw %}` blocks, and inline HTML, with block code folding and snippet
  insertion
* **Output pane** — live rendered output with **TXT / CSV / JSON / XML**
  format selection, format-aware syntax highlighting & code folding (JSON/XML),
  customizable **pretty-print options** (indentation, JSON key sorting, XML
  empty-tag collapsing, CSV aligned table/CSV + delimiter detection, TXT
  blank-line cleanup), timing and size telemetry, format-aware Save defaults,
  one-click copy, plus inline error & format-warning banners
* **Import & export** — in-app `File ▸ Open…` / `Save…` file browser with
  `~/` expansion and overwrite confirmation, drag & drop onto the window,
  recent-files history, CLI arguments (`liquid-gui template.liquid data.json`),
  and bundled examples under `File ▸ Import Example`
* **Interactive Liquid Reference** — searchable language reference (tags,
  semantics, all 68 built-in filters, and CloudLiquid extra filters) with
  clickable chips that insert syntax directly into the template editor
* **Settings** — strict variables/filters, `{% liquid %}` support,
  parenthesized expressions, execution step limits, and custom `include`/`render`
  root folder
* **Extra data filters** — the CloudLiquid `DataFilters` set
  (`padleft`/`padright`, `secret`, `xml`, `json_no_brackets`, `datatype`,
  `create_object`/`create_list`, `add_to_list`, `coalesce`, culture-aware
  `format_date_time`, …), toggleable in Settings
* **Persistent sessions** — documents, file paths, recent files, layout,
  theme, zoom, and parser preferences are automatically saved to JSON and
  restored on restart

## Build & run

From a source checkout:

```shell
cargo run --release
```

or build once and run the binary directly:

```shell
cargo build --release
./target/release/liquid-gui [template.liquid] [input.json]
```

On Linux, building from source requires standard desktop development headers:
`pkg-config`, `libfontconfig1-dev`, `libfreetype6-dev`, `libxcb1-dev`,
`libxcb-xkb-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libwayland-dev`,
and `libvulkan-dev`.

## Install (Debian/Ubuntu package)

Build the `.deb`:

```shell
./packaging/build-deb.sh
```

then install it (needs sudo):

```shell
sudo dpkg -i dist/liquid-gui_1.0.0-1_arm64.deb
```

After installation:

* **application menu** — a *LiquidGUI* entry with its NTT DATA-inspired icon
  (Files → open with `%F`, so you can associate it with template/JSON files)
* **terminal** — run `liquid-gui [template.liquid] [input.json]`
* the binary lives in `/usr/lib/liquid-gui/` with a thin launcher at
  `/usr/bin/liquid-gui`

Requires Rust 1.88+ to build and Vulkan/Wayland or X11 (Linux), Direct3D
(Windows), or Metal (macOS) at runtime.

## GitHub releases

The [release workflow](.github/workflows/release.yml) tests and builds native
ARM64 packages for Windows (`.exe`, not an installer, built on `windows-11-arm`)
and Linux (`.deb`, built on `ubuntu-22.04-arm`). It checks out Fluid-rs
alongside LiquidGUI at a pinned commit;
update that workflow's `FLUID_RS_REF` when upgrading the engine dependency.

### Private Fluid-rs dependency

Fluid-rs is private. The default `GITHUB_TOKEN` is scoped to LiquidGUI and
cannot check out a different private repository.

On Windows, the workflow fetches the pinned dependency with Windows OpenSSH.
It restricts both the temporary directory and the private key file to the
runner account, validates that OpenSSH accepts the key, and removes the key
after checkout. GitHub host keys are obtained over HTTPS from GitHub's metadata
API, and strict SSH host verification remains enabled. Linux uses
`actions/checkout`. The shared runner temporary directory is not modified.

Before running the workflow:

1. Generate a dedicated SSH key pair and add its public key under
   **Fluid-rs > Settings > Deploy keys**. Leave **Allow write access**
   unchecked so the key can only read Fluid-rs.
2. In **LiquidGUI > Settings > Secrets and variables > Actions**, create a
   repository secret named **`FLUID_RS_SSH_KEY`** containing the private key.
3. If the deploy key is revoked, replace the deploy key and secret before the
   next build. Never commit the private key to the repository.

The workflow fails with an explicit error if the secret is missing. A
`Repository not found` error during the Fluid-rs checkout means the credential
cannot access that repository (or the repository name is incorrect), not that
changing the Rust build target will fix authentication.

### Publishing

Before each release, update the version in `Cargo.toml`, refresh the root
package's lockfile entry, and run the same locked tests as CI:

```shell
cargo update --package liquid-gui --offline
cargo test --locked
```

Commit and push both `Cargo.toml` and `Cargo.lock` to the **LiquidGUI repository**
before pushing a matching tag (for example, for version `1.0.0`):

```shell
git tag liquidgui-v1.0.0
git push origin liquidgui-v1.0.0
```

Once both builds pass, the workflow creates a GitHub release with both packages
attached. The tag must match the package version. Use a new version/tag for
each release.

You can also use **Actions > LiquidGUI release > Run workflow** to test the
builds and download their artifacts without publishing a release (select a
branch rather than a release tag). The workflow must be on the default branch
for the manual trigger to appear.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| `Ctrl+N` | New template |
| `Ctrl+O` / `Ctrl+Shift+O` | Open template / input JSON |
| `Ctrl+S` / `Ctrl+Shift+S` | Save template / save template as… |
| `Ctrl+Enter` | Render now |
| `Ctrl+Space` | Format the JSON input |
| `Ctrl+Shift+C` | Copy rendered output |
| `Ctrl+1` / `Ctrl+2` / `Ctrl+3` | Focus Input JSON / Template / Output pane |
| `Ctrl+Shift+L` | Cycle workspace layout (Pipeline / Dual / Tabs) |
| `Ctrl+Shift+T` | Toggle NTT DATA Dark / Light theme |
| `Ctrl+,` | Open Engine & Parser Settings |
| `F1` | Open interactive Liquid Reference |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset |
| `Ctrl+Tab` | Next pane |
| `Ctrl+F` | Find / replace inside focused editor |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / redo in the focused editor |

## Layout

| Module | Role |
| --- | --- |
| `src/main.rs` | GPUI application bootstrap and frameless `TitleBar` window setup |
| `src/app.rs` | main workbench (`LiquidApp`), menus, 3 workspace layouts, status bar, settings dialog |
| `src/assets.rs` | `AppAssets` (`AssetSource`), two-layer NTT DATA Dynamic Loop SVG emblem, Lucide icons |
| `src/editor.rs` | `gpui-component` `EditorState` setup (line numbers, code folding, snippets, search) |
| `src/highlight.rs` | pure-Rust JSON / Liquid / HTML `InputHighlighter` and fold-range detector |
| `src/render.rs` | bridge to `fluid-rs`: JSON + template → output or staged diagnostic error |
| `src/file_dialog.rs` | in-app Open/Save file browser with `~/` expansion and overwrite confirmation |
| `src/help.rs` | searchable Liquid reference with clickable insert chips, shortcuts, and About card |
| `src/persistence.rs` | cross-platform JSON session persistence |
| `src/samples.rs` | welcome workspace and bundled importable examples |
| `src/theme.rs` | NTT DATA Deep Future (Dark) and Crisp Architecture (Light) palettes & `HighlightTheme` |
| `packaging/` | NTT DATA-inspired SVG/PNG icons, `.desktop` entry, launcher, and `build-deb.sh` |

## How the JSON maps to Liquid

Identical to `Fluid-rs`'s own test harness:

```json
{ "customer": { "name": "ada" }, "orders": [1, 2, 3] }
```

```liquid
Hello {{ customer.name | capitalize }}! You have {{ orders.size }} orders.
{{ data.orders.size }}          ← the whole document is also exposed as data
```

`{% include %}` / `{% render %}` resolve files relative to the template's own
folder (configurable in Settings).

## Tests

```shell
cargo test
```

covers the render bridge (welcome sample, JSON/parse error staging) and the
highlighter (source-text preservation, raw/comment block handling).
