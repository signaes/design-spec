//! The transforms a renderer must agree on: case and horizontal alignment.

/// A case transform the source applies in CSS rather than in the copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    Upper,
    Lower,
}

impl Case {
    /// The text as it should be drawn.
    pub fn apply(self, text: &str) -> String {
        match self {
            Case::Upper => text.to_uppercase(),
            Case::Lower => text.to_lowercase(),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Case::Upper => "uppercase",
            Case::Lower => "lowercase",
        }
    }

    pub fn from_name(value: &str) -> Option<Case> {
        match value {
            "uppercase" | "upper" => Some(Case::Upper),
            "lowercase" | "lower" => Some(Case::Lower),
            _ => None,
        }
    }
}

/// Horizontal alignment inside a text box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

impl Align {
    pub fn as_str(self) -> &'static str {
        match self {
            Align::Left => "left",
            Align::Center => "center",
        }
    }

    pub fn from_name(value: &str) -> Option<Align> {
        match value {
            "left" => Some(Align::Left),
            "center" => Some(Align::Center),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_transforms_the_whole_string() {
        assert_eq!(Case::Upper.apply("Stage 001"), "STAGE 001");
        assert_eq!(Case::Lower.apply("STAGE 001"), "stage 001");
        assert_eq!(Case::Upper.apply(""), "");
    }

    #[test]
    fn case_and_align_round_trip_through_their_names() {
        for case in [Case::Upper, Case::Lower] {
            assert_eq!(Case::from_name(case.as_str()), Some(case));
        }
        for align in [Align::Left, Align::Center] {
            assert_eq!(Align::from_name(align.as_str()), Some(align));
        }
        assert_eq!(Case::from_name("none"), None);
        assert_eq!(Align::from_name("justify"), None);
    }
}
