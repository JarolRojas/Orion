# Plan 013 — Rust Crate Scaffold, Core Domain, Bilingual i18n & Pure Parsers

## Goal
Create Orion's Rust crate (`Cargo.toml`, `src/lib.rs`, `src/core/`) with bilingual `en`/`es` i18n (including workspace toast labels like `"Desktop 4"` / `"Escritorio 4"`), JSON settings with corrupt-file recovery, typed `ShellEvent`/`IpcCommand` contracts, pure Hyprland workspace event parser, and isolated unit tests.

## Exact Files
- `Cargo.toml` — create `orion` crate (edition `2021`); deps: `serde` (`derive`), `serde_json`, `thiserror = "2"`, `async-channel = "2"`, `tokio` (`rt-multi-thread,macros,net,io-util,time,sync`), `tracing = "0.1"`, `tracing-subscriber = "0.3"`, `gtk4 = { version = "0.10", features = ["v4_12"] }`, `gtk4-layer-shell = "0.9"`.
- `src/lib.rs` — expose `pub mod core;`.
- `src/core/mod.rs` — re-export `events`, `hyprland`, `i18n`, `ipc`, `settings`.
- `src/core/i18n.rs` — `Language` (`En` default, `Es`), `I18nKey` (`DaemonUnreachable`, `SettingsRecovered`, `CssReloaded`), `tr(Language, I18nKey) -> &'static str`, `workspace_toast_label(Language, &str) -> String`.
- `src/core/settings.rs` — `ThemeMode` (`Dark` default, `Light`), `Settings` (`language`, `theme`, `terminal`, `kb_layout`), `load_from_path(&Path) -> (Settings, bool)` (second bool = recovered from corrupt JSON), `save_to_path(&Path, &Settings) -> std::io::Result<()>`, `default_config_path() -> Option<PathBuf>`.
- `src/core/events.rs` — `ToastMessage { title: String, icon: Option<String>, duration_ms: u64 }`, `ShellEvent` (`Toast(ToastMessage)`, `ReloadCss`, `Quit`), `ShellAction` (`Noop`).
- `src/core/ipc.rs` — `IpcCommand` (`Ping`, `Toggle`, `Launcher`, `Settings`, `ReloadCss`, `Quit`, `Toast { message: String, icon: Option<String>, duration_ms: Option<u64> }`), `IpcResponse` (`Ok { message: Option<String> }`, `Err { message: String }`), JSON encode/decode helpers, `default_socket_path() -> PathBuf`.
- `src/core/hyprland.rs` — pure `parse_workspace_event(line: &str) -> Option<String>` supporting `workspace>>4` and `workspacev2>>4,4` (returns `None` for non-workspace, empty, or `special:` lines).
- `tests/core_tests.rs` — isolated tests (unique temp dir cleaned on `Drop`) covering i18n `en`/`es`, settings load/save/corrupt-recovery, IPC roundtrip + malformed input, and Hyprland event fixtures.

## Constraints
- Max 210 physical lines per `.rs` file; zero `.unwrap()`/`.expect()`/`panic!()` in `src/`.
- `src/core/` must NEVER import `gtk4`, `gtk4-layer-shell`, `tokio`, `services`, or `ui`.
- Zero emojis; both `en` (default) and `es` translations for every user-visible string.
- Follow `CLAUDE.md` finish protocol: `cargo fmt`, `./tools/check-gates.sh`, commit `feat(core): scaffold Rust crate, bilingual i18n, settings, IPC, and Hyprland parser`, never push.
