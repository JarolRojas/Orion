# Orion Roadmap

Flexible capability tracker. Milestones do not enforce a rigid order; features can be built in whatever order fits best, while keeping `install.sh` and bilingual (`en`/`es`) UI strings in sync continuously.

## Foundation, Rules & Multi-Agent Pipeline
- [x] Clean Git repository setup (`.gitignore`, `.claudeignore`)
- [x] 3-tier AI architecture (`GEMINI.md`, `CLAUDE.md`, `.agents/rules/`, conditional `.claude/rules/`)
- [x] Antigravity on-demand skills (`plan-and-delegate`, `claude`, `new-service`, `new-ui-surface`, `arch-verify-and-merge`)
- [x] 0-token gates & 3-attempt `Kimi -> Claude` coder router (`tools/check-lines.sh`, `tools/check-gates.sh`, `tools/run-coder.sh`)
- [x] Two-file immutable AI traceability & living docs (`docs/DEVLOG.md`, `docs/ai-trace.md`, `ROADMAP.md`, `CHANGELOG.md`, `architecture.md`, `plans/`)
- [x] Installer & bilingual (`en` default / `es`) project rules (`.agents/rules/installer.md`)

## Living Installer & Distribution (Continuous)
- [x] Beginner-proof idempotent `install.sh` v1 (blank Arch ready, `pacman -S --needed`, language picker `en`/`es`, swappable `ghostty` default terminal, `--update`, `--uninstall`, safe `~/.config/hypr` backup & restore) — *updated continuously*
- [ ] Arch `PKGBUILD` (AUR-ready for native `yay` / `pacman` installation and updates)

## Core Runtime, IPC, i18n & Hyprland Base
- [x] Rust crate scaffold (`Cargo.toml`, `src/main.rs`, `src/lib.rs`, `core/`, `services/`, `ui/`)
- [x] Bilingual i18n catalog (`src/core/i18n.rs`: English default + Spanish)
- [x] Single binary daemon + Unix socket IPC (`orion ping`, `toast`, `window-menu`, `toggle`, `launcher`, `settings`, `reload-css`, `quit`)
- [x] JSON settings (`~/.config/orion/settings.json`) *(rotating error log pending)*
- [x] Neutral glassmorphism CSS tokens (`assets/styles/tokens.css`, Dark) + hot-reload *(Light mode pending)*
- [x] Native Lua Hyprland config (`hypr/hyprland.lua`, `orion_vars.lua`, `orion_snap.lua`, `hyprpaper.conf`, `hyprlock.conf`, floating-first + snapping + `Alt+Tab`/`Alt+Shift+Tab` z-order raise, verified for Hyprland 0.57.2 Lua) + minimalist default wallpaper (`assets/wallpapers/orion-default.jpg`)
- [x] Three-zone floating titlebar (`plugins/orion-bars/`) & dynamic bilingual `WindowMenuPopup` (`Super+.` / `···`, side submenus, click-outside & move/resize auto-dismiss)
- [x] Native Hyprland 0.57.2 C++ GPU-scaled live Window Exposé plugin (`plugins/orion-expose/`, `Super+Tab` current desktop + `Super+Shift+Tab` all desktops, `Windows`/`Hidden` tabs, floating app icons, corner `×` close button, zero app resizing, full input isolation, `hypr/orion_expose.lua` fallback)

## Minimalist Top Bar (`ui/bar/`)
- [ ] Transparent slim `gtk4-layer-shell` top bar (`32px`, `Layer::Top`, `--windowed` fallback)
- [ ] Hyprland IPC service (active window title on left) + interactive localized date/time center trigger
- [ ] Independent right-side multi-state `-symbolic` icons (capture, Caffeine, DND, mic, 5-step audio, Bluetooth, Wi-Fi/Ethernet, battery, notifications)

## Independent Icon Popovers & Interactive Center
- [ ] Dedicated per-icon popovers (audio slider/outputs, Wi-Fi networks, Bluetooth devices, battery/power, notification drawer, Caffeine/DND controls)
- [ ] Interactive center dynamic island (`Layer::Overlay`): quick toggles, MPRIS media player, timers, system monitor (`/proc`, GPU graceful degradation)

## Eva Avatar & AI Assistant
- [ ] Modular Cairo avatar (`src/ui/components/eva/`: engine + animation states)
- [ ] AI service (Ollama / cloud providers via system keyring, explicit `pkexec` confirmation cards)

## Additional Desktop Surfaces & Deep Personalization
- [x] Unified OSD / Toast overlay (`Layer::Overlay`, coalescing, workspace switch toast `Desktop N` / `Escritorio N`)
- [ ] App launcher (`orion launcher`)
- [ ] Deep personalization window (`orion settings`) with live preview
- [ ] macOS-style bottom dock / minimized windows (`ui/dock/`)
