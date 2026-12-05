# Changelog

All notable user-facing changes to Orion are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- Installer & packaging rules (`.agents/rules/installer.md`): beginner-proof idempotent `install.sh` maintained continuously, safe `~/.config/hypr` backup/restore, swappable `ghostty` default terminal, and dual GitHub + AUR `PKGBUILD` distribution.
- Clean Phase 0 project foundation: Git workflow, `.gitignore`, `.claudeignore`, 3-tier AI rules and roles (`GEMINI.md`, `CLAUDE.md`, `.agents/rules/`, `.claude/rules/`), Antigravity skills (`.agents/skills/`, including `/claude`), 0-token gate scripts (`tools/check-lines.sh`, `tools/check-gates.sh`), automated 3-attempt `Kimi (kimi-k3.1-pro[1m]) -> Claude` coder router (`tools/run-coder.sh`), and living `docs/` (`DEVLOG.md`, `ai-trace.md`, `ROADMAP.md`, `architecture.md`, `plans/`).

### Changed
- Updated UI language rules across `.agents/rules/`, `CLAUDE.md`, and `.claude/rules/` to require bilingual English (`en`, default) and Spanish (`es`) translations for all visible UI text.
- Updated `docs/ROADMAP.md` to reflect a flexible, non-rigid capability tracker with continuous `install.sh` maintenance.
