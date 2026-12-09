//! The system layer: what the design system states, as data.
//!
//! Nothing here knows about a page, a renderer or a file beyond the JSON it is
//! read from. Validation is strict because every consumer downstream treats these
//! names as facts: a colour the system does not define is an error, not a default.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// One text style, in the units the system was written in.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TypeStyle {
    pub font_family: String,
    pub font_size: f64,
    #[serde(default)]
    pub line_height: Option<f64>,
    #[serde(default)]
    pub font_weight: Option<f64>,
    #[serde(default)]
    pub letter_spacing: Option<f64>,
    #[serde(default)]
    pub font_style: Option<String>,
}

/// Interaction timing. Declared, not measured, unless a capture fills it.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Motion {
    #[serde(default)]
    pub level: Option<String>,
    pub duration: f64,
    #[serde(default)]
    pub easing: Option<String>,
    #[serde(default)]
    pub hover: Option<String>,
}

/// A component's states and variants, declared by hand.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ComponentDef {
    #[serde(default)]
    pub states: Vec<String>,
    #[serde(default)]
    pub variants: Vec<String>,
}

/// The whole system, as one serializable value.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct System {
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
    #[serde(default)]
    pub typography: BTreeMap<String, TypeStyle>,
    #[serde(default)]
    pub space: BTreeMap<String, f64>,
    #[serde(default)]
    pub motion: Option<Motion>,
    #[serde(default)]
    pub components: BTreeMap<String, ComponentDef>,
}

/// The easings a declared motion may name.
const EASINGS: &[&str] = &[
    "linear",
    "ease",
    "ease-in",
    "ease-out",
    "ease-in-out",
    "spring",
];

impl System {
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|err| format!("read {}: {err}", path.display()))?;
        System::parse(&raw)
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        let system: System =
            serde_json::from_str(raw).map_err(|err| format!("parse system: {err}"))?;
        system.validate().map_err(|errors| errors.join("; "))?;
        Ok(system)
    }

    /// Every problem at once, so a caller can report the whole file.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        for (name, value) in &self.colors {
            if name.trim().is_empty() {
                errors.push("colour with an empty name".into());
                continue;
            }
            if tokens_color::Color::parse(value).is_err() {
                errors.push(format!("colour `{name}` is not a colour: {value}"));
            }
        }
        for (name, style) in &self.typography {
            if name.trim().is_empty() {
                errors.push("type style with an empty name".into());
            }
            if style.font_family.trim().is_empty() {
                errors.push(format!("type `{name}` has no font_family"));
            }
            if style.font_size <= 0.0 || style.font_size.is_nan() {
                errors.push(format!("type `{name}` has a non-positive font_size"));
            }
            if let Some(weight) = style.font_weight
                && !(1.0..=1000.0).contains(&weight)
            {
                errors.push(format!("type `{name}` has font_weight {weight}"));
            }
        }
        for (name, value) in &self.space {
            if *value < 0.0 {
                errors.push(format!("space `{name}` is negative"));
            }
        }
        if let Some(motion) = &self.motion {
            if motion.duration <= 0.0 || motion.duration.is_nan() {
                errors.push("motion.duration must be positive".into());
            }
            if let Some(easing) = &motion.easing
                && !EASINGS.contains(&easing.as_str())
            {
                errors.push(format!(
                    "motion.easing `{easing}` is not one of {EASINGS:?}"
                ));
            }
        }
        for (name, component) in &self.components {
            if name.trim().is_empty() {
                errors.push("component with an empty name".into());
            }
            if component.states.iter().any(|state| state.trim().is_empty()) {
                errors.push(format!("component `{name}` has an empty state"));
            }
            if component
                .variants
                .iter()
                .any(|variant| variant.trim().is_empty())
            {
                errors.push(format!("component `{name}` has an empty variant"));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// True when the system defines this colour token.
    pub fn has_color(&self, token: &str) -> bool {
        self.colors.contains_key(token)
    }

    /// True when the system defines this text style token.
    pub fn has_style(&self, token: &str) -> bool {
        self.typography.contains_key(token)
    }
}

#[cfg(test)]
mod tests;
