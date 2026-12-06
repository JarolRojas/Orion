#!/usr/bin/env bash
set -euo pipefail

usage() {
    printf 'Usage: ./tools/run-coder.sh <docs/plans/NNN.md> [--coder auto|kimi|claude] [--turns N] [--budget USD] [--effort LEVEL]\n' >&2
}

PLAN_FILE="${1:-}"
if [[ -z "$PLAN_FILE" || ! -f "$PLAN_FILE" ]]; then
    usage
    exit 1
fi
shift

MODE="auto"
TURNS_OVERRIDE=""
BUDGET_OVERRIDE=""
EFFORT_OVERRIDE=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --coder)
            MODE="${2:-}"
            shift 2
            ;;
        --turns)
            TURNS_OVERRIDE="${2:-}"
            shift 2
            ;;
        --budget)
            BUDGET_OVERRIDE="${2:-}"
            shift 2
            ;;
        --effort)
            EFFORT_OVERRIDE="${2:-}"
            shift 2
            ;;
        *)
            printf '[router] Unknown option: %s\n' "$1" >&2
            usage
            exit 1
            ;;
    esac
done

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ -f "$HOME/.config/orion/kimi.env" ]]; then
    # shellcheck disable=SC1091
    source "$HOME/.config/orion/kimi.env"
fi

KIMI_BASE_URL="${KIMI_BASE_URL:-https://api.moonshot.ai/anthropic}"
KIMI_MODEL="${KIMI_MODEL:-kimi-k3.1-pro}"
KIMI_MODEL="${KIMI_MODEL%\[1m\]}"
KIMI_TURNS="${TURNS_OVERRIDE:-${KIMI_MAX_TURNS:-12}}"
KIMI_EFFORT_LVL="${EFFORT_OVERRIDE:-${KIMI_EFFORT:-medium}}"
KIMI_MAX_ATTEMPTS="${KIMI_MAX_ATTEMPTS:-5}"

CLAUDE_MODEL="${CLAUDE_MODEL:-sonnet}"
CLAUDE_TURNS="${TURNS_OVERRIDE:-${CLAUDE_MAX_TURNS:-12}}"
CLAUDE_EFFORT_LVL="${EFFORT_OVERRIDE:-${CLAUDE_EFFORT:-high}}"
CLAUDE_BUDGET="${BUDGET_OVERRIDE:-${CLAUDE_MAX_BUDGET_USD:-1.50}}"

BUILTIN_TOOLS="Read,Edit,Write,Bash"
ALLOWED_TOOLS="Read,Edit,Write,Bash(./tools/check-gates.sh),Bash(./tools/check-lines.sh),Bash(cargo:*),Bash(git status:*),Bash(git diff:*),Bash(git add:*),Bash(git commit:*),Bash(mkdir:*),Bash(chmod:*)"
DISALLOWED_TOOLS="Bash(git push:*),Bash(git reset:*),Bash(git commit --amend:*),Bash(sudo:*)"

run_gates() {
    local err_file="$1"
    : > "$err_file"
    ./tools/check-gates.sh >> "$err_file" 2>&1
}

run_kimi_attempt() {
    local attempt="$1"
    local retry_context="${2:-}"
    if [[ -z "${MOONSHOT_API_KEY:-}" ]]; then
        printf '[router] MOONSHOT_API_KEY is not set; skipping Kimi.\n' >&2
        return 1
    fi

    printf '[router] Tier 1 -> Kimi attempt %d/%d (%s, effort=%s, max_turns=%s)...\n' \
        "$attempt" "$KIMI_MAX_ATTEMPTS" "$KIMI_MODEL" "$KIMI_EFFORT_LVL" "$KIMI_TURNS"

    local prompt="Implement the plan in $PLAN_FILE strictly following CLAUDE.md."
    if [[ -n "$retry_context" ]]; then
        prompt="Fix the previous failed attempt for $PLAN_FILE (attempt $attempt/$KIMI_MAX_ATTEMPTS) strictly following CLAUDE.md.
Never delete/weaken existing tests and never amend previous commits.

Exact gate failure and workspace state:
$retry_context"
    fi

    env -u ANTHROPIC_API_KEY \
        ANTHROPIC_BASE_URL="$KIMI_BASE_URL" \
        ANTHROPIC_AUTH_TOKEN="$MOONSHOT_API_KEY" \
        ANTHROPIC_MODEL="$KIMI_MODEL" \
        ANTHROPIC_DEFAULT_OPUS_MODEL="$KIMI_MODEL" \
        ANTHROPIC_DEFAULT_SONNET_MODEL="$KIMI_MODEL" \
        ANTHROPIC_DEFAULT_HAIKU_MODEL="$KIMI_MODEL" \
        claude -p "$prompt" \
        --effort "$KIMI_EFFORT_LVL" \
        --tools "$BUILTIN_TOOLS" \
        --allowedTools "$ALLOWED_TOOLS" \
        --disallowedTools "$DISALLOWED_TOOLS" \
        --strict-mcp-config \
        --disable-slash-commands \
        --no-session-persistence \
        --no-chrome \
        --max-turns "$KIMI_TURNS" \
        --output-format text
}

run_claude_master() {
    local extra_context="${1:-}"
    printf '[router] Tier 2 -> Claude Master (%s, effort=%s, max_turns=%s, max_budget=$%s)...\n' \
        "$CLAUDE_MODEL" "$CLAUDE_EFFORT_LVL" "$CLAUDE_TURNS" "$CLAUDE_BUDGET"

    local prompt="Implement or fix the plan in $PLAN_FILE strictly following CLAUDE.md. Preserve all previous commits for traceability."
    if [[ -n "$extra_context" ]]; then
        prompt="$prompt

Kimi escalation trace and failure details:
$extra_context"
    fi

    claude -p "$prompt" \
        --model "$CLAUDE_MODEL" \
        --effort "$CLAUDE_EFFORT_LVL" \
        --tools "$BUILTIN_TOOLS" \
        --allowedTools "$ALLOWED_TOOLS" \
        --disallowedTools "$DISALLOWED_TOOLS" \
        --strict-mcp-config \
        --disable-slash-commands \
        --no-session-persistence \
        --no-chrome \
        --max-turns "$CLAUDE_TURNS" \
        --max-budget-usd "$CLAUDE_BUDGET" \
        --output-format text
}

print_trace_footer() {
    local coder_label="$1"
    local commit_info
    commit_info="$(git log -1 --oneline 2>/dev/null || echo 'no-commit')"
    printf '[trace] coder=%s | plan=%s | head_commit=%s\n' "$coder_label" "$PLAN_FILE" "$commit_info"
}

check_environment() {
    if ! command -v claude >/dev/null 2>&1; then
        printf '[router] ENV ERROR: claude CLI not found in PATH. Fix environment before retrying (no Kimi attempt counted).\n' >&2
        exit 2
    fi
    if [[ -f Cargo.toml ]]; then
        if ! command -v cargo >/dev/null 2>&1 || ! cargo --version >/dev/null 2>&1; then
            printf '[router] ENV ERROR: cargo/rustup default toolchain is not configured (try: rustup default stable). No Kimi attempt counted.\n' >&2
            exit 2
        fi
    fi
}

is_environment_error() {
    local log_file="$1"
    grep -qE 'API Error: (401|403|404)|invalid_authentication_error|resource_not_found_error|no default toolchain configured|could not write settings file|Read-only file system' "$log_file" 2>/dev/null
}

check_environment

GATE_LOG="$(mktemp)"
KIMI_LOG="$(mktemp)"
ATTEMPT_HISTORY=""
trap 'rm -f "$GATE_LOG" "$KIMI_LOG"' EXIT

if [[ "$MODE" == "claude" ]]; then
    run_claude_master ""
    if run_gates "$GATE_LOG"; then
        printf '[router] RESULT: OK via Claude Master (direct)\n'
        print_trace_footer "Claude (direct)"
        exit 0
    fi
    cat "$GATE_LOG" >&2
    exit 1
fi

for (( attempt=1; attempt<=KIMI_MAX_ATTEMPTS; attempt++ )); do
    RETRY_INPUT=""
    if (( attempt > 1 )); then
        RETRY_INPUT="$(
            {
                git status --short || true
                git diff --stat || true
                tail -n 45 "$GATE_LOG" || true
            }
        )"
    fi

    : > "$KIMI_LOG"
    KIMI_EXIT=0
    run_kimi_attempt "$attempt" "$RETRY_INPUT" 2>&1 | tee "$KIMI_LOG" || KIMI_EXIT=$?
    if (( KIMI_EXIT == 0 )) && grep -qE '^Error: (Reached max turns|Execution error)' "$KIMI_LOG"; then
        KIMI_EXIT=1
    fi

    if (( KIMI_EXIT == 0 )) && run_gates "$GATE_LOG"; then
        printf '[router] RESULT: OK via Kimi (attempt %d/%d, 0 Claude tokens used)\n' \
            "$attempt" "$KIMI_MAX_ATTEMPTS"
        print_trace_footer "Kimi (attempt $attempt/$KIMI_MAX_ATTEMPTS)"
        exit 0
    fi

    if [[ ! -s "$GATE_LOG" ]]; then
        run_gates "$GATE_LOG" || true
    fi

    if is_environment_error "$KIMI_LOG" || is_environment_error "$GATE_LOG"; then
        printf '[router] ENV ERROR detected (API/auth/toolchain/host issue). Stopping without counting Kimi attempt %d/%d or escalating to Claude.\n' \
            "$attempt" "$KIMI_MAX_ATTEMPTS" >&2
        tail -n 20 "$KIMI_LOG" >&2 || true
        exit 2
    fi

    ERR_SNIPPET="$(tail -n 15 "$GATE_LOG" 2>/dev/null || true)"
    if [[ -z "$ERR_SNIPPET" ]]; then
        ERR_SNIPPET="$(tail -n 15 "$KIMI_LOG" 2>/dev/null || true)"
    fi
    ATTEMPT_HISTORY="${ATTEMPT_HISTORY}
--- Kimi attempt $attempt/$KIMI_MAX_ATTEMPTS failed (exit=$KIMI_EXIT) ---
${ERR_SNIPPET}"

    if [[ -z "${MOONSHOT_API_KEY:-}" ]]; then
        break
    fi
done

if [[ "$MODE" == "kimi" ]]; then
    printf '[router] FAIL via Kimi after %d attempts (--coder kimi prevented fallback):\n' \
        "$KIMI_MAX_ATTEMPTS" >&2
    cat "$GATE_LOG" >&2
    exit 1
fi

printf '[router] Kimi failed after %d attempts. Escalating to Claude Master...\n' "$KIMI_MAX_ATTEMPTS"
ESCALATION_CONTEXT="$(
    {
        printf '%s\n' "$ATTEMPT_HISTORY"
        printf '\n--- Workspace state ---\n'
        git status --short || true
        git diff --stat || true
        printf '\n--- Last 45 lines of gate log ---\n'
        tail -n 45 "$GATE_LOG" || true
    }
)"
run_claude_master "$ESCALATION_CONTEXT"

if run_gates "$GATE_LOG"; then
    printf '[router] RESULT: OK via Claude Master (fallback after %d Kimi failures)\n' "$KIMI_MAX_ATTEMPTS"
    print_trace_footer "Claude (fallback after $KIMI_MAX_ATTEMPTS Kimi failures)"
    exit 0
fi

printf '[router] ERROR: local gates still failing after Claude escalation:\n' >&2
cat "$GATE_LOG" >&2
exit 1
