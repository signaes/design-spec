# Agent instructions for `design-spec`

The neutral document a design is carried in, in three layers:

- `System` — what the design system states (role-named colours, type styles,
  spacing, motion, declared component states).
- `Patch` / `Op` — decisions layered above it, in order, as data.
- `Case` / `Align` — the transforms every target has to agree on.

## What belongs here, and what does not

Belongs: the data model of all three layers, their validation, and the unit
policy at the measurement/render boundary.

Does not belong: measuring a page, inferring a grid, applying a patch to
geometry, rendering, Sketch, MCP, or a CLI. A patch is applied by whoever owns
the document model; this crate only says whether a patch is *legal*.

## Rules specific to this crate

- **Validation reports every problem, not the first.** A caller fixing a file
  should need one round trip, not one per error.
- **A token that is not in the system is an error, never a default.** Downstream
  code treats these names as facts.
- **Patch order is the file's order.** Never reorder, merge or de-duplicate ops;
  two `move` ops of -8px mean -16px.
- **Sizes stay `f64`.** Conversion to a renderer's `f32` happens once, in
  `units`, so a layout cannot lose precision in two places.

## Commands

- `cargo test` / `cargo fmt` / `cargo clippy --all-targets`.

## Layout

```
src/lib.rs      facade: re-exports only
src/system.rs   the system layer, plus src/system/tests.rs
src/patch.rs    the override layer, plus src/patch/tests.rs
src/text.rs     case and alignment
src/units.rs    the measurement/render boundary
```

Aim for **under ~100 lines per file**; split by idea, keep `lib.rs` a facade.

## Code

- Idiomatic, direct Rust; clear names; short functions; no speculative layers.
- Comments explain a non-obvious *why*, never narrate.
- Identifiers and comments in English.
- Errors are values; no `panic!` on input a caller can produce.

## Release policy

Forgejo (`signaes/design-spec`) is the source of truth. Publish to crates.io
once the API is boring; a public GitHub mirror follows the release.
