---
name: arch-verify-and-merge
description: Guide native Arch + Hyprland validation, mark DEVLOG verified, merge approved task branch into main, and clean up branch without pushing.
---

# Arch Verification & Merge Workflow

Use this skill once all implementation plans for a task/feature branch pass `./tools/check-gates.sh` and need real runtime verification before merging into `main`.

## 1. Request User Validation on Arch + Hyprland
Provide exact copy-pasteable commands tailored to what changed:
- **CSS-only change:** `cp ~/orion/assets/styles/<file>.css ~/.local/share/orion/assets/styles/<file>.css && orion reload-css` (or `./install.sh --update`).
- **Hyprland Lua change:** `hyprctl reload` (if symlinked) or `./install.sh --update`.
- **Rust binary / full change:** `./install.sh --update` (or `cargo run` in dev) and test specific IPC commands (`orion ping`, `orion toggle`, `orion reload-css`, `orion quit`) or UI interactions.

## 2. Finalize Verification & Merge (Only After User Approves)
1. Update the corresponding `docs/DEVLOG.md` entry from `Pending Arch check` to `Verified in Arch` (with brief observed notes).
2. Run `git status --short` and commit the `DEVLOG.md` update on the task branch.
3. Switch to `main` and merge cleanly:
   - Single commit on branch: `git merge --ff-only <branch>`
   - Multiple commits on branch: `git merge --no-ff <branch> -m "<type>(<scope>): merge <summary>"`
4. Delete the merged local branch: `git branch -d <branch>`.
5. Never run `git push` unless the user explicitly asks for it.
