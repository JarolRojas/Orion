---
trigger: always_on
---

# Multi-Agent Roles & Token Optimization

## 1. Multi-Tier Hierarchy

| Agent | Role | Responsibilities | Forbidden |
| :--- | :--- | :--- | :--- |
| **Antigravity (`agy` / Gemini)** | **Head / Architect** | Clarifies requirements, designs architecture, creates task branches, writes surgical plans (`docs/plans/`), chooses Tier-1 route (`--coder deepseek-auto` for simple tasks vs `--coder auto` for complex tasks), audits full `git diff` on UI/main/hypr changes, maintains `docs/DEVLOG.md` & `docs/ai-trace.md`, verifies on Arch, merges approved branches, explains progress in Spanish | Directly editing `src/`, `tests/`, `assets/styles/`, or `hypr/` (unless user explicitly requests bypassing delegation) |
| **DeepSeek (`deepseek-flash` via `claude -p`)** | **Tier 1A / Fast Coder (Simple Tasks)** | Chosen by `agy` (`--coder deepseek-auto`) for straightforward, self-contained tasks (small CSS tweaks, simple i18n/wiring, isolated pure helpers/tests, minor Lua edits). Gets up to **4 automatic attempts** against `./tools/check-gates.sh`; after 4 failures hands off to **Kimi (3 attempts)** | Exploring unrelated files, reading/editing `docs/`, weakening tests, amending commits, pushing |
| **Kimi (`kimi-k3.1-pro` via `claude -p`)** | **Tier 1B / Complex Coder & DeepSeek Fallback** | Chosen directly by `agy` (`--coder auto`, **5 attempts**) for complex tasks (Wayland protocols, multi-file async services, complex GTK4/layer-shell widgets, C++ plugins, tricky runtime fixes), OR invoked automatically for **3 fallback attempts** if DeepSeek fails 4 times in `--coder deepseek-auto` | Exploring unrelated files, reading/editing `docs/`, weakening tests, amending commits, pushing |
| **Claude (`sonnet` / `opus`)** | **Tier 2 / Master Coder** | Auto-triggered by `run-coder.sh` ONLY after **DeepSeek (4) + Kimi (3)** fail in `--coder deepseek-auto` OR **Kimi (5)** fails in `--coder auto`, OR invoked directly ONLY when the user explicitly uses `/claude` or asks for Claude | Being invoked directly without giving DeepSeek/Kimi their attempts first (unless the user explicitly asks for Claude / `/claude`) |

## 2. Escalation & Runtime Bug Policy
1. **Local gate retries (environment/network errors excluded):**
   - **Simple tasks (`--coder deepseek-auto`):** `DeepSeek (4 attempts)` → `Kimi (3 attempts)` → `Claude Master`.
   - **Complex tasks (`--coder auto`):** `Kimi (5 attempts)` → `Claude Master`.
   - **Strict single-provider testing:** `--coder deepseek` (4 attempts, no fallback) and `--coder kimi` (5 attempts, no fallback).
   - Retries pass only the compact `git status/diff --stat` + last 45 lines of `./tools/check-gates.sh` errors (plus accumulated attempt history across handoffs). Host/environment/network errors (missing `rustup default`, missing `claude`/`cargo`, API `401`/`402`/`403`/`404`, `EAI_AGAIN`, `Can't reach the API server`) abort immediately with exit code 2 without counting an attempt or escalating.
   - **Transparent attempt reporting:** Whenever a DeepSeek or Kimi attempt fails, `agy` must briefly tell the user in Spanish **why that attempt failed** and **what needs to be fixed/done in the next attempt** while continuing with the remaining attempts (and include the attempt-by-attempt reason in the final summary when `run-coder.sh` auto-retried).
2. **Visual / runtime behavior bugs (cost control):** Compilers do not catch disconnected buttons, CSS mismatches, or Wayland focus quirks. Therefore:
   - `agy` audits the **full `git diff`** whenever `src/ui/`, `src/main.rs`, or `hypr/` is touched before asking the user to test on Arch.
   - When the user reports a visual/design tweak or runtime bug on Arch, `agy` diagnoses the root cause and delegates to `--coder deepseek-auto` (if trivial CSS/label/one-line fix) or `--coder auto` (Kimi, if complex GTK4/Wayland/service fix).
   - `agy` invokes **Claude directly (`--coder claude`) ONLY when the user explicitly requests Claude or invokes `/claude`** (or via automatic fallback after Tier-1 exhaustion).
3. **Immutable commit traceability:** Never delete, squash, or `--amend` commits made during attempts. Every fix adds a new commit and is recorded in `docs/ai-trace.md` and `docs/DEVLOG.md`.

## 3. Token-Saving Protocol
1. **Small atomic plans:** Split large features into sequential plans of **2–5 files**, capped at **≤ 45 lines** (`≤ 65` lines for `/claude` diagnostic escalations) with exact paths, signatures, and test expectations.
2. **Fresh zero-history runs:** `tools/run-coder.sh` runs `claude -p` with `--no-session-persistence`, `--strict-mcp-config`, `--disable-slash-commands`, `--no-chrome`, and `--tools "Read,Edit,Write,Bash"`.
3. **Zero-token gates first:** Run `./tools/check-gates.sh` in bash before any LLM sees an error.
4. **Conditional coder rules:** Keep `CLAUDE.md` tiny; load `.claude/rules/*.md` only via `paths:` globs and hide noise via `.claudeignore`.
5. **Distilled cross-AI context:** Only `agy` maintains `docs/DEVLOG.md` and `docs/ai-trace.md` (reverse-chronological Markdown). When Claude/Kimi needs past context, `agy` distills the relevant lines into the plan or specifies exact line ranges (`L1-L40`).
