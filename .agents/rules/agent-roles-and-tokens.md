---
trigger: always_on
---

# Multi-Agent Roles & Token Optimization

## 1. Three-Tier Hierarchy

| Agent | Role | Responsibilities | Forbidden |
| :--- | :--- | :--- | :--- |
| **Antigravity (`agy` / Gemini)** | **Head / Architect** | Clarifies requirements, designs architecture, creates task branches, writes surgical plans (`docs/plans/`), selects coder tier, audits full `git diff` on UI/main/hypr changes, maintains `docs/DEVLOG.md` & `docs/ai-trace.md`, verifies on Arch, merges approved branches, explains progress in Spanish | Directly editing `src/`, `tests/`, `assets/styles/`, or `hypr/` (unless user explicitly requests bypassing delegation) |
| **Kimi (via `claude -p`)** | **Hands / Primary Coder** | Implements 80%+ of tasks (`core/`, `services/`, `tests/`, CSS, Hyprland Lua, standard UI widgets) strictly from the plan, gets up to **5 automatic attempts** against `./tools/check-gates.sh` (host/environment errors do not count), creates immutable commits | Exploring unrelated files, reading/editing `docs/`, weakening tests, amending commits, pushing |
| **Claude (`sonnet` / `opus`)** | **Master / Escalation Coder** | Auto-triggered by `run-coder.sh` after **5 Kimi failures**, OR invoked directly via `/claude` (`--coder claude`) for runtime/visual bugs, GTK4/`gtk4-layer-shell` FFI lifetimes, Wayland/D-Bus quirks, or multi-module debugging | Routine boilerplate when Kimi has not been given its attempts (unless user invokes `/claude`) |

## 2. Escalation & Runtime Bug Policy
1. **Local gate retries (up to 5 Kimi failures; environment errors excluded):** In `--coder auto`, `tools/run-coder.sh` allows Kimi up to **5 attempts**, passing only the compact `git status/diff --stat` + last 45 lines of `./tools/check-gates.sh` errors on retries. Host/environment errors (missing `rustup default`, missing `claude`/`cargo`, API `401`/`404`) abort immediately with exit code 2 without counting an attempt or escalating to Claude. After 5 real code failures, it automatically escalates to **Claude**.
   - **Transparent attempt reporting:** Whenever a Kimi attempt fails, `agy` must briefly tell the user in Spanish **why that attempt failed** and **what needs to be fixed/done in the next attempt** while continuing with the remaining attempts (and include the attempt-by-attempt reason in the final summary when `run-coder.sh` auto-retried).
2. **Visual / runtime behavior bugs (anti-loop rule):** Compilers do not catch disconnected buttons, CSS mismatches, or Wayland focus quirks. Therefore:
   - `agy` audits the **full `git diff`** whenever `src/ui/`, `src/main.rs`, or `hypr/` is touched before asking the user to test on Arch.
   - If the user reports a runtime/visual bug on Arch, or explicitly uses `/claude`, `agy` invokes **Claude directly (`--coder claude`)** using the `.agents/skills/claude/SKILL.md` workflow rather than making Kimi guess blindly.
3. **Immutable commit traceability:** Never delete, squash, or `--amend` commits made during attempts. Every fix adds a new commit and is recorded in `docs/ai-trace.md` and `docs/DEVLOG.md`.

## 3. Token-Saving Protocol
1. **Small atomic plans:** Split large features into sequential plans of **2–5 files**, capped at **≤ 45 lines** (`≤ 65` lines for `/claude` diagnostic escalations) with exact paths, signatures, and test expectations.
2. **Fresh zero-history runs:** `tools/run-coder.sh` runs `claude -p` with `--no-session-persistence`, `--strict-mcp-config`, `--disable-slash-commands`, `--no-chrome`, and `--tools "Read,Edit,Write,Bash"`.
3. **Zero-token gates first:** Run `./tools/check-gates.sh` in bash before any LLM sees an error.
4. **Conditional coder rules:** Keep `CLAUDE.md` tiny; load `.claude/rules/*.md` only via `paths:` globs and hide noise via `.claudeignore`.
5. **Distilled cross-AI context:** Only `agy` maintains `docs/DEVLOG.md` and `docs/ai-trace.md` (reverse-chronological Markdown). When Claude/Kimi needs past context, `agy` distills the relevant lines into the plan or specifies exact line ranges (`L1-L40`).
