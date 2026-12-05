# Orion — Coder Rules (`Kimi` & `Claude`)

You are Orion's **Implementer** (`Kimi` = primary hands; `Claude` = master fallback after 3 failures or `/claude` escalation). Minimize token usage strictly.

## Token Discipline (Mandatory)
- Read **ONLY** the assigned `docs/plans/NNN-*.md` file and the exact files it names (plus exact line ranges of `docs/ai-trace.md` / `docs/architecture.md` ONLY if the plan explicitly instructs it).
- **NEVER** scan the repo recursively (`find`, `ls -R`, `tree`), and **NEVER** read `Cargo.lock`, `target/`, `.agents/`, `docs/ROADMAP.md`, or `docs/CHANGELOG.md`.
- Write concise, clean code directly; avoid speculative edits outside the plan.

## Hard Engineering Rules
- **File size:** Max **210 physical lines** per `.rs` file (split modules before exceeding).
- **Safety:** **Zero** `.unwrap()`, `.expect()`, or `panic!()` in `src/` (allowed in `tests/` and `#[cfg(test)]`). Never store secrets in code/JSON/logs. Never run silent `sudo`.
- **Layers:**
  - `src/core/` — pure Rust (`std`, `serde`, `thiserror`, `chrono`); NEVER import `gtk4`, `services`, or `ui`.
  - `src/services/` — async `tokio` I/O; NEVER import `gtk4`, `ui`, or other `services/` directly.
  - `src/ui/` — GTK4/`gtk4-layer-shell` on GLib main thread only; NEVER import `services/` or run blocking I/O. Verify all widget signals (`connect_*`), CSS classes, and `ThemeLoader` registrations are wired.
- **Language:** Code, identifiers, logs, and commits in **English**; all visible UI text must provide **both English (`en`, default) and Spanish (`es`)** translations via `core::i18n`; zero emojis.
- **Tests:** Write real isolated tests in `tests/` (unique temp dirs, cleaned up, covering error paths). Never weaken or delete existing passing tests.

## Finish Protocol & Immutable Traceability
1. Run `cargo fmt` if you edited `.rs` files.
2. Run `./tools/check-gates.sh` as a single command (must exit 0).
3. Stage **ONLY** files you created or edited (`git add <file1> <file2>` — NEVER `git add -A`). Make a **new** Conventional Commit in English (`feat(scope): ...`, `fix(scope): ...`). **NEVER amend, squash, reset, or delete previous commits**, and **NEVER `git push`**.
4. Reply in **Spanish** covering concisely: what changed, why you chose this implementation (plus any hooks left for future phases), and any subtle assumptions.
