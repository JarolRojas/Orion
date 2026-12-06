---
name: claude
description: Escalate directly to Claude Master (--coder claude) ONLY when the user explicitly invokes /claude or asks for Claude, enriching the plan with original task context, Kimi's attempts/commits from docs/ai-trace.md, and the user's latest explanation.
---

# Direct Escalation Workflow (`/claude`)

Use this skill **ONLY** when the user explicitly invokes **`/claude <explanation>`** or explicitly asks to use Claude (never bypass Kimi automatically for design, CSS, or runtime tweaks).

## 1. Gather Full Context (Zero Guesswork for Claude)
1. Read the latest relevant `[T-NNN]` entries in **`docs/DEVLOG.md`** (original requested task & solution summary) and **`docs/ai-trace.md`** (Kimi's previous attempts, immutable commits, mental model, and handoff notes).
2. Read the original plan in `docs/plans/` and inspect the exact commit(s) involved (`git show --stat <hash>` and `git diff <hash>~1 <hash>` on the affected files).
3. Include any runtime error logs or symptoms provided by the user (e.g., terminal output or `~/.cache/orion/logs/error.log`).

## 2. Preserve Traceability (Never Erase History)
- Never run `git reset --hard`, `git commit --amend`, or delete Kimi's previous commits.
- Claude's work must land as a **new** commit (`fix(...)` or `feat(...)`) linked to a follow-up `[T-NNN]` entry referencing the original task and commit(s).

## 3. Write an Enriched Escalation Plan (`docs/plans/NNN-claude-<short-name>.md`)
Keep the plan focused and <= 65 lines so Claude solves it in one shot:
- **Original Task & Goal:** What the user originally asked for and what still needs to work.
- **What Kimi Already Tried (Commits + Gaps):** Exact commit hash(es), files Kimi edited, what Kimi attempted, and why it failed (gate errors or runtime/visual bug).
- **User's Latest Explanation:** The exact behavior/symptom the user just described.
- **Exact Files & Root Cause Diagnosis:** `agy`'s technical diagnosis and exact lines/signals/CSS/Hyprland rules to inspect/fix.
- **Required Fix & Tests:** Exact fix criteria and any new regression test in `tests/`.

## 4. Execute Claude Master Directly
```bash
./tools/run-coder.sh docs/plans/NNN-claude-<short-name>.md --coder claude
```

## 5. Audit & Document Traceability
1. Read the **full `git diff HEAD~1`** on all changed files to confirm the runtime/visual fix is genuinely wired.
2. Prepend new linked `[T-NNN]` entries to **`docs/DEVLOG.md`** and **`docs/ai-trace.md`** (linking the original `[T-...]`, Kimi's commit(s), Claude's new commit hash, root cause, and handoff notes) plus `docs/CHANGELOG.md` / `docs/architecture.md` if changed.
3. Commit `docs/` and report clearly to the user in **Spanish**.
