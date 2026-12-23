+++
id = "design-spec-0006"
title = "Ship one check script and run it in CI"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Add a single check script that runs `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the `cargo llvm-cov --workspace --all-targets --fail-under-lines 100 --fail-under-functions 100` gate, and make CI run that script; it must be the command the audit runs before calling anything done (findings 7, 5).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
