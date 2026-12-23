+++
id = "design-spec-0004"
title = "Return typed errors and keep emit fallible"
state = "idle"
created = "2026-12-23T11:34:12Z"
+++

Replace `Result<T, String>` and `Result<(), Vec<String>>` with a crate error type that carries context and source, stop flattening validation errors with `join`, make `to_json` return a `Result` instead of `Value::Null`, and validate the patch version/count at parse time (finding 3).

Evidence: design-spec-0001 (trailchart/design-spec/cards/design-spec-0001.md) - principles audit findings referenced above.
