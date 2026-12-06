---
trigger: always_on
---

# Documentation & AI Traceability

## 1. Ownership (Token Optimization)
- **Antigravity (`agy`) owns all living documents in `docs/`.**
- Kimi and Claude never edit `docs/DEVLOG.md`, `docs/ai-trace.md`, `docs/CHANGELOG.md`, or `docs/ROADMAP.md` (saving coder tokens). Coders return a concise Spanish summary of what they did and why, and `agy` records it cleanly alongside exact Git commits.

## 2. Two-File AI Memory & Traceability System (`docs/DEVLOG.md` + `docs/ai-trace.md`)
All documentation is written in **English** with **zero emojis**, in **reverse-chronological Markdown** (newest entries at the top for fast low-token reads), and **entries/commits are NEVER deleted**:

| File | Purpose | What it records |
| :--- | :--- | :--- |
| **`docs/DEVLOG.md`** *(File 1: Task & Solution Overview)* | Quick high-level map of every completed or attempted task (`[T-NNN]`) | Requested task, high-level solution implemented, files touched, rationale / hooks left prepared for future phases, linked commits, verification status (`./tools/check-gates.sh` + Arch check) |
| **`docs/ai-trace.md`** *(File 2: Deep Technical Trace & AI Handoff)* | Detailed AI-to-AI communication & immutable commit audit trail | Linked `[T-NNN]` & `docs/DEVLOG.md`, linked `docs/plans/NNN-*.md`, **immutable Git commit hashes**, which coder executed (`Kimi` attempt X/3 or `Claude`), technical reasoning / mental model, Kimi retry failures (if any), and handoff warnings for the next AI |

## 3. Supporting Living Documents (`docs/`)
- `docs/plans/NNN-short-name.md` — Compact surgical plan written by `agy` before calling `./tools/run-coder.sh`.
- `docs/TODO.md` — Active list of deferred ideas and future improvements. Whenever a feature or cleanup is postponed for later, `agy` adds it to `docs/TODO.md`; as soon as it is implemented, `agy` **deletes** that item from `docs/TODO.md` so only pending work remains.
- `docs/CHANGELOG.md` — User-facing changes under `[Unreleased]` (*Keep a Changelog*).
- `docs/ROADMAP.md` — Phase 0–6 milestones and checklist.
- `docs/architecture.md` — Living catalog of modules, channels, IPC commands, and settings schema.

## 4. Entry Formats (Prepend at Top, Assign Incremental `[T-NNN]`)

### `docs/DEVLOG.md` (`[T-NNN]`)
```markdown
## [T-NNN] YYYY-MM-DD — <Short Task Title> (`<branch-name>`)
- **Requested task:** <Concise statement of what the user asked for.>
- **Solution summary:** <Overview of implemented solution and behavior.>
- **Files touched:** <Comma-separated paths.>
- **Why / Future hooks:** <Why this design was chosen and any code/interfaces prepared for future features.>
- **Traceability:** `docs/ai-trace.md#t-nnn` | Commits: `<hash>` (`<subject>`)
- **Verification:** `./tools/check-gates.sh` (<pass/fail>); Arch check: `<Pending Arch check / Verified in Arch / N/A>`
- **Next step:** <Immediate logical follow-up.>
```

### `docs/ai-trace.md` (`[T-NNN]`)
```markdown
## [T-NNN] YYYY-MM-DD — <Short Task Title> (`<branch-name>`) {#t-nnn}
- **Linked DEVLOG:** `docs/DEVLOG.md` (`[T-NNN]`) | **Plan:** `docs/plans/NNN-name.md`
- **Commits (immutable):** `<hash>` — `<commit message>`
- **Execution:** `<Kimi (attempt X/3) | Claude (auto-fallback after 3 Kimi failures) | Claude (/claude direct)>`
- **Technical reasoning & mental model:** <Detailed decisions, invariants, GTK4/Hyprland/tokio quirks, edge cases considered.>
- **Attempt log:**
  - Attempt 1..3 (if applicable): <Exact failure or adjustment made.>
- **Handoff notes for next AI:** <Specific constraints or extension hooks future coders must respect.>
```

## 5. Chat Progress Summary (Spanish)
After every completed task, report concisely to the user in **Spanish**:
1. What was built or changed (with links to key files) and `[T-NNN]` / commit hash.
2. Which coder executed it (**Kimi** attempt X/3 or **Claude**) and gate verification status.
3. Current position on `docs/ROADMAP.md`.
4. Immediate next step (or Arch verification instructions before merging to `main`).
