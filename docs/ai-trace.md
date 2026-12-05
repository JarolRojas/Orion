# Orion AI Traceability & Technical Memory

Immutable reverse-chronological technical log linking every `[T-NNN]` task in `docs/DEVLOG.md`, exact Git commits, AI reasoning, Kimi retry diagnostics, and handoff notes for subsequent agents. Never delete historical entries or commit hashes.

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
