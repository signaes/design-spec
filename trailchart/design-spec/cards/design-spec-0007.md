+++
id = "design-spec-0007"
title = "Clean the lint and documentation gates"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Fix the current `cargo fmt` hunks and the `collapsible_if` at `src/patch.rs:327-331`, add `#![deny(missing_docs)]` with RustDoc on every public item and field, and add `#![deny(clippy::unwrap_used)]` with a commented test-only override where needed (findings 8, 9, 10).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
