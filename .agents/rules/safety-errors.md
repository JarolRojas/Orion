---
trigger: always_on
---

# Safety, Security & Error Handling

## 1. Zero Panics in Production
- **Forbidden in `src/`:** `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()`.
- Handle all fallible operations explicitly with `Result`, `Option`, `?`, `match`, or safe fallbacks.
- `.unwrap()` / `.expect()` are permitted only inside `tests/` and `#[cfg(test)]` modules.

## 2. Operational Errors vs. Programming Errors
- **Operational errors (expected runtime issues):** Define typed enum codes in `src/core/errors.rs` (`OperationalError` — e.g., daemon unreachable, missing tool, missing API key, corrupt settings recovered, unreachable Ollama/HTTP endpoint). Services emit codes over `async-channel`; `src/ui/` maps them via `core/i18n` to friendly, clear localized messages (`en` default / `es`) without technical jargon.
- **Programming / unexpected errors (internal logs):** Never expose raw errors, stack traces, or internal paths in the UI, and never leave silent empty error blocks. Log via `tracing::error!` / `tracing::warn!` into `~/.cache/orion/logs/error.log` with automatic rotation at **2 MB** (max 3 rotated files).

## 3. Secrets & Credentials
- API keys, tokens, and credentials (AI cloud providers, etc.) must **never** be stored in `settings.json`, environment dumps inside the repo, logs, or Git.
- Store and retrieve user secrets strictly via the system keyring (`Secret Service` / `libsecret`).

## 4. Safe Subprocesses & Privilege Escalation
- Always invoke external commands with explicit program + argument arrays (`tokio::process::Command::new(...)`), never raw interpolated shell strings.
- Wrap all external command queries (`wpctl`, `nmcli`, `bluetoothctl`, `playerctl`, etc.) with short explicit timeouts (e.g., `1–2s`) and sysfs/binary pre-checks so missing devices/daemons never hang `tokio` tasks.
- **Never** run `sudo` silently or autonomously. Any privileged action requested by the user/AI assistant must present a clean localized confirmation card (`en` / `es`) first and execute via `pkexec` only after explicit approval.

## 5. Graceful Hardware & Environment Degradation
- Desktop and VM systems may lack batteries (`/sys/class/power_supply/BAT*`), Bluetooth controllers (`/sys/class/bluetooth`), laptop backlight (`brightnessctl`), or NVIDIA/AMD sensors.
- Missing hardware or optional CLI tools must cleanly hide/disable the affected widget or show an actionable card—never crash, freeze, or spam logs.
