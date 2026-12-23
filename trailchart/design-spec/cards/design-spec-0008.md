+++
id = "design-spec-0008"
title = "Fill the test matrix and reach the coverage floor"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Replace the silent early return in `src/system/tests.rs:65-70`, add named rejected cases in tables for every validation rule that currently has none, feed the adversarial non-finite/empty inputs from finding 4, and bring `cargo llvm-cov` to 100% lines and functions per RUST-15 (findings 5, 6).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
