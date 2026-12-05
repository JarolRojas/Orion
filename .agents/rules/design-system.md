---
trigger: always_on
---

# Design System & UI Rules

## 1. Visual Direction
- **Minimalist macOS-inspired neutral glassmorphism** tailored for Hyprland, supporting **Dark** (default) and **Light** modes synced with system preference and user overrides.
- **Clean, calm hierarchy:** Avoid heavy boxes, noisy borders, or clutter. Rely on translucent depth, crisp typography, generous breathing room, and subtle hover/active transitions (`160ms–180ms ease`).

## 2. Tokenized CSS (`tokens.css`)
- All color definitions live exclusively in `assets/styles/tokens.css` (and generated dynamically from `~/.config/orion/settings.json` into `~/.cache/orion/tokens.css` via GTK4 `@define-color @orion_*` tokens).
- **Zero literal colors (`#hex`, `rgb(...)`, `rgba(...)`) in component stylesheets** (`bar.css`, `island.css`, `components.css`, etc.) — use semantic tokens (`@orion_bg`, `@orion_surface`, `@orion_surface_elevated`, `@orion_border`, `@orion_text_primary`, `@orion_text_secondary`, `@orion_text_muted`, `@orion_accent`, `@orion_accent_soft`, `@orion_success`, `@orion_warning`, `@orion_danger`) or `alpha(@orion_*, ...)` only.
- Support instant CSS hot-reload (`orion reload-css`) without restarting the shell.

## 3. Two-Level Personalization
- **Quick Controls:** Daily toggles (Dark/Light, Wi-Fi, Bluetooth, Night Light, DND, Caffeine, volume, brightness) in bar popovers / dynamic island.
- **Deep Personalization (`orion settings`):** Live-preview window updating `~/.config/orion/settings.json`, regenerating `tokens.css` + `~/.config/orion/hypr_vars.lua`, and calling hot-reload without editing component CSS files.

## 4. Top Bar & Independent Tray Philosophy
- **Slim transparent top bar (`32px`)** with no opaque background strip or bottom border:
  - **Left:** Active window title only (no workspace numbers), ellipsized with full tooltip.
  - **Center:** Clean localized date & time trigger (`en` default / `es`), extensible for interactive modes (music, timers, Dynamic Island).
  - **Right:** **Independent multi-state icons** (screen capture, Caffeine, DND, microphone, 5-step audio `[muted, 25%, 50%, 75%, 100%]`, Bluetooth, Wi-Fi signal levels/Ethernet, 5-step battery + charging, notifications). Each icon owns its own independent action/popover rather than a single GNOME-style merged menu.

## 5. Typography, Icons & Stability
- **Font family:** `"Inter", sans-serif` (from `inter-font`) across the entire Orion UI.
- **No layout jitter:** Live-updating numeric values (clock, timers, CPU/RAM/network) must use `font-variant-numeric: tabular-nums` and stable layouts so widgets never jump horizontally.
- **Zero emojis anywhere:** Never use emoji characters in UI text, CSS, logs, or docs. Use crisp native `-symbolic` icons only (never raw stroked SVGs that GTK symbolic renderer fills solidly).

## 6. Geometry, Spacing & Overlays
- **Spacing scale:** Multiples of `4px` (`4px`, `8px`, `12px`, `16px`, `20px`).
- **Corner radius scale:**
  - Floating windows / island / launcher / popovers: `18px`
  - Inner cards: `12px`
  - Buttons / inputs / controls: `10px`
  - Pills / badges / sliders / tray buttons: `999px`
- **Unified OSD & Toasts:** Volume, brightness, and transient operational feedback share one `Layer::Overlay` OSD surface with event coalescing and automatic dismissal.
- **Compositor blur:** Apply Hyprland Kawase blur (`hl.layer_rule`) only to floating overlay surfaces (`orion-island`, `orion-launcher`, `orion-osd`, `orion-notifications`, popovers), not to the transparent top bar.
