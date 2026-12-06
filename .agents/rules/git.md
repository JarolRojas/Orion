---
trigger: always_on
---

# Git Workflow & Safety Rules

## 1. Autonomy (Commit vs. Push)
- **Local commits:** Perform local commits automatically on the active task branch once a logical unit of work passes `./tools/check-gates.sh`.
- **Push:** NEVER run `git push` without explicit permission from the user.
- **Bootstrap exception:** Only when `main` has no commits yet may the initial repository setup be committed directly to `main`.

## 2. Branching Strategy
- Always create a short-lived branch from `main` before starting any task (`agy` creates the branch before delegating):
  - `feat/<short-name>` — new functionality
  - `fix/<short-name>` — bug fixes
  - `refactor/<short-name>` — structural changes without behavior changes
  - `docs/<short-name>` — documentation or rules updates
  - `chore/<short-name>` — tooling, dependencies, Hyprland/config maintenance
  - `test/<short-name>` — test additions or improvements
- Never commit feature or fix work directly to `main`.
- Only merge a branch into `main` after the user confirms it works on Arch + Hyprland (or explicitly approves merging for non-runtime changes).

## 3. Merging & Branch Cleanup
- When merging an approved branch into `main`:
  - Use `git merge --ff-only` if the branch has a single commit; otherwise `git merge --no-ff` to preserve task history.
  - Delete the local task branch (`git branch -d <branch>`) immediately after merging.

## 4. Commit Message Format
- Follow **Conventional Commits** strictly in **English**:
  - Format: `<type>(<scope>): <imperative lowercase summary>` (scope is optional).
  - Allowed types: `feat`, `fix`, `refactor`, `style`, `test`, `docs`, `chore`, `build`, `perf`.
  - Keep subject under 72 characters with no trailing period.
  - Stage only intentional files (`git add <paths>`); never blindly stage untracked artifacts.

## 5. Mandatory Pre-Commit Quality Gate
Before every commit:
- **Code/style/hypr changes:** `./tools/check-gates.sh` must exit 0, plus `git status` and `git diff --staged` review.
- **Docs/rules-only changes:** review `git status` and `git diff --staged`.
- Never commit if any gate fails; `--no-verify` is forbidden.

## 6. Tracked vs. Ignored Files
- **Track in Git:** `.agents/`, `.claude/`, `GEMINI.md`, `CLAUDE.md`, `.gitignore`, `.claudeignore`, `src/`, `tests/`, `tools/`, `hypr/`, `assets/`, `docs/` (including `docs/plans/`), `install.sh`, `Cargo.toml`, `Cargo.lock`.
- **Never commit:** API keys, tokens, `kimi.env`, `deepseek.env`, `.env*`, `target/`, logs, backups, or local IDE state.

## 7. Forbidden Destructive Operations
Never execute without explicit user confirmation (and never erase commits linked in `docs/ai-trace.md`):
- `git push --force` / `git push --force-with-lease`
- `git reset --hard`
- `git clean -fd` / `git clean -fdx`
- `git commit --no-verify`
- `git commit --amend` or interactive rebase (preserve full commit traceability)
