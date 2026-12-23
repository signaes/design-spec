#!/usr/bin/env bash
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"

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

if [ "$failed" -ne 0 ]; then
    printf 'check: at least one part failed\n'
    exit 1
fi

printf 'check: all parts passed\n'
