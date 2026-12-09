//! The override layer: decisions a designer makes on top of the system.
//!
//! A patch is data — an ordered list of choices that sits above the resolved
//! design: move this card up 8px, recolour that label, drop that rule. It
//! serializes, replays and reviews like a diff. Applying it needs a document
//! model, which lives in the consumer; validating it only needs the [`System`],
//! which lives here.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::system::System;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum Op {
    /// Translate a layer, in page pixels.
    Move { target: String, dx: f64, dy: f64 },
    /// Set one or both dimensions.
    Resize {
        target: String,
        #[serde(default)]
        width: Option<f64>,
        #[serde(default)]
        height: Option<f64>,
    },
    /// Replace a text layer's content.
    Text { target: String, value: String },
    /// Recolour with a token from the design system.
    Recolor { target: String, color: String },
    /// Swap the text style for another token.
    Restyle { target: String, style: String },
    /// Remove the layer.
    Remove { target: String },
    /// Move the layer in the z-order.
    Order { target: String, index: usize },
}

impl Op {
    /// The layer this op names.
    pub fn target(&self) -> &str {
        match self {
            Op::Move { target, .. }
            | Op::Resize { target, .. }
            | Op::Text { target, .. }
            | Op::Recolor { target, .. }
            | Op::Restyle { target, .. }
            | Op::Remove { target }
            | Op::Order { target, .. } => target,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    #[serde(default = "one")]
    pub version: u32,
    pub ops: Vec<Op>,
}

fn one() -> u32 {
    1
}

impl Patch {
    pub fn parse(raw: &str) -> Result<Patch, String> {
        serde_json::from_str(raw).map_err(|err| format!("parse patch: {err}"))
    }

    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Every op must name a layer and, where it names a token, a token the
    /// system defines. Order is the file's order and is not second-guessed.
    pub fn validate(&self, system: &System) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        if self.version != 1 {
            errors.push(format!("patch version {} is not supported", self.version));
        }
        for (index, op) in self.ops.iter().enumerate() {
            if op.target().trim().is_empty() {
                errors.push(format!("op {index} has an empty target"));
            }
            match op {
                Op::Recolor { color, .. } if !system.has_color(color) => {
                    errors.push(format!("op {index} recolours with unknown token `{color}`"));
                }
                Op::Restyle { style, .. } if !system.has_style(style) => {
                    errors.push(format!("op {index} restyles with unknown token `{style}`"));
                }
                Op::Resize { width, height, .. } => {
                    if width.is_some_and(|w| w <= 0.0) || height.is_some_and(|h| h <= 0.0) {
                        errors.push(format!("op {index} resizes to a non-positive size"));
                    }
                }
                Op::Move { dx, dy, .. } if !dx.is_finite() || !dy.is_finite() => {
                    errors.push(format!("op {index} moves by a non-finite amount"));
                }
                _ => {}
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[cfg(test)]
mod tests;
