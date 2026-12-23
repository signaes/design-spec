+++
id = "design-spec-0010"
title = "Flatten nested conditionals and space the blocks"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Rewrite the nested `if`/`if let` chains listed in finding 13 as early returns, collapsed let-chains, or named predicates, and add the missing blank lines before blocks across the source files per GEN-16 (findings 13, 15).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
