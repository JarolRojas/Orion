---
paths:
  - "src/**/*.rs"
  - "tests/**/*.rs"
  - "Cargo.toml"
---

# Rust Layer & Safety Rules

- **Max 210 physical lines** per `.rs` file (split modules before reaching 210; never compress code).
- **Zero panics in `src/`:** `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()` are forbidden in `src/` (allowed in `tests/` and `#[cfg(test)]`).
- **Layer boundaries:**
  - `src/core/` -> only `std` + pure crates (`serde`, `thiserror`, `chrono`). Never import `gtk4`, `gtk4-layer-shell`, `crate::services`, or `crate::ui`.
  - `src/services/` -> `crate::core`, `tokio`, `zbus`, `reqwest`, `async_channel`, `tracing`. Never import `gtk4`, `gtk4-layer-shell`, `crate::ui`, or other `crate::services` modules directly.
  - `src/ui/` -> `crate::core`, `gtk4`, `gtk4-layer-shell`, `async_channel`, `crate::ui::components`. Never import `crate::services` or run blocking I/O / subprocesses on the GTK thread.
  - `src/main.rs` -> sole wiring root connecting services and UI via `ShellEvent`/`ShellAction`.
- **Errors & subprocesses:** Emit typed `OperationalError` codes from services; log unexpected errors via `tracing::error!`; use argument arrays with `1–2s` timeouts (`tokio::time::timeout`) and sysfs/binary checks for CLI probes (`wpctl`, `nmcli`, `bluetoothctl`). Never run silent `sudo`. Secrets belong in system keyring only.
- **Tests:** Every `core/` and `services/` behavior needs real isolated tests in `tests/` (unique temp dir cleaned up on `Drop`, testing error paths, never touching `~/.config`/`~/.cache`). Never weaken passing tests.
