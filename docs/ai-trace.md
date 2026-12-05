# Orion AI Traceability & Technical Memory

Immutable reverse-chronological technical log linking every `[T-NNN]` task in `docs/DEVLOG.md`, exact Git commits, AI reasoning, Kimi retry diagnostics, and handoff notes for subsequent agents. Never delete historical entries or commit hashes.

## [T-001] 2026-12-05 — Installer, Bilingual i18n (`en`/`es`) & Flexible Workflow Rules (`docs/installer-i18n-rules`) {#t-001}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-001]`) | **Plan:** `N/A` (architect rules & living docs alignment)
- **Commits (immutable):** `docs/installer-i18n-rules` — `docs(rules): add installer rule and bilingual en/es UI requirement`
- **Execution:** `Antigravity (agy)` (docs & rules update)
- **Technical reasoning & mental model:**
  - Orion will be published on GitHub for Arch Linux users starting from blank or partial installs; therefore `install.sh` must be idempotent (`pacman -S --needed`), keep the system clean, back up `~/.config/hypr` with a timestamp, restore on `--uninstall`, and be updated incrementally whenever any new dependency is added.
  - Default terminal is `ghostty` (with installer alternatives), stored configurably so uninstalling or swapping it never breaks Orion.
  - All user-visible UI text must support both English (`en`, default) and Spanish (`es`) via `src/core/i18n.rs`, chosen during installation and stored in `settings.json`.
  - Verified on host Arch Linux: `hyprland 0.57.2-2` links `liblua.so.5.5` and ships `/usr/share/hypr/hyprland.lua` + `/usr/share/hypr/stubs` for reference when authoring `hypr/hyprland.lua`.
- **Attempt log:**
  - Single-pass rules & docs alignment.
- **Handoff notes for next AI:**
  - Every UI/service task must add both `en` and `es` entries in `src/core/i18n.rs` (default `en`).
  - Whenever a new system package, font, or CLI tool is introduced, update `install.sh` in the same task or immediately after.
  - Do not enforce rigid Phase 1..6 ordering; follow user priorities and offer clear next-step options.

## [T-000] 2026-12-05 — Clean Phase 0 Foundation (`main`) {#t-000}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-000]`) | **Plan:** `N/A` (initial repository bootstrap)
- **Commits (immutable):** Initial `main` commit (`chore: bootstrap Orion Phase 0 foundation, 3-tier AI rules, skills, and tooling`)
- **Execution:** `Antigravity (agy)` (clean Phase 0 repository bootstrap)
- **Technical reasoning & mental model:**
  - 3-tier workflow: `agy` (Architect/Reviewer/Documenter) -> `Kimi` (`kimi-k3.1-pro[1m]`, up to 3 automatic attempts against `./tools/check-gates.sh`) -> `Claude` (`sonnet`, `CLAUDE_MAX_TURNS=12`, auto-fallback after 3 Kimi failures or direct via `/claude`).
  - `tools/run-coder.sh` preserves non-zero exit codes via `|| KIMI_EXIT=$?`, detects `Error: Reached max turns` / `Execution error` in `KIMI_LOG`, maps `ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL` to `$KIMI_MODEL`, and blocks `git push`, `git reset`, `git commit --amend`, and `sudo`.
  - `.claude/rules/` loads conditionally by path glob (`src/**/*.rs`, `src/ui/**/*.rs` + `assets/styles/**/*.css`, `hypr/**/*.lua`) to minimize coder prompt tokens.
- **Attempt log:**
  - Verified end-to-end in an isolated sandbox before generating this clean single-commit Phase 0 baseline; `bash -n tools/*.sh` and `./tools/check-gates.sh` passed.
- **Handoff notes for next AI:**
  - No Rust crate (`Cargo.toml`) exists yet. Start Phase 1 on a new branch from `main` as `[T-001]` (`docs/plans/001-*.md`), keeping plans small (2–5 files, <= 45 lines).
