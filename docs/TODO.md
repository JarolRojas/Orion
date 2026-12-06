# Orion Deferred TODO

Active list of ideas, polish items, and dependencies intentionally deferred for later. Items are added when postponed and **deleted** as soon as they are implemented.

- **Switch floating minimize button (`hyprbars`) to Orion Dock:** Currently the yellow macOS minimize button on floating window titlebars sends windows to `special:hidden`; switch it to real Dock minimization once `src/ui/dock/` is built.
- **Wallpaper picker in `orion settings` (`Super+I`):** Allow users to browse and change their desktop wallpaper visually from Orion Settings.
- **Re-add `thiserror` & `src/core/errors.rs` (`OperationalError`):** Removed unused `thiserror` from `Cargo.toml` to keep builds warning-free; re-add when building hardware/network services that emit typed `OperationalError` codes.
- **Rotating error log (`~/.cache/orion/logs/error.log`, 2 MB / 3 files):** Implement `RotatingFileWriter` for internal `tracing` error logs.
- **SDDM Orion glassmorphism login theme:** Custom macOS-style SDDM theme (wallpaper, blur, Inter font, avatar) once Orion's visual identity is finalized.
- **Monitor scale & DPI settings in `orion settings` (`Super+I`):** Live-preview monitor scale selector (100%, 125%, 150%) with clean XWayland/Electron DPI sync.
- **Light mode CSS tokens (`tokens.css` dynamic generation):** Generate Dark/Light `~/.cache/orion/tokens.css` dynamically from `settings.json`.
- **GTK4 `--windowed` CLI args:** Switch `application.run()` in `src/ui/mod.rs` to `application.run_with_args::<&str>(&[])` so GTK4 ignores Orion's `--windowed` flag cleanly in preview mode.
- **AUR `PKGBUILD`:** Add Arch Linux `PKGBUILD` once core surfaces are ready for public release.
