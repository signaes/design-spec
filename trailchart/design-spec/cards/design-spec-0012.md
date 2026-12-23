+++
id = "design-spec-0012"
title = "Put the filesystem at the edge of `System` loading"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Move the file read in `System::load` (`src/system.rs:74-78`) to an edge module or the consumer while keeping `System::parse` pure, or document a deliberate exception in the module docs if the convenience method must stay (finding 18).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
