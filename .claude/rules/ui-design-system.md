---
paths:
  - "src/ui/**/*.rs"
  - "assets/styles/**/*.css"
---

# UI & Design System Rules

- **GTK4 Thread Affinity:** All widget operations run on GLib main thread (`glib::MainContext::spawn_local`); send user actions back via `async_channel::Sender<ShellAction>`.
- **Minimalist macOS Aesthetic:** Clean translucent neutral glassmorphism supporting Dark (default) and Light modes; top bar (`32px`) stays transparent with active window title on the left, clean date/time in the center, and independent multi-state right-side icons (each with its own popover).
- **Tokenized CSS Only:** Define colors solely in `assets/styles/tokens.css` (`@define-color @orion_*`). Component stylesheets (`bar.css`, `island.css`, `components.css`, etc.) must contain **zero** `#hex`, `rgb()`, or `rgba()` literals; use `@orion_*` or `alpha(@orion_*, ...)` only. Keep one `.css` file per surface/component.
- **Typography & Icons:** Font `"Inter", sans-serif`; apply `.orion-numeric` (`font-variant-numeric: tabular-nums`) on live-updating numbers. Zero emojis anywhere. Use crisp native `-symbolic` icons only.
- **Scale & Language:** Spacing in multiples of `4px`; radii `18px` (windows/island/popovers), `12px` (cards), `10px` (controls), `999px` (pills/tray buttons). All user-visible strings must provide both **English (`en`, default)** and **Spanish (`es`)** translations via `core::i18n` without technical jargon.
