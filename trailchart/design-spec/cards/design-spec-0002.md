+++
id = "design-spec-0002"
title = "Move serialization onto wire types"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Remove `serde` derives and format attributes from the domain types (`System`, `TypeStyle`, `Motion`, `ComponentDef`, `Kind`, `Edge`, `Axis`, `Op`, `Patch`, `Layout`), add private wire parse/emit types at the edge that convert to and from the domain, keep the existing JSON shape and round-trip tests, and settle the absent-field semantics from the GEN-03 questions (findings 1, 16).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
