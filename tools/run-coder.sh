#!/usr/bin/env bash
set -euo pipefail

usage() {
    printf 'Usage: ./tools/run-coder.sh <docs/plans/NNN.md> [--coder auto|kimi|deepseek|deepseek-auto|claude] [--model MODEL] [--turns N] [--budget USD] [--effort LEVEL]\n' >&2
}

PLAN_FILE="${1:-}"
if [[ -z "$PLAN_FILE" || ! -f "$PLAN_FILE" ]]; then
    usage
    exit 1
fi
shift

MODE="auto"
MODEL_OVERRIDE=""
TURNS_OVERRIDE=""
BUDGET_OVERRIDE=""
EFFORT_OVERRIDE=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --coder)
            [[ $# -ge 2 ]] || { usage; exit 1; }
            MODE="$2"
            shift 2
            ;;
        --model)
            [[ $# -ge 2 ]] || { usage; exit 1; }
            MODEL_OVERRIDE="$2"
            shift 2
            ;;
        --turns)
            [[ $# -ge 2 ]] || { usage; exit 1; }
            TURNS_OVERRIDE="$2"
            shift 2
            ;;
        --budget)
            [[ $# -ge 2 ]] || { usage; exit 1; }
            BUDGET_OVERRIDE="$2"
            shift 2
            ;;
        --effort)
            [[ $# -ge 2 ]] || { usage; exit 1; }
            EFFORT_OVERRIDE="$2"
            shift 2
            ;;
        *)
            printf '[router] Unknown option: %s\n' "$1" >&2
            usage
            exit 1
            ;;
    esac
done

case "$MODE" in
    auto|kimi|deepseek|deepseek-auto|claude) ;;
    *)
        printf '[router] Unknown --coder mode: %s\n' "$MODE" >&2
        usage
        exit 1
        ;;
esac

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

KIMI_ENV_FILE="${KIMI_ENV_FILE:-$HOME/.config/orion/kimi.env}"
DEEPSEEK_ENV_FILE="${DEEPSEEK_ENV_FILE:-$HOME/.config/orion/deepseek.env}"
START_TS="$(date +%s)"

load_kimi_env() {
    [[ -f "$KIMI_ENV_FILE" ]] || return 0
    local key val
    while IFS= read -r -d '' key && IFS= read -r -d '' val; do
        if [[ -n "$val" && -z "${!key:-}" ]]; then
            printf -v "$key" '%s' "$val"
        fi
    done < <(
        (
            set +u
            unset ANTHROPIC_BASE_URL ANTHROPIC_AUTH_TOKEN ANTHROPIC_MODEL
            unset MOONSHOT_API_KEY KIMI_BASE_URL KIMI_MODEL KIMI_MAX_TURNS KIMI_EFFORT KIMI_MAX_ATTEMPTS
            # shellcheck disable=SC1090
            source "$KIMI_ENV_FILE"
            printf '%s\0%s\0' \
                MOONSHOT_API_KEY "${MOONSHOT_API_KEY:-${ANTHROPIC_AUTH_TOKEN:-}}" \
                KIMI_BASE_URL "${KIMI_BASE_URL:-${ANTHROPIC_BASE_URL:-}}" \
                KIMI_MODEL "${KIMI_MODEL:-${ANTHROPIC_MODEL:-}}" \
                KIMI_MAX_TURNS "${KIMI_MAX_TURNS:-}" \
                KIMI_EFFORT "${KIMI_EFFORT:-}" \
                KIMI_MAX_ATTEMPTS "${KIMI_MAX_ATTEMPTS:-}"
        )
    )
}

load_deepseek_env() {
    [[ -f "$DEEPSEEK_ENV_FILE" ]] || return 0
    local key val
    while IFS= read -r -d '' key && IFS= read -r -d '' val; do
        if [[ -n "$val" && -z "${!key:-}" ]]; then
            printf -v "$key" '%s' "$val"
        fi
    done < <(
        (
            set +u
            unset ANTHROPIC_BASE_URL ANTHROPIC_AUTH_TOKEN ANTHROPIC_MODEL
            unset DEEPSEEK_API_KEY DEEPSEEK_BASE_URL DEEPSEEK_MODEL DEEPSEEK_MAX_TURNS DEEPSEEK_EFFORT DEEPSEEK_MAX_ATTEMPTS DEEPSEEK_API_TIMEOUT_MS
            # shellcheck disable=SC1090
            source "$DEEPSEEK_ENV_FILE"
            printf '%s\0%s\0' \
                DEEPSEEK_API_KEY "${DEEPSEEK_API_KEY:-${ANTHROPIC_AUTH_TOKEN:-}}" \
                DEEPSEEK_BASE_URL "${DEEPSEEK_BASE_URL:-${ANTHROPIC_BASE_URL:-}}" \
                DEEPSEEK_MODEL "${DEEPSEEK_MODEL:-${ANTHROPIC_MODEL:-}}" \
                DEEPSEEK_MAX_TURNS "${DEEPSEEK_MAX_TURNS:-}" \
                DEEPSEEK_EFFORT "${DEEPSEEK_EFFORT:-}" \
                DEEPSEEK_MAX_ATTEMPTS "${DEEPSEEK_MAX_ATTEMPTS:-}" \
                DEEPSEEK_API_TIMEOUT_MS "${DEEPSEEK_API_TIMEOUT_MS:-}"
        )
    )
}

case "$MODE" in
    auto|kimi) load_kimi_env ;;
    deepseek) load_deepseek_env ;;
    deepseek-auto)
        load_deepseek_env
        load_kimi_env
        ;;
esac

KIMI_BASE_URL="${KIMI_BASE_URL:-https://api.moonshot.ai/anthropic}"
KIMI_MODEL="${KIMI_MODEL:-kimi-k3.1-pro}"
if [[ -n "$MODEL_OVERRIDE" && ( "$MODE" == "auto" || "$MODE" == "kimi" ) ]]; then
    KIMI_MODEL="$MODEL_OVERRIDE"
fi
KIMI_MODEL="${KIMI_MODEL%\[1m\]}"
KIMI_TURNS="${TURNS_OVERRIDE:-${KIMI_MAX_TURNS:-12}}"
KIMI_EFFORT_LVL="${EFFORT_OVERRIDE:-${KIMI_EFFORT:-medium}}"
KIMI_MAX_ATTEMPTS="${KIMI_MAX_ATTEMPTS:-5}"
KIMI_FALLBACK_ATTEMPTS="${KIMI_FALLBACK_ATTEMPTS:-3}"

DEEPSEEK_BASE_URL="${DEEPSEEK_BASE_URL:-https://api.deepseek.com/anthropic}"
DEEPSEEK_MODEL="${DEEPSEEK_MODEL:-deepseek-flash}"
if [[ -n "$MODEL_OVERRIDE" && ( "$MODE" == "deepseek" || "$MODE" == "deepseek-auto" ) ]]; then
    DEEPSEEK_MODEL="$MODEL_OVERRIDE"
fi
DEEPSEEK_TURNS="${TURNS_OVERRIDE:-${DEEPSEEK_MAX_TURNS:-12}}"
DEEPSEEK_EFFORT_LVL="${EFFORT_OVERRIDE:-${DEEPSEEK_EFFORT:-medium}}"
DEEPSEEK_MAX_ATTEMPTS="${DEEPSEEK_MAX_ATTEMPTS:-4}"
DEEPSEEK_TIMEOUT_MS="${DEEPSEEK_API_TIMEOUT_MS:-600000}"

CLAUDE_MODEL="${CLAUDE_MODEL:-sonnet}"
if [[ -n "$MODEL_OVERRIDE" && "$MODE" == "claude" ]]; then
    CLAUDE_MODEL="$MODEL_OVERRIDE"
fi
CLAUDE_TURNS="${TURNS_OVERRIDE:-${CLAUDE_MAX_TURNS:-12}}"
CLAUDE_EFFORT_LVL="${EFFORT_OVERRIDE:-${CLAUDE_EFFORT:-high}}"
CLAUDE_BUDGET="${BUDGET_OVERRIDE:-${CLAUDE_MAX_BUDGET_USD:-1.50}}"

BUILTIN_TOOLS="Read,Edit,Write,Bash"
ALLOWED_TOOLS="Read,Edit,Write,Bash(./tools/check-gates.sh),Bash(./tools/check-lines.sh),Bash(cargo:*),Bash(make:*),Bash(luac:*),Bash(git status:*),Bash(git diff:*),Bash(git add:*),Bash(git rm:*),Bash(git commit:*),Bash(mkdir:*),Bash(chmod:*)"
DISALLOWED_TOOLS="Bash(git push:*),Bash(git reset:*),Bash(git commit --amend:*),Bash(sudo:*)"

run_gates() {
    local err_file="$1"
    : > "$err_file"
    ./tools/check-gates.sh >> "$err_file" 2>&1
}

build_tier1_prompt() {
    local attempt="$1"
    local max_attempts="$2"
    local retry_context="${3:-}"
    if [[ -n "$retry_context" ]]; then
        printf 'Fix the previous failed attempt for %s (attempt %s/%s) strictly following CLAUDE.md.\nNever delete/weaken existing tests and never amend previous commits.\n\nExact gate failure and workspace state:\n%s' \
            "$PLAN_FILE" "$attempt" "$max_attempts" "$retry_context"
    else
        printf 'Implement the plan in %s strictly following CLAUDE.md.' "$PLAN_FILE"
    fi
}

run_kimi_attempt() {
    local attempt="$1"
    local max_attempts="$2"
    local retry_context="${3:-}"
    if [[ -z "${MOONSHOT_API_KEY:-}" ]]; then
        printf '[router] MOONSHOT_API_KEY is not set; skipping Kimi.\n' >&2
        return 1
    fi

    printf '[router] Tier 1 -> Kimi attempt %d/%d (%s, effort=%s, max_turns=%s)...\n' \
        "$attempt" "$max_attempts" "$KIMI_MODEL" "$KIMI_EFFORT_LVL" "$KIMI_TURNS"

    local prompt
    prompt="$(build_tier1_prompt "$attempt" "$max_attempts" "$retry_context")"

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

run_deepseek_attempt() {
    local attempt="$1"
    local max_attempts="$2"
    local retry_context="${3:-}"

    printf '[router] Tier 1 -> DeepSeek attempt %d/%d (%s, effort=%s, max_turns=%s)...\n' \
        "$attempt" "$max_attempts" "$DEEPSEEK_MODEL" "$DEEPSEEK_EFFORT_LVL" "$DEEPSEEK_TURNS"

    local prompt
    prompt="$(build_tier1_prompt "$attempt" "$max_attempts" "$retry_context")"

    env -u ANTHROPIC_API_KEY \
        ANTHROPIC_BASE_URL="$DEEPSEEK_BASE_URL" \
        ANTHROPIC_AUTH_TOKEN="$DEEPSEEK_API_KEY" \
        ANTHROPIC_MODEL="$DEEPSEEK_MODEL" \
        ANTHROPIC_DEFAULT_OPUS_MODEL="$DEEPSEEK_MODEL" \
        ANTHROPIC_DEFAULT_SONNET_MODEL="$DEEPSEEK_MODEL" \
        ANTHROPIC_DEFAULT_HAIKU_MODEL="$DEEPSEEK_MODEL" \
        CLAUDE_CODE_SUBAGENT_MODEL="$DEEPSEEK_MODEL" \
        API_TIMEOUT_MS="$DEEPSEEK_TIMEOUT_MS" \
        CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 \
        claude -p "$prompt" \
        --effort "$DEEPSEEK_EFFORT_LVL" \
        --tools "$BUILTIN_TOOLS" \
        --allowedTools "$ALLOWED_TOOLS" \
        --disallowedTools "$DISALLOWED_TOOLS" \
        --strict-mcp-config \
        --disable-slash-commands \
        --no-session-persistence \
        --no-chrome \
        --max-turns "$DEEPSEEK_TURNS" \
        --output-format text
}

run_claude_master() {
    local extra_context="${1:-}"
    local source_label="${2:-Tier 1}"
    printf '[router] Tier 2 -> Claude Master (%s, effort=%s, max_turns=%s, max_budget=$%s)...\n' \
        "$CLAUDE_MODEL" "$CLAUDE_EFFORT_LVL" "$CLAUDE_TURNS" "$CLAUDE_BUDGET"

    local prompt="Implement or fix the plan in $PLAN_FILE strictly following CLAUDE.md. Preserve all previous commits for traceability."
    if [[ -n "$extra_context" ]]; then
        prompt="$prompt

${source_label} escalation trace and failure details:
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
    local model_label="$2"
    local commit_info elapsed
    commit_info="$(git log -1 --oneline 2>/dev/null || echo 'no-commit')"
    elapsed="$(( $(date +%s) - START_TS ))"
    printf '[trace] coder=%s | model=%s | duration=%ss | plan=%s | head_commit=%s\n' \
        "$coder_label" "$model_label" "$elapsed" "$PLAN_FILE" "$commit_info"
}

check_environment() {
    if ! command -v claude >/dev/null 2>&1; then
        printf '[router] ENV ERROR: claude CLI not found in PATH. Fix environment before retrying (no attempt counted).\n' >&2
        exit 2
    fi
    if [[ -f Cargo.toml ]]; then
        if ! command -v cargo >/dev/null 2>&1 || ! cargo --version >/dev/null 2>&1; then
            printf '[router] ENV ERROR: cargo/rustup default toolchain is not configured (try: rustup default stable). No attempt counted.\n' >&2
            exit 2
        fi
    fi
}

is_environment_error() {
    local log_file="$1"
    grep -qE "API Error: (401|402|403|404)|invalid_authentication_error|resource_not_found_error|EAI_AGAIN|Can't reach the API server|no default toolchain configured|could not write settings file|Read-only file system" "$log_file" 2>/dev/null
}

check_environment

GATE_LOG="$(mktemp)"
CODER_LOG="$(mktemp)"
ATTEMPT_HISTORY=""
trap 'rm -f "$GATE_LOG" "$CODER_LOG"' EXIT

if [[ "$MODE" == "claude" ]]; then
    : > "$CODER_LOG"
    CLAUDE_EXIT=0
    run_claude_master "" "Claude" 2>&1 | tee "$CODER_LOG" || CLAUDE_EXIT=$?
    if (( CLAUDE_EXIT == 0 )) && grep -qE '^Error: (Reached max turns|Execution error)' "$CODER_LOG"; then
        CLAUDE_EXIT=1
    fi
    if is_environment_error "$CODER_LOG"; then
        printf '[router] ENV ERROR detected during Claude Master run (API/network/auth/host issue).\n' >&2
        tail -n 20 "$CODER_LOG" >&2 || true
        exit 2
    fi
    if (( CLAUDE_EXIT == 0 )) && run_gates "$GATE_LOG"; then
        printf '[router] RESULT: OK via Claude Master (direct)\n'
        print_trace_footer "Claude (direct)" "$CLAUDE_MODEL"
        exit 0
    fi
    if [[ ! -s "$GATE_LOG" ]]; then
        run_gates "$GATE_LOG" || true
    fi
    if is_environment_error "$GATE_LOG"; then
        printf '[router] ENV ERROR detected during local gates.\n' >&2
        tail -n 20 "$GATE_LOG" >&2 || true
        exit 2
    fi
    cat "$GATE_LOG" >&2
    exit 1
fi

run_tier_loop() {
    local provider="$1"
    local label="$2"
    local model="$3"
    local max_attempts="$4"
    local carry_context="${5:-0}"
    local trace_suffix="${6:-}"

    local attempt retry_input tier_exit err_snippet
    for (( attempt=1; attempt<=max_attempts; attempt++ )); do
        retry_input=""
        if (( attempt > 1 || carry_context == 1 )); then
            retry_input="$(
                {
                    if (( carry_context == 1 && attempt == 1 )) && [[ -n "$ATTEMPT_HISTORY" ]]; then
                        printf '%s\n\n' "$ATTEMPT_HISTORY"
                    fi
                    git status --short || true
                    git diff --stat || true
                    tail -n 45 "$GATE_LOG" || true
                }
            )"
        fi

        : > "$CODER_LOG"
        : > "$GATE_LOG"
        tier_exit=0
        if [[ "$provider" == "deepseek" ]]; then
            run_deepseek_attempt "$attempt" "$max_attempts" "$retry_input" 2>&1 | tee "$CODER_LOG" || tier_exit=$?
        else
            run_kimi_attempt "$attempt" "$max_attempts" "$retry_input" 2>&1 | tee "$CODER_LOG" || tier_exit=$?
        fi
        if (( tier_exit == 0 )) && grep -qE '^Error: (Reached max turns|Execution error)' "$CODER_LOG"; then
            tier_exit=1
        fi

        if is_environment_error "$CODER_LOG"; then
            printf '[router] ENV ERROR detected (API/network/auth/host issue). Stopping without counting %s attempt %d/%d or escalating.\n' \
                "$label" "$attempt" "$max_attempts" >&2
            tail -n 20 "$CODER_LOG" >&2 || true
            exit 2
        fi

        if (( tier_exit == 0 )) && run_gates "$GATE_LOG"; then
            printf '[router] RESULT: OK via %s (attempt %d/%d%s, 0 Claude tokens used)\n' \
                "$label" "$attempt" "$max_attempts" "$trace_suffix"
            print_trace_footer "$label (attempt $attempt/$max_attempts$trace_suffix)" "$model"
            exit 0
        fi

        if [[ ! -s "$GATE_LOG" ]]; then
            run_gates "$GATE_LOG" || true
        fi

        if is_environment_error "$GATE_LOG"; then
            printf '[router] ENV ERROR detected during local gates (toolchain/host issue). Stopping without counting %s attempt %d/%d or escalating.\n' \
                "$label" "$attempt" "$max_attempts" >&2
            tail -n 20 "$GATE_LOG" >&2 || true
            exit 2
        fi

        err_snippet="$(tail -n 15 "$GATE_LOG" 2>/dev/null || true)"
        if [[ -z "$err_snippet" ]]; then
            err_snippet="$(tail -n 15 "$CODER_LOG" 2>/dev/null || true)"
        fi
        ATTEMPT_HISTORY="${ATTEMPT_HISTORY}
--- ${label} attempt $attempt/$max_attempts failed (exit=$tier_exit) ---
${err_snippet}"

        if [[ "$provider" == "kimi" && -z "${MOONSHOT_API_KEY:-}" ]]; then
            break
        fi
    done
    return 1
}

case "$MODE" in
    auto)
        run_tier_loop "kimi" "Kimi" "$KIMI_MODEL" "$KIMI_MAX_ATTEMPTS" 0 "" || true
        ESCALATION_LABEL="Kimi"
        ESCALATION_SUMMARY="$KIMI_MAX_ATTEMPTS Kimi failures"
        ;;
    kimi)
        if [[ -z "${MOONSHOT_API_KEY:-}" ]]; then
            printf '[router] ENV ERROR: MOONSHOT_API_KEY is not set (configure %s). No attempt counted.\n' "$KIMI_ENV_FILE" >&2
            exit 2
        fi
        run_tier_loop "kimi" "Kimi" "$KIMI_MODEL" "$KIMI_MAX_ATTEMPTS" 0 "" || {
            printf '[router] FAIL via Kimi after %d attempts (--coder kimi prevented fallback):\n' \
                "$KIMI_MAX_ATTEMPTS" >&2
            cat "$GATE_LOG" >&2
            exit 1
        }
        ;;
    deepseek)
        if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
            printf '[router] ENV ERROR: DEEPSEEK_API_KEY is not set (configure %s). No attempt counted.\n' "$DEEPSEEK_ENV_FILE" >&2
            exit 2
        fi
        run_tier_loop "deepseek" "DeepSeek" "$DEEPSEEK_MODEL" "$DEEPSEEK_MAX_ATTEMPTS" 0 "" || {
            printf '[router] FAIL via DeepSeek after %d attempts (--coder deepseek prevented fallback):\n' \
                "$DEEPSEEK_MAX_ATTEMPTS" >&2
            cat "$GATE_LOG" >&2
            exit 1
        }
        ;;
    deepseek-auto)
        if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
            printf '[router] ENV ERROR: DEEPSEEK_API_KEY is not set (configure %s). Aborting without escalating.\n' "$DEEPSEEK_ENV_FILE" >&2
            exit 2
        fi
        run_tier_loop "deepseek" "DeepSeek" "$DEEPSEEK_MODEL" "$DEEPSEEK_MAX_ATTEMPTS" 0 "" || true
        printf '[router] DeepSeek failed after %d attempts. Falling back to Kimi (%d attempts)...\n' \
            "$DEEPSEEK_MAX_ATTEMPTS" "$KIMI_FALLBACK_ATTEMPTS"
        run_tier_loop "kimi" "Kimi" "$KIMI_MODEL" "$KIMI_FALLBACK_ATTEMPTS" 1 " after $DEEPSEEK_MAX_ATTEMPTS DeepSeek failures" || true
        ESCALATION_LABEL="DeepSeek + Kimi"
        ESCALATION_SUMMARY="$DEEPSEEK_MAX_ATTEMPTS DeepSeek + $KIMI_FALLBACK_ATTEMPTS Kimi failures"
        ;;
esac

printf '[router] %s failed (%s). Escalating to Claude Master...\n' \
    "$ESCALATION_LABEL" "$ESCALATION_SUMMARY"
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

: > "$CODER_LOG"
CLAUDE_EXIT=0
run_claude_master "$ESCALATION_CONTEXT" "$ESCALATION_LABEL" 2>&1 | tee "$CODER_LOG" || CLAUDE_EXIT=$?
if (( CLAUDE_EXIT == 0 )) && grep -qE '^Error: (Reached max turns|Execution error)' "$CODER_LOG"; then
    CLAUDE_EXIT=1
fi
if is_environment_error "$CODER_LOG"; then
    printf '[router] ENV ERROR detected during Claude Master fallback (API/network/auth/host issue).\n' >&2
    tail -n 20 "$CODER_LOG" >&2 || true
    exit 2
fi

if (( CLAUDE_EXIT == 0 )) && run_gates "$GATE_LOG"; then
    printf '[router] RESULT: OK via Claude Master (fallback after %s)\n' "$ESCALATION_SUMMARY"
    print_trace_footer "Claude (fallback after $ESCALATION_SUMMARY)" "$CLAUDE_MODEL"
    exit 0
fi

if [[ ! -s "$GATE_LOG" ]]; then
    run_gates "$GATE_LOG" || true
fi
printf '[router] ERROR: local gates still failing after Claude escalation:\n' >&2
cat "$GATE_LOG" >&2
exit 1
