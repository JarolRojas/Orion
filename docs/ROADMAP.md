# Orion Roadmap

High-level development milestones and progress tracker.

## Phase 0 — Foundation, Rules & Multi-Agent Pipeline
- [x] Clean Git repository setup (`.gitignore`, `.claudeignore`)
- [x] 3-tier AI architecture (`GEMINI.md`, `CLAUDE.md`, `.agents/rules/`, conditional `.claude/rules/`)
- [x] Antigravity on-demand skills (`plan-and-delegate`, `claude`, `new-service`, `new-ui-surface`, `arch-verify-and-merge`)
- [x] 0-token gates & 3-attempt `Kimi -> Claude` coder router (`tools/check-lines.sh`, `tools/check-gates.sh`, `tools/run-coder.sh`)
- [x] Two-file immutable AI traceability & living docs (`docs/DEVLOG.md`, `docs/ai-trace.md`, `ROADMAP.md`, `CHANGELOG.md`, `architecture.md`, `plans/`)

## Phase 1 — Core Runtime, IPC & Hyprland Base
- [ ] Rust crate scaffold (`Cargo.toml`, `src/main.rs`, `src/lib.rs`, `core/`, `services/`, `ui/`)
- [ ] Single binary daemon + Unix socket IPC (`orion ping`, `toggle`, `launcher`, `settings`, `reload-css`, `quit`)
- [ ] JSON settings (`~/.config/orion/settings.json`) and rotating error log (`~/.cache/orion/logs/error.log`)
- [ ] Neutral glassmorphism CSS tokens (`assets/styles/tokens.css`, Dark/Light) + hot-reload
- [ ] Native Lua Hyprland config (`hypr/hyprland.lua`, `orion_vars.lua`, floating-first + snapping + Alt+Tab) + default wallpaper

## Phase 2 — Minimalist Top Bar (`ui/bar/`)
- [ ] Transparent slim `gtk4-layer-shell` top bar (`32px`, `Layer::Top`, `--windowed` fallback)
- [ ] Hyprland IPC service (active window title on left) + interactive Spanish date/time center trigger
- [ ] Independent right-side multi-state `-symbolic` icons (capture, Caffeine, DND, mic, 5-step audio, Bluetooth, Wi-Fi/Ethernet, battery, notifications)

## Phase 3 — Independent Icon Popovers & Interactive Center
- [ ] Dedicated per-icon popovers (audio slider/outputs, Wi-Fi networks, Bluetooth devices, battery/power, notification drawer, Caffeine/DND controls)
- [ ] Interactive center dynamic island (`Layer::Overlay`): quick toggles, MPRIS media player, timers, system monitor (`/proc`, GPU graceful degradation)

## Phase 4 — Eva Avatar & AI Assistant
- [ ] Modular Cairo avatar (`src/ui/components/eva/`: engine + animation states)
- [ ] AI service (Ollama / cloud providers via system keyring, explicit `pkexec` confirmation cards)

## Phase 5 — Additional Desktop Surfaces & Deep Personalization
- [ ] Unified OSD / Toast overlay (`Layer::Overlay`, coalescing)
- [ ] App launcher (`orion launcher`)
- [ ] Deep personalization window (`orion settings`) with live preview
- [ ] macOS-style bottom dock / minimized windows (`ui/dock/`)

## Phase 6 — Packaging & Distribution
- [ ] Interactive `install.sh` (Arch dependencies, release build, `--update`, `--uninstall`, safe `hypr/` symlink)
- [ ] Arch `PKGBUILD` (AUR-ready for `yay -Syu` automatic updates)
