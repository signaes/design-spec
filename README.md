# design-spec

The neutral document a design is carried in: `System`, `Patch`/`Op`, and the
small transforms (`Case`, `Align`) every target must agree on.

The point of a neutral layer is that the emitters stop re-inventing semantics:

- Sketch writes a frame offset,
- CSS writes a `transform`,
- SwiftUI writes `.offset`,
- Compose writes `Modifier.offset`,

and all four read the same `Op::Move`.

Verify with `./scripts/check.sh` (fmt, clippy `-D warnings`, tests).

Status: `0.1.0`. `System` and `Patch` are here; `Page`/`Node` still live in
the authoring tool until the typed authoring vocabulary and the neutral document
are separated.
