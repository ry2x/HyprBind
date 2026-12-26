# HyprBind Agent Guidelines

Single source of truth for AI agents and contributors working on HyprBind.

## 1. Project Scope

HyprBind is a fast, minimal Linux GUI application for inspecting Hyprland keybindings.

- **Primary goal**: Accurately parse, model, filter, and display Hyprland keybindings.
- **Target environment**: Linux + Hyprland (`hyprctl` available in `PATH`).
- **Non-goals**: General-purpose Hyprland config editing, sprawling theming engines, or cross-platform abstractions.

If a proposed change does not directly improve keybind inspection, reject or defer it.

## 2. Technology & Toolchain Constraints

- **Language**: Rust (2024 edition), **stable channel only** (no nightly features or unstable flags).
- **Toolchain** (`rust-toolchain.toml`): `rustfmt`, `clippy`, `rust-analysis`, `rust-docs`, `rust-src`.
- **Core dependencies**:
  - GUI: `eframe` / `egui` / `egui_extras`
  - CLI: `clap`
  - Serialization: `serde`, `serde_json`
  - Images: `image`
- **No async runtimes** (no `tokio`, `async-std`, etc.) and **no alternative UI frameworks** without explicit justification.
- **Lints** (`Cargo.toml`):
  - `unsafe_code = "forbid"`
  - `missing_debug_implementations = "warn"`
  - `clippy::pedantic`, `clippy::nursery`, `clippy::unwrap_used`, `clippy::float_cmp` = `"warn"`

### Verification Commands

Run after code changes (matching `.github/workflows/ci.yml`):

```bash
cargo fmt --all -- --check
cargo clippy -- -D clippy::correctness
cargo test --all
```

Fix clippy warnings rather than silencing them unless there is a documented reason.

## 3. Architecture & Responsibility Boundaries

```text
src/
  main.rs                 # Entry point & eframe bootstrap only. No domain logic.
  cli.rs                  # CLI argument definitions (clap) & CLI output dispatch.

  app/                    # Application orchestration & runtime state
    mod.rs                # KeybindsApp (eframe::App) — coordinates state, IO, and UI
    state.rs              # AppState, AppFlags
    sorting.rs            # Pure filtering & sorting helpers

  config/                 # Persistent user preferences only
    mod.rs
    user.rs               # UserConfig (serde, forward-compatible defaults)
    paths.rs              # XDG path resolution (config, CSS, exports)

  hyprland/               # Hyprland integration
    mod.rs
    source.rs             # IO boundary: external command execution (hyprctl)
    parser.rs             # Pure parsing: raw output -> domain models
    models.rs             # Plain domain structs/enums (no UI or IO dependencies)

  ui/                     # Presentation only (egui)
    mod.rs
    header.rs             # Header, search bar, stats bar
    table.rs              # Keybindings table & keycap rendering
    options.rs            # Options window UI
    zen.rs                # Zen mode modal & shortcut helpers
    types.rs              # UI-only state types (Theme, ColumnVisibility, Sort*)
    styling/
      mod.rs              # Embedded runtime assets & styling exports
      css.rs              # Minimal CSS variable theme loader
      fonts.rs            # Font setup
      icons.rs            # Key/UI icon mapping

  tests/                  # Unit & boundary tests

assets/                   # Runtime assets only (embedded/installed with the app)
  icons/                  # App icon & UI/keycap icons
  hyprbind-theme.sample.css # Embedded default CSS for --write-default-css

licenses/                 # HyprBind, Lucide and Tabler license notices
PKGBUILD/
  PKGBUILD                # Development (-git) PKGBUILD for Arch Linux
  hyprbind.desktop        # Desktop entry for Arch Linux packaging
  prepare.sh              # Helper script to update and push AUR submodules

docs/
  images/                 # README screenshots & documentation graphics (excluded from crate)
```

### Mandatory Layer Rules

- **Dependency direction**: `hyprland/` must NOT depend on `ui/` or `config/`. `ui/` must NOT invoke external commands, parse `hyprctl` output, or perform config/export file IO directly.
- **`hyprland/source.rs`**: `std::process::Command` for `hyprctl` lives here; return raw output/errors without parsing.
- **`hyprland/parser.rs`**: Pure and deterministic. Must be unit-testable with string literals / fixtures only.
- **`hyprland/models.rs`**: Domain data only. No UI styling or icon dependencies.
- **`config/`**: Persistent user preferences only (no transient UI state or parsed keybinds). Always preserve forward/backward compatibility with `#[serde(default)]`.
- **`app/`**: Orchestrates config persistence, data loading, caching, and UI dispatch. Avoid per-frame allocations/IO where state has not changed.
- **`ui/`**: Renders state and returns user actions/events; does not own persistence.

## 4. Rust & Dependency Usage Rules

- Never guess crate API behavior; treat `docs.rs` and the crate's public implementation as the specification.
- Avoid `.unwrap()` / `.expect()` in production paths; propagate errors with `Result` or degrade gracefully with `Option`/fallback.
- Keep `unsafe` forbidden (`unsafe_code = "forbid"`).

## 5. Testing Strategy (Boundary-Focused)

Focus tests on high-leverage boundaries instead of fragile UI tests:

1. **Parser (`hyprland/parser.rs`)**: Highest priority. Pure unit tests covering real `hyprctl` outputs, edge cases, and malformed inputs.
2. **Config (`config/user.rs`)**: Roundtrip serialization (`Default -> Save -> Load`) and partial JSON deserialization to guarantee schema compatibility.
3. **Pure logic (`app/sorting.rs`, domain helpers)**: Deterministic unit tests.
4. **IO (`hyprland/source.rs`)**: Minimal error-handling checks only; avoid heavy OS/process mocking.
5. **UI (`ui/`)**: Do not write egui widget/layout tests.

## 6. Assets & Packaging Rules

- **Supported package formats**: Arch Linux (`PKGBUILD`) and Cargo (`crates.io`) only. Do not add other packaging formats unless requested.
- **Asset separation**:
  - `assets/` contains **runtime assets only** (optimized for size).
  - `docs/images/` contains documentation/README images and is excluded via `Cargo.toml` (`exclude`).
- **Release consistency**:
  - `PKGBUILD/PKGBUILD` and AUR `PKGBUILD` submodules (`pkgver`, `depends`, `license`, `install` paths) must stay synchronized with `Cargo.toml`, `assets/` and `licenses/`.
  - All bundled third-party assets must have accurate license files and metadata in `Cargo.toml` and `PKGBUILD`.
  - Verify packaging cleanliness with `cargo package --list`.

## 7. Decision Heuristics

- Prefer **simplicity over flexibility**.
- Prefer **explicit data flow over premature abstraction**.
- Prefer **fewer features done well over broad scope**.
- Do not add config options merely to avoid making a design decision.
