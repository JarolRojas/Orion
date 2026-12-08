---
name: plan-and-delegate
description: Break an Orion task into a surgical <=45-line plan, run the 3-attempt Kimi -> Claude router, audit full UI/wiring diffs, update DEVLOG.md and ai-trace.md, and report in Spanish.
---

# Plan & Delegate Workflow (`agy` -> 3x `Kimi` -> `Claude`)

Follow this workflow for every coding, styling, or Hyprland configuration request:

## 1. Prepare Branch
- Ensure `main` is clean or you are on the active task branch.
- If on `main`, create a short-lived branch first (`git checkout -b feat/<short-name>` or `fix/<short-name>`).

## 2. Break Down & Write Compact Plan (`docs/plans/NNN-short-name.md`)
- Split large features into small sequential plans (2–5 files per plan) so Kimi succeeds cleanly with minimal tokens.
- Check `docs/plans/` and recent commits across open branches (`git log --all --oneline -n 10`) before picking the next `NNN` / `[T-NNN]` so parallel branches do not collide.
- Copy the structure of `docs/plans/000-TEMPLATE.md` and keep the plan **<= 45 lines**:
  - **Goal:** 1–2 crisp sentences.
  - **Exact Files:** exact paths to create or edit (plus exact line range of `docs/ai-trace.md` ONLY if cross-task context is needed).
  - **Contracts & Signatures:** exact Rust types/signatures, widget signals (`connect_clicked`), CSS classes, `ThemeLoader` registrations, or `hl.layer_rule`s.
  - **Constraints:** relevant rules (`<= 210 lines`, `@orion_*` tokens, Spanish UI, `-symbolic` icons, immutable commits).
  - **Tests Required:** exact test file and cases in `tests/`.

## 3. Select Coder & Execute
- **Simple / straightforward tasks (`--coder deepseek-auto`):** Starts with **DeepSeek** (4 attempts) -> **Kimi** (3 attempts) -> **Claude** (master):
  ```bash
  ./tools/run-coder.sh docs/plans/NNN-short-name.md --coder deepseek-auto
  ```
- **Complex tasks (`--coder auto`):** Starts with **Kimi** (5 attempts) -> **Claude** (master):
  ```bash
  ./tools/run-coder.sh docs/plans/NNN-short-name.md
  ```
- Direct `--coder claude`: **ONLY** when the user explicitly invokes `/claude` or asks for Claude.

## 4. Audit Code & Diffs (Catch Runtime / Visual Bugs Early)
1. Inspect `git status --short` and `git log -1 --stat`.
2. **Mandatory deep diff audit:** Whenever `src/ui/`, `src/main.rs`, or `hypr/` was modified, read the **full `git diff HEAD~1`** to verify:
   - UI buttons/controls have real signal handlers (`connect_*`) wired to `ShellAction`.
   - `main.rs` routes those `ShellAction`s to the right service.
   - New CSS files are registered in `ThemeLoader` and CSS class names match Rust code.
3. If a silent wiring/visual defect is spotted, write a surgical follow-up plan for **Kimi (`--coder auto`)** first; only use `--coder claude` if the user explicitly asks for Claude or Kimi fails 5 times.

## 5. Update Living Docs & Traceability (`docs/`)
1. Prepend a new `[T-NNN]` entry to **`docs/DEVLOG.md`** (requested task, solution summary, files touched, why / future hooks, linked commits, verification).
2. Prepend the linked `[T-NNN]` entry to **`docs/ai-trace.md`** (immutable commit hashes, coder attempts, technical reasoning/mental model, handoff notes for next AI). Never delete old entries.
3. Update `docs/CHANGELOG.md`, `docs/architecture.md`, and `docs/ROADMAP.md` when applicable.
4. Commit `docs/`:
   ```bash
   git add docs/
   git commit -m "docs(<scope>): record [T-NNN] traceability and living docs"
   ```

## 6. Report to User (Spanish)
Summarize concisely in Spanish: what was built (links to key files), `[T-NNN]` and commit hash, whether **Kimi** (attempt X/3) or **Claude** completed it, verification status, roadmap progress, and Arch verification instructions.
