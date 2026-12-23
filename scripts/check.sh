#!/usr/bin/env bash
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"

# GEN-19/RUST-15: line and function coverage is a gate. The documented floor is 100%.
COVERAGE_FLOOR=100

failed=0

run_part() {
    local name="$1"
    shift
    if "$@"; then
        printf '[%s] ok\n' "$name"
    else
        printf '[%s] FAILED\n' "$name"
        failed=1
    fi
}

run_part fmt cargo fmt --all -- --check
run_part clippy cargo clippy --workspace --all-targets -- -D warnings
run_part test cargo test --workspace
run_part coverage cargo llvm-cov --workspace --all-targets \
    --fail-under-lines "$COVERAGE_FLOOR" \
    --fail-under-functions "$COVERAGE_FLOOR"

if [ "$failed" -ne 0 ]; then
    printf 'check: at least one part failed\n'
    exit 1
fi

printf 'check: all parts passed\n'
