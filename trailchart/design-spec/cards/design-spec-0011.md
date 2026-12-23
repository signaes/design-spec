+++
id = "design-spec-0011"
title = "Move inline tests beside their modules"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Move the test modules in `src/text.rs:59-81` and `src/units.rs:18-37` into `src/text/tests.rs` and `src/units/tests.rs`, matching the layout used for `patch` and `system` (finding 12).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
