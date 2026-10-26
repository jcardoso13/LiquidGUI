# LiquidGUI

A desktop workbench for the **Liquid template language**, powered by
[`LiquidRust`](../LiquidRust) — the Rust port of [Fluid](https://github.com/sebastienros/fluid)
(the .NET Liquid implementation).

Three fixed panes, one live pipeline:

```
┌──────────────────────────────────────────────────────────────┐
│  File   Edit   View   Help                                   │
├──────────────────────────────────────────────────────────────┤
│  [ {}  Input JSON ]  [ {{ }}  Template ]  [ ▶  Output ]      │
├──────────────────────────────────────────────────────────────┤
│                                                              │
│     JSON data model   →   Liquid template   →   output       │
│                                                              │
├──────────────────────────────────────────────────────────────┤
│  ✓ rendered in 0.12 ms · 433 characters        Ln 12, Col 4  │
└──────────────────────────────────────────────────────────────┘
```

The output pane re-renders **as you type** (debounced), using the LiquidRust
engine exactly like the parity harness does: every top-level key of the JSON
input becomes a variable, and the whole document is available as `data`.

## Features

* **Material 3 interface** — baseline light and dark color schemes, tonal
  surfaces, pill-shaped actions, navigation tabs, switches and a responsive
  three-step workspace
* **Input JSON editor** — syntax-highlighted JSON, live validity summary
  (`✓ 3 top-level keys: page, customer, orders`), one-click formatting
* **Template editor** — syntax highlighting for Liquid tags, outputs, filters,
  strings, numbers, comments (`{% comment %}`) and inline HTML
* **Output pane** — the rendered result with plain highlighting, copy and
  save; on errors a clear error card shows the failing stage
  (invalid JSON / template parse error / render error) plus the engine message
* **Import files** — `File ▸ Open…` dialogs, drag & drop onto the window,
  recent-files list, CLI arguments (`liquid-gui template.liquid data.json`),
  and bundled examples under `File ▸ Import Example`
* **Menus like normal software** — File / Edit / View / Help with shortcut
  labels, zoom, dark & light themes, word wrap, auto-render toggle
* **Help** — a Liquid language reference (tags, semantics, all 68 supported
  filters), keyboard shortcuts and an About box
* **Settings** — strict variables/filters, `{% liquid %}` support,
  parenthesized expressions, execution step limits and the `include`/`render`
  root folder
* **Extra data filters** — the CloudLiquid `DataFilters` set
  (`padleft`/`padright`, `secret`, `xml`, `json_no_brackets`, `datatype`,
  `create_object`/`create_list`, `add_to_list`, `coalesce`, culture-aware
  `format_date_time`, …), toggleable in Settings
* **Sessions** — documents, paths, recent files and preferences are restored
  on restart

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

## Install (Debian/Ubuntu package)

Build the `.deb`:

```shell
./packaging/build-deb.sh
```

then install it (needs sudo):

```shell
sudo dpkg -i dist/liquid-gui_0.3.0-1_arm64.deb
```

After installation:

* **application menu** — an *LiquidGUI* entry with its icon (Files → open
  with `%F`, so you can also associate it with template/JSON files)
* **terminal** — run `liquid-gui [template.liquid] [input.json]`
* the real binary lives in `/usr/lib/liquid-gui/`; `/usr/bin/liquid-gui` is a
  small launcher that falls back to Mesa software rendering under WSL
  (opt out with `LIQUIDGUI_NATIVE_GL=1`)

Requires Rust 1.80+ to build and a working OpenGL context at runtime.
On WSL/WSLg, LiquidGUI automatically selects X11 and Mesa's llvmpipe software
renderer before creating the window, avoiding broken virtualized EGL drivers.
Set `LIQUIDGUI_NATIVE_GL=1` to opt out and use the native graphics environment.

## GitHub releases

The [release workflow](.github/workflows/release.yml) tests and builds native
ARM64 packages for Windows (`.exe`, not an installer, built on `windows-11-arm`)
and Linux (`.deb`, built on `ubuntu-22.04-arm`). It checks out LiquidRust
alongside LiquidGUI at a pinned commit;
update that workflow's `LIQUIDRUST_REF` when upgrading the engine dependency.

### Private LiquidRust dependency

LiquidRust is private. The default `GITHUB_TOKEN` is scoped to LiquidGUI and
cannot check out a different private repository.

On Windows, the workflow fetches the pinned dependency with Windows OpenSSH.
It restricts both the temporary directory and the private key file to the
runner account, validates that OpenSSH accepts the key, and removes the key
after checkout. GitHub host keys are obtained over HTTPS from GitHub's metadata
API, and strict SSH host verification remains enabled. Linux uses
`actions/checkout`. The shared runner temporary directory is not modified.

Before running the workflow:

1. Generate a dedicated SSH key pair and add its public key under
   **LiquidRust > Settings > Deploy keys**. Leave **Allow write access**
   unchecked so the key can only read LiquidRust.
2. In **LiquidGUI > Settings > Secrets and variables > Actions**, create a
   repository secret named **`LIQUIDRUST_SSH_KEY`** containing the private key.
3. If the deploy key is revoked, replace the deploy key and secret before the
   next build. Never commit the private key to the repository.

The workflow fails with an explicit error if the secret is missing. A
`Repository not found` error during the LiquidRust checkout means the credential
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
before pushing a matching tag (for example, for version `0.3.4`):

```shell
git tag liquidgui-v0.3.4
git push origin liquidgui-v0.3.4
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
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset |
| `Ctrl+Tab` | Next tab |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo in the focused editor |

## Layout

| Module | Role |
| --- | --- |
| `src/main.rs` | entry point and native window setup |
| `src/app.rs` | the application: menus, tabs, status bar, windows, persistence |
| `src/editor.rs` | the code-editor widget (scrolling, cursor tracking, snippets) |
| `src/highlight.rs` | JSON / Liquid / HTML syntax highlighting for the editors |
| `src/render.rs` | the bridge to `liquid-rust`: JSON + template → output or error |
| `src/file_dialog.rs` | the in-app Open/Save file browser |
| `src/help.rs` | reference, shortcuts and About content |
| `src/samples.rs` | the welcome screen and importable examples |
| `src/theme.rs` | palette (dark & light), egui visuals, font scaling |
| `packaging/` | icon, `.desktop` entry, launcher and `build-deb.sh` |

## How the JSON maps to Liquid

Identical to `LiquidRust`'s own test harness:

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
