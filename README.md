# HyprBind – Hyprland Keybind Viewer

[![Release](https://github.com/ry2x/HyprBind/actions/workflows/release.yml/badge.svg)](https://github.com/ry2x/HyprBind/releases) [![CI](https://github.com/ry2x/HyprBind/actions/workflows/ci.yml/badge.svg)](https://github.com/ry2x/HyprBind/actions/workflows/ci.yml)

![HyprBind logo](docs/images/logo_hyprbind_bg.png)

HyprBind lists the keybindings in your running Hyprland session. Search by key,
description, command or submap, then export the results as JSON or plain text.

![HyprBind showing keybindings, submaps and descriptions](docs/images/screenshot_hyprbind.png)

## Requirements

- Linux with a running Hyprland session and `hyprctl` in `PATH`. HyprBind reads
  `hyprctl -j binds` and checks the active submap with `hyprctl submap`.
- For the GUI, install `fontconfig` (provides `fc-match`) and a system font.
  Install fonts for the scripts you use, such as Noto Sans CJK for Japanese.
- Building from source requires stable Rust 1.95 or later and Cargo.

## Install or build

### Arch Linux (AUR)

Install either the prebuilt binary ([`hyprbind-bin`](https://aur.archlinux.org/packages/hyprbind-bin))
or the source package ([`hyprbind`](https://aur.archlinux.org/packages/hyprbind)):

```bash
paru -S hyprbind-bin   # Prebuilt binary
```

```bash
paru -S hyprbind       # Build from source
```

Or build the development package tracking `master` with [PKGBUILD/PKGBUILD](PKGBUILD/PKGBUILD):

```bash
(cd PKGBUILD && makepkg -si)
```

### GitHub Releases

Download the `hyprbind-v<version>-x86_64-linux.tar.gz` archive from
[GitHub Releases](https://github.com/ry2x/HyprBind/releases), extract it, and
install `hyprbind` into a directory on your `PATH`:

```bash
tar -xzf hyprbind-v0.2.0-x86_64-linux.tar.gz
install -Dm755 ./hyprbind-v0.2.0-x86_64-linux/hyprbind "$HOME/.local/bin/hyprbind"
```

The archive also includes the desktop entry, application icon, README, and
license notices.

### Build from source

```bash
git clone https://github.com/ry2x/HyprBind.git
cd HyprBind
cargo run --locked
```

Build a release binary with `cargo build --release --locked`. Run it with
`./target/release/HyprBind` or install it with `cargo install --path . --locked`.

The Arch package and GitHub Release binary are named `hyprbind`. The Cargo
binary is named `HyprBind`. The examples below use `hyprbind`. From a source
checkout, replace `hyprbind` with `cargo run --quiet --`.

## Inspect keybindings

- Press **/** to focus search. Use the gear button to choose search targets
  and visible columns independently. **Esc** closes Options.
- The Windows key icon represents **Super**. Search for `Super` to find these
  bindings. **Shift** shows an outlined arrow centered on a wide keycap.
  The **Up** arrow uses a standard-width keycap.
- Mouse clicks show the pressed button filled in and labeled **Left** or
  **Right**. An arrow beside the mouse inside the same keycap indicates the
  scroll direction.
- Choose **All submaps**, **Default** (global bindings) or a named submap.
  **Universal** bindings apply in every submap. Without named submaps, the
  filter and Submap column stay hidden.
- Press **F5** or click the reload button after changing bindings or switching
  submaps. In the unsorted All view, bindings active in the current submap
  appear first.
- Click a column heading to cycle through ascending, descending and unsorted
  order. Drag column borders to resize. Hover over an icon to see its key name.
- Use **Options → Export JSON** to save all loaded bindings in the
  `exports/` directory next to the config file.
- Enable **ZEN Mode** in Options to hide the toolbar. Press **Enter** to
  dismiss the notice and **Z** to leave ZEN mode.

  <details>
  <summary>👉 What Zen Mode Looks Like</summary>

  ![HyprBind in ZEN mode](docs/images/screenshot_hyprbind_zen.png)

  </details>

## Describe your bindings

In Hyprland 0.55+ Lua configurations, set the
[`description` bind flag](https://wiki.hypr.land/configuring/core/binds/flags/).
This is useful when `hyprctl` reports a Lua function or dispatcher ID in place
of the original command.

```lua
hl.bind("SUPER + Return", hl.dsp.exec_cmd("kitty"), { description = "Open terminal" })
hl.bind("SUPER + SHIFT + Q", hl.dsp.window.close(), { description = "Close active window" })
```

## Command line

```bash
hyprbind --help
hyprbind --json
hyprbind --json --submap default
hyprbind --dmenu
hyprbind --dmenu --submap resize | dmenu -l 20
```

Choose one output mode. Both accept `--submap NAME` and include universal
bindings when filtering.

- `--json` (`-j`) writes an object with an `entries` array. Each entry includes
  `modifiers`, `key`, `keycode`, `description`, `command`, `submap`,
  `submap_universal` and `flags`. An empty submap means Default.
  Keycode-only bindings appear as `code:28`, for example.
- `--dmenu` (`-d`) writes one line per binding, such as
  `[resize] Right : Widen window`. It uses the command when the description
  is empty. Selecting an entry in dmenu does not execute it.

## Preferences and fonts

HyprBind reads `$XDG_CONFIG_HOME/hyprbind/config.json`, falling back to
`~/.config/hyprbind/config.json`. Options are saved automatically. Omitted
fields use their defaults. A partial configuration is enough.

```json
{
  "theme": "Dark",
  "font": { "family": "JetBrains Mono" },
  "column_visibility": { "command": true, "submap": true },
  "search_options": { "command": false, "submap": true },
  "zen_mode": false
}
```

Set `font.family` to a family name or a font file path, then restart HyprBind.
The default is `sans-serif`. HyprBind uses up to five faces in fontconfig order,
including the selected face index for TTC collections. A direct file path uses
the first face followed by system fallbacks. If `fc-match` fails, HyprBind
tries common Linux font paths. The GUI icons work without a Nerd Font.
Symbols in your own descriptions still need a font that contains them.

## CSS themes

Create `hyprbind-theme.css` next to `config.json` with a separate CLI action.

```bash
hyprbind --write-default-css
# Replace an existing file
hyprbind --write-default-css --force
```

The [sample CSS](assets/hyprbind-theme.sample.css) lists the supported variables.
They override the selected light or dark theme. HyprBind checks for changes
once a second. **Options → Reload CSS** applies edits immediately.
Use one variable per line. `@import` is unsupported.
See the [Matugen template](https://github.com/ry2x/Ryprland-dot/blob/master/matugen/.config/matugen/templates/hyprbind-theme.css)
for an example.

## Technology and licenses

HyprBind uses Rust, eframe, egui, egui_extras, image, clap and serde.
The [application icon](assets/icons/hyprbind.png) and
[SVG icons](assets/icons/) are embedded. Fonts come from your system.

- HyprBind source code is licensed under [MIT](licenses/LICENSE-MIT).
- [Lucide](https://lucide.dev/) icons from `lucide-static` 0.562.0 use white
  strokes for theme tinting. See [ISC and MIT notices](licenses/LICENSE-LUCIDE)
  for Lucide and Feather contributors.
- The Super key uses [Tabler's Windows icon](https://tabler.io/icons/icon/brand-windows)
  with a white fill for theme tinting. See the [Tabler MIT license](licenses/LICENSE-TABLER).
