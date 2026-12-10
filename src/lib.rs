//! The neutral document a design is carried in.
//!
//! Three layers, each serializable and deterministic:
//!
//! - [`System`] — what the design system states: role-named colours, type
//!   styles, spacing, motion, declared component states.
//! - [`Patch`] / [`Op`] — decisions layered above it, in order: move this up 8px,
//!   recolour that label, drop that rule. Data, not code.
//! - [`Case`] / [`Align`] — the small transforms every target has to agree on.
//!
//! Measurements are `f64`; render targets take `f32`. [`units`] is the one place
//! that converts, so the boundary is a single function rather than a habit.

#![forbid(unsafe_code)]

pub mod units;

mod patch;
mod system;
mod text;

pub use patch::{Axis, Edge, Kind, Layout, Op, Patch};
pub use system::{ComponentDef, Motion, System, TypeStyle};
pub use text::{Align, Case};
