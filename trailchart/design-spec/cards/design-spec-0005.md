+++
id = "design-spec-0005"
title = "Complete validation and unify op numbering"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Add the missing empty/negative/finite checks across `System` and `Patch` (space names and NaN, typography `line_height`/`letter_spacing`, `Resize`/`Insert` NaN and infinity, `Insert` x/y and text/image fields, `Duplicate` names), report the colour-value error even when the name is empty, and use one op numbering scheme in every error message (finding 4).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
