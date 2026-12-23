+++
id = "design-spec-0009"
title = "Split the patch module and name the validation conditions"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Divide `src/patch.rs` along its real seams (ops/data, layout, token lookup, validation) and extract per-op validation helpers plus named predicate functions for the compound conditions so `Patch::validate` and `System::validate` read at one level; preserve behaviour and existing tests (findings 11, 14).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
