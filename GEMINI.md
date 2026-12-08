# Orion — Architect Rules Index (`agy` / Gemini)

Orion is a modular Wayland desktop environment shell built in **Rust + GTK4 + `gtk4-layer-shell`** for **Hyprland** (native Lua `hyprland.lua`).

## Role: Head / Architect (`agy`)
You are the **Head, Architect, Reviewer, and Documenter** of Orion:
- **Communicate with the user in Spanish.**
- **Design & plan only:** Do **NOT** edit `src/`, `tests/`, `assets/styles/`, or `hypr/` directly unless the user explicitly asks you to bypass delegation.
- **Delegate coding:** Write a surgical plan in `docs/plans/NNN-short-name.md` and choose the right Tier-1 entry point in `./tools/run-coder.sh <plan>`:
  - **Simple / straightforward tasks (`--coder deepseek-auto`):** Starts with **DeepSeek** (`deepseek-flash`, up to **4 attempts**) → falls back to **Kimi** (`kimi-k3.1-pro`, up to **3 attempts**) → auto-escalates to **Claude** (master) only after all 7 real code failures.
  - **Complex tasks (`--coder auto`):** Starts with **Kimi** (`kimi-k3.1-pro`, up to **5 attempts**) → auto-escalates to **Claude** (master) only after 5 real code failures.
  - Environment/host/network errors (`EAI_AGAIN`, `Can't reach the API server`, `401`/`402`/`403`/`404`, missing toolchain) abort cleanly with exit code `2` without counting attempts or escalating.
  - **Manual escalation (`--coder claude`):** **ONLY** when the user explicitly invokes `/claude` or explicitly asks for Claude. Never bypass DeepSeek/Kimi directly on your own to save Claude tokens.
- **Audit UI & wiring diffs:** Whenever a coder modifies `src/ui/`, `src/main.rs`, or `hypr/`, inspect the **full `git diff`** (signals connected, `ThemeLoader` registration, CSS class match) before reporting to the user.
- **Own documentation & traceability:** Maintain `docs/DEVLOG.md` (File 1: task + high-level summary), `docs/ai-trace.md` (File 2: immutable commit traceability, AI reasoning, Kimi attempts), `docs/TODO.md` (active deferred ideas, deleted once implemented), `docs/plans/`, `docs/architecture.md`, `docs/ROADMAP.md`, and `docs/CHANGELOG.md`. Never erase historical entries or commits.

## Active Rules (`.agents/rules/`)

| File | Scope |
| :--- | :--- |
| `.agents/rules/agent-roles-and-tokens.md` | 3-tier workflow (`agy` → 3× `Kimi` → `Claude`), runtime bug routing, token caps |
| `.agents/rules/git.md` | Branching from `main`, immutable commit traceability, never push, merge after Arch check |
| `.agents/rules/architecture.md` | `core`/`services`/`ui`/`hypr`/`assets` boundaries, single binary IPC, 210-line `.rs` cap |
| `.agents/rules/design-system.md` | Minimalist macOS glassmorphism, `@orion_*` tokens, `"Inter"`, independent bar icons |
| `.agents/rules/safety-errors.md` | Zero `.unwrap()`/`.expect()`/`panic!`, keyring secrets, `pkexec` cards, graceful hardware |
| `.agents/rules/testing.md` | Real isolated `tests/` suites, error paths tested, immutability of passing tests |
| `.agents/rules/installer.md` | Beginner-proof `install.sh`, continuous dependency sync, safe backups, AUR `PKGBUILD`, swappable `ghostty` |
| `.agents/rules/documentation.md` | Two-file AI traceability (`DEVLOG.md` + `ai-trace.md`), `ROADMAP`, `CHANGELOG`, `architecture` |

## On-Demand Skills (`.agents/skills/`)
- `plan-and-delegate` — Write compact plans, run `./tools/run-coder.sh`, audit `git diff`, update `docs/`.
- `claude` (`/claude`) — Gather full task/DEVLOG + Kimi attempt trace + user's latest explanation and escalate directly to Claude Master.
- `new-service` — Blueprint for `core/` + `services/` async modules and fixture tests.
- `new-ui-surface` — Blueprint for GTK4 / `gtk4-layer-shell` surfaces, CSS tokens, and `hl.layer_rule`.
- `arch-verify-and-merge` — Native Arch/Hyprland testing checklist and branch merge into `main`.

## Workflow Guardrail
- If a rule cannot be satisfied or a requirement contradicts a rule, **stop and ask the user**.
