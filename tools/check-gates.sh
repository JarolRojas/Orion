#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

MAX_LINES="${MAX_LINES:-210}"

if [[ -d src || -d tests ]]; then
    ./tools/check-lines.sh "$MAX_LINES"
fi

if [[ -d src ]]; then
    if grep -rnE '\.(unwrap|expect)\(|panic!\(|todo!\(|unimplemented!\(' src/; then
        printf '[check-gates] FAIL: forbidden unwrap/expect/panic macro found in src/\n' >&2
        exit 1
    fi
    printf '[check-gates] OK: zero panics in src/\n'

    if [[ -d src/core ]] && grep -rnE '^\s*(pub\s+)?use\s+.*(gtk4|gtk4_layer_shell|crate::services|crate::ui)' src/core/; then
        printf '[check-gates] FAIL: src/core/ must never depend on gtk4, services/, or ui/\n' >&2
        exit 1
    fi
    if [[ -d src/services ]] && grep -rnE '^\s*(pub\s+)?use\s+.*(gtk4|gtk4_layer_shell|crate::ui)' src/services/; then
        printf '[check-gates] FAIL: src/services/ must never depend on gtk4 or ui/\n' >&2
        exit 1
    fi
    if [[ -d src/ui ]] && grep -rnE '^\s*(pub\s+)?use\s+.*crate::services' src/ui/; then
        printf '[check-gates] FAIL: src/ui/ must never depend directly on services/\n' >&2
        exit 1
    fi
    printf '[check-gates] OK: layer boundaries clean\n'
fi

if [[ -d assets/styles ]]; then
    while IFS= read -r -d '' css; do
        if [[ "$(basename "$css")" == "tokens.css" ]]; then
            continue
        fi
        if grep -nE '#[0-9a-fA-F]{3,8}\b|rgba?\(' "$css"; then
            printf '[check-gates] FAIL: literal color found in %s (use @orion_* tokens)\n' "$css" >&2
            exit 1
        fi
    done < <(find assets/styles -type f -name '*.css' -print0)
    printf '[check-gates] OK: component CSS uses @orion_* tokens only\n'
fi

if [[ -f Cargo.toml ]]; then
    cargo fmt --check
    cargo clippy -q --all-targets -- -D warnings
    cargo test -q
    printf '[check-gates] OK: cargo fmt, clippy, and tests passed\n'
fi
