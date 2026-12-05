---
trigger: always_on
---

# Testing & Quality Gates

## 1. Scope
- Every new or changed behavior in `src/core/` and `src/services/` must ship with real unit or integration tests in `tests/` as part of the same task.
- GTK4 / `gtk4-layer-shell` widgets in `src/ui/` are not unit-tested; all non-UI logic (math, formatting, parsing, icon resolution, state transitions, CSS token generation) lives in `src/core/` and is tested there.
- Keep all `.rs` files within the 210-line limit; place tests in `tests/<feature>.rs` rather than bloating source files.

## 2. Real & Isolated Tests Only
- Tests must exercise real behavior: real JSON files read/written in unique temp dirs, real Unix sockets in temp paths, real parsing of captured `/proc`, `wpctl`, `nmcli`, `bluetoothctl`, or `hyprctl` fixtures.
- **Forbidden:**
  - Trivial assertions that cannot fail (`assert!(true)`), zero-assertion tests, or fake stubs that always pass.
  - Permanent `#[ignore]` attributes or swallowing assertion failures.
- **Isolation:** Temp directories must be unique per test and cleaned up afterward (`Drop`). Tests must **never** touch `~/.config/orion`, `~/.cache/orion`, `~/.local/share/orion`, the real system keyring, or the internet.
- Every declared error path (corrupt JSON, missing socket/file, malformed IPC, invalid numeric input) must have at least one test.

## 3. Immutability of Passing Tests
- If a new change breaks an existing passing test, fix the **source code**.
- Never delete, skip, weaken, or rewrite expectations of an existing passing test to make new code pass unless the user explicitly changed the requirement.

## 4. Definition of Done
A coding task is complete only when:
1. `./tools/check-gates.sh` exits 0 (line limit ≤ 210, zero panics in `src/`, layer boundary check, no literal colors in component CSS, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`).
2. `agy` audits `git log -1 --stat` / `git diff` and updates `docs/` (`DEVLOG.md`, `CHANGELOG.md`, `ROADMAP.md`, `architecture.md`).
3. Runtime visual/Hyprland changes are validated by the user on Arch + Hyprland before merging the task branch into `main`.
