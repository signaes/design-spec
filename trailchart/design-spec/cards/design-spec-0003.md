+++
id = "design-spec-0003"
title = "Make invalid states unrepresentable and constructible only through validation"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Introduce newtypes for layer and token identifiers, replace `Op::Insert`'s `kind` plus independent options with per-kind enum data, make domain fields private with validating constructors, and make `Patch::parse` validate structure at the boundary; decide the unit-newtype question before changing the numeric fields (finding 2).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
