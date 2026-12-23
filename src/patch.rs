//! The override layer: decisions a designer makes on top of the system.
//!
//! A patch is data — an ordered list of choices that sits above the resolved
//! design: move this card up 8px, recolour that label, drop that rule, add a
//! caption, align these three. It serializes, replays and reviews like a diff.
//! Applying it needs a document model, which lives in the consumer; validating
//! it only needs the [`System`], which lives here.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::system::System;

/// What an `insert` creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A filled rectangle: a rule, a plate, a surface.
    Rect,
    /// A run of text, styled by a token.
    Text,
    /// An image referenced by path.
    Image,
}

/// The edge an `align` lines its targets up on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
    /// Equal distance from the left and right of the group's bounds.
    CenterX,
    /// Equal distance from the top and bottom of the group's bounds.
    CenterY,
}

/// The direction a set of layers runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    /// Left to right.
    X,
    /// Top to bottom.
    Y,
}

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
    /// Create a layer above the page, described in the system's vocabulary.
    Insert {
        name: String,
        kind: Kind,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        image: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fill: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<String>,
        /// Where it lands in the z-order; the top when omitted.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
    },
    /// Copy a layer, optionally renaming it and offsetting the copy.
    Duplicate {
        target: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default)]
        dx: f64,
        #[serde(default)]
        dy: f64,
    },
    /// Hide the layer without removing it.
    Hide { target: String },
    /// Show a hidden layer.
    Show { target: String },
    /// Replace the image a layer draws.
    SetImage { target: String, image: String },
    /// Line a set of layers up on one edge of the set's bounds.
    Align { targets: Vec<String>, edge: Edge },
    /// Group a set of layers under one name.
    Group { targets: Vec<String>, name: String },
    /// Space a set evenly along an axis, `gap` apart, starting where the first
    /// of them starts.
    Distribute {
        targets: Vec<String>,
        axis: Axis,
        gap: f64,
    },
    /// Exchange the positions of two layers, leaving their sizes alone.
    Swap { a: String, b: String },
    /// Move an existing layer into a group that already exists.
    Reparent { target: String, parent: String },
    /// Dissolve a group, leaving its members where they are.
    Ungroup { target: String },
    /// Break a text layer in two at a word.
    ///
    /// The break is given, never measured: this tool has no type metrics, and a
    /// guess at where a line would wrap is the one thing a deterministic patch
    /// cannot do. The word must occur exactly once and not at the start. The
    /// second line is placed one layer height below the first — for a single-line
    /// text layer, its own height is its leading — so the two sit as a wrapped
    /// line would.
    Split {
        target: String,
        /// The word the second line starts with.
        at: String,
        /// The name the second line becomes. Required: the tool does not invent
        /// names, because every later patch has to be able to name the layer.
        name: String,
        /// How far below the first line the second one sits — the style's line
        /// height. Required, because this tool holds no type metrics: the
        /// document's own frame height is the glyph run, not the leading, and the
        /// two differ.
        leading: f64,
    },
    /// Join a second text layer into the first, one space between them.
    Join { target: String, other: String },
}

impl Op {
    /// The single layer this op names, when it names one.
    ///
    /// `insert` names the layer it creates, and `align`/`group` name a set, so
    /// both answer `None` here and are read through [`Op::targets`].
    pub fn target(&self) -> Option<&str> {
        match self {
            Op::Move { target, .. }
            | Op::Resize { target, .. }
            | Op::Text { target, .. }
            | Op::Recolor { target, .. }
            | Op::Restyle { target, .. }
            | Op::Remove { target }
            | Op::Order { target, .. }
            | Op::Duplicate { target, .. }
            | Op::Hide { target }
            | Op::Show { target }
            | Op::SetImage { target, .. }
            | Op::Split { target, .. }
            | Op::Ungroup { target } => Some(target),
            Op::Reparent { target, .. } => Some(target),
            Op::Insert { .. }
            | Op::Align { .. }
            | Op::Group { .. }
            | Op::Distribute { .. }
            | Op::Swap { .. }
            | Op::Join { .. } => None,
        }
    }

    /// Every existing layer the op refers to. Empty for `insert`, which refers
    /// only to the name it is about to create.
    pub fn targets(&self) -> Vec<&str> {
        match self {
            Op::Align { targets, .. }
            | Op::Group { targets, .. }
            | Op::Distribute { targets, .. } => targets.iter().map(String::as_str).collect(),
            Op::Swap { a, b }
            | Op::Join {
                target: a,
                other: b,
            } => {
                vec![a.as_str(), b.as_str()]
            }
            Op::Insert { .. } => Vec::new(),
            other => other.target().into_iter().collect(),
        }
    }

    /// Whether the op brings a new layer into being.
    pub fn creates(&self) -> bool {
        matches!(self, Op::Insert { .. } | Op::Split { .. })
    }

    /// The tokens this op depends on, each with the field it came from, so a
    /// checker can report both without matching on the op again.
    fn tokens(&self) -> Vec<(TokenKind, &'static str, &str)> {
        let mut out = Vec::new();
        match self {
            Op::Recolor { color, .. } => out.push((TokenKind::Color, "color", color.as_str())),
            Op::Restyle { style, .. } => out.push((TokenKind::Style, "style", style.as_str())),
            Op::Insert {
                fill, color, style, ..
            } => {
                if let Some(fill) = fill {
                    out.push((TokenKind::Color, "fill", fill.as_str()));
                }
                if let Some(color) = color {
                    out.push((TokenKind::Color, "color", color.as_str()));
                }
                if let Some(style) = style {
                    out.push((TokenKind::Style, "style", style.as_str()));
                }
            }
            _ => {}
        }
        out
    }
}

/// Which namespace a token belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Color,
    Style,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    #[serde(default = "one")]
    pub version: u32,
    pub ops: Vec<Op>,
    /// The layout the page is re-derived with before any op runs.
    ///
    /// A patch moves boxes; a layout change re-derives them, and the two cannot be
    /// one op — moving a column does not move its contents with it. So a patch may
    /// state the layout, and the tool reflows the page first, then applies the ops
    /// to what came out. Absent means "as the page states it".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
}

/// The parameters a page's layout is a function of, each optional so a patch can
/// change one without restating the others.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Layout {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gutter: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margin: Option<f64>,
}

impl Layout {
    /// Whether the layout asks for nothing, in which case the page is used as it
    /// states itself.
    pub fn is_empty(&self) -> bool {
        self.columns.is_none() && self.gutter.is_none() && self.margin.is_none()
    }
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

    /// Every op must name at least one layer, and every token it names must exist.
    /// Order is the file's order and is not second-guessed.
    pub fn validate(&self, system: &System) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        if self.version != 1 {
            errors.push(format!("patch version {} is not supported", self.version));
        }
        // A layout has to be a layout: zero columns or a negative margin is not a
        // reflow, it is a page with nothing in it.
        if let Some(layout) = &self.layout {
            if layout.columns == Some(0) {
                errors.push("the layout asks for zero columns".to_string());
            }
            if layout.gutter.is_some_and(|g| !g.is_finite() || g < 0.0) {
                errors.push("the layout asks for a negative or non-finite gutter".to_string());
            }
            if layout.margin.is_some_and(|m| !m.is_finite() || m < 0.0) {
                errors.push("the layout asks for a negative or non-finite margin".to_string());
            }
        }
        for (index, op) in self.ops.iter().enumerate() {
            // A split has to name both halves: the break word, and the layer the
            // second line becomes, so a later patch can address it.
            if let Op::Split {
                at, name, leading, ..
            } = op
            {
                if !(leading.is_finite() && *leading > 0.0) {
                    errors.push(format!(
                        "op {} places the second line at no distance",
                        index + 1
                    ));
                }
                if at.trim().is_empty() {
                    errors.push(format!("op {} splits at nothing", index + 1));
                }
                if name.trim().is_empty() {
                    errors.push(format!(
                        "op {} does not name the line it creates",
                        index + 1
                    ));
                }
            }
            if let Op::Join { target, other } = op
                && target == other
            {
                errors.push(format!("op {} joins `{target}` to itself", index + 1));
            }
            let targets = op.targets();
            if targets.is_empty() && !op.creates() {
                errors.push(format!("op {index} names no layer"));
            }
            for target in &targets {
                if target.trim().is_empty() {
                    errors.push(format!("op {index} has an empty target"));
                }
            }
            self.check_tokens(index, op, system, &mut errors);
            match op {
                Op::Resize { width, height, .. } => {
                    if width.is_some_and(|w| w <= 0.0) || height.is_some_and(|h| h <= 0.0) {
                        errors.push(format!("op {index} resizes to a non-positive size"));
                    }
                }
                Op::Move { dx, dy, .. } | Op::Duplicate { dx, dy, .. } => {
                    if !dx.is_finite() || !dy.is_finite() {
                        errors.push(format!("op {index} offsets by a non-finite amount"));
                    }
                }
                Op::Insert {
                    name,
                    kind,
                    width,
                    height,
                    text,
                    image,
                    ..
                } => {
                    if name.trim().is_empty() {
                        errors.push(format!("op {index} inserts a layer with no name"));
                    }
                    if *width <= 0.0 || *height <= 0.0 {
                        errors.push(format!("op {index} inserts a non-positive size"));
                    }
                    if *kind == Kind::Text && text.is_none() {
                        errors.push(format!("op {index} inserts a text layer with no text"));
                    }
                    if *kind == Kind::Image && image.is_none() {
                        errors.push(format!("op {index} inserts an image with no path"));
                    }
                }
                Op::SetImage { image, .. } if image.trim().is_empty() => {
                    errors.push(format!("op {index} sets an empty image path"));
                }
                Op::Group { name, .. } if name.trim().is_empty() => {
                    errors.push(format!("op {index} groups under an empty name"));
                }
                Op::Distribute { targets, gap, .. } => {
                    if targets.len() < 2 {
                        errors.push(format!("op {index} distributes fewer than two layers"));
                    }
                    if !gap.is_finite() {
                        errors.push(format!("op {index} distributes with a non-finite gap"));
                    }
                }
                Op::Swap { a, b } if a == b => {
                    errors.push(format!("op {index} swaps `{a}` with itself"));
                }
                Op::Reparent { parent, .. } if parent.trim().is_empty() => {
                    errors.push(format!("op {index} reparents into an unnamed group"));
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

    fn check_tokens(&self, index: usize, op: &Op, system: &System, errors: &mut Vec<String>) {
        for (kind, field, token) in op.tokens() {
            let known = match kind {
                TokenKind::Color => system.has_color(token),
                TokenKind::Style => system.has_style(token),
            };
            if !known {
                errors.push(format!("op {index} {field} uses unknown token `{token}`"));
            }
        }
    }
}

#[cfg(test)]
mod tests;
