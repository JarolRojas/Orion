---
name: new-service
description: Blueprint for planning a new async Rust backend service in src/core/ + src/services/ with timeouts, graceful degradation, channel wiring, and isolated tests.
---

# New Backend Service Blueprint

Use this skill when designing a new hardware/system/network service (e.g., Hyprland IPC, MPRIS, Audio, Brightness, Notifications, AI, System Monitor) before writing a `docs/plans/NNN-*.md` file.

## Architecture Checklist
1. **Pure Domain & Parsers (`src/core/<feature>.rs`):**
   - Define plain `Send + Clone + PartialEq` state structs.
   - Put all stdout/JSON/sysfs parsing logic in pure functions (never spawn processes or touch GTK4 in `core/`).
2. **Channel Contract (`src/core/events.rs`):**
   - Add `<Feature>Updated(<State>)` to `ShellEvent` (service -> UI).
   - Add user actions to `ShellAction` (UI -> service) if interactive.
3. **Async Service (`src/services/<feature>.rs`):**
   - Run on `tokio`; poll only when push events (Unix socket / D-Bus signals) are unavailable.
   - Guard optional hardware via `/sys/...` or binary existence checks; wrap every `Command` in `tokio::time::timeout` (1–2s).
   - Deduplicate emissions (emit `ShellEvent` only when state changes).
   - Map expected failures to `OperationalError`; log unexpected failures with `tracing::warn!` / `tracing::error!`.
4. **Composition Root (`src/main.rs`):**
   - Spawn the service on `tokio` and route matching `ShellAction` variants.
5. **Isolated Tests (`tests/<feature>.rs`):**
   - Test captured real-world fixtures, missing devices/binaries, and corrupt/malformed inputs.
6. **Plan Target:** Split into two plans if total touches > 5 files (`core+tests` first, then `service+wiring`).
