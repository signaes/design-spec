+++
id = "design-spec-0008"
title = "Fill the test matrix and reach the coverage floor"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Replace the silent early return in `src/system/tests.rs:65-70`, add named rejected cases in tables for every validation rule that currently has none, feed the adversarial non-finite/empty inputs from finding 4, and bring `cargo llvm-cov` to 100% lines and functions per RUST-15 (findings 5, 6).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.

## Coverage before and after

Measured with `cargo llvm-cov --workspace --all-targets --summary-only` at the start of this card (commit `9ddf2b7`, 29 tests):

- Total: 93.86% lines (277 lines, 17 missed), 88.89% functions (36 functions, 4 missed).
- `src/patch.rs`: 93.15% lines, 86.67% functions.
- `src/system.rs`: 90.79% lines, 80.00% functions.
- `src/text.rs` and `src/units.rs`: 100% lines and functions.

After filling the matrix and replacing the silent fixture return (40 tests):

- Total: 100.00% lines (277 lines, 0 missed), 100.00% functions (36 functions, 0 missed), regions 100.00%.
- Every file: 100% lines and functions.

No line needed an exclusion or unreachable justification: all 17 missed lines were validation and error paths reachable through the existing API (`System::load` read error, `System::parse` malformed JSON, empty typography/component names, `font_weight` range, bad layout margin, non-finite move/duplicate offsets, empty `set-image` path, non-finite distribute gap) and are now asserted by named cases.

`./scripts/check.sh` now includes a coverage part with `COVERAGE_FLOOR=100` for lines and functions.
