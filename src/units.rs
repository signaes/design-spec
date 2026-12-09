//! Where measurement meets rendering.
//!
//! A page is measured in `f64`: browser rectangles, grid arithmetic and diff
//! tolerances all live there, and rounding twice is how a layout drifts. A
//! renderer takes `f32`. The conversion happens here, once, so the rule is a
//! function instead of a convention.

/// A measured value becoming a rendered one.
pub fn to_render(measured: f64) -> f32 {
    measured as f32
}

/// A rendered value read back into the measurement domain.
pub fn to_measure(rendered: f32) -> f64 {
    f64::from(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_pixels_survive_the_boundary() {
        for value in [0.0, 1.0, 24.0, 336.0, 1440.0] {
            assert_eq!(to_measure(to_render(value)), value, "{value}");
        }
    }

    #[test]
    fn sub_pixel_values_round_trip_as_far_as_f32_allows() {
        // f32 has ~7 significant digits; the point is that the error is stated,
        // not that it is zero.
        let value = 1_234.567_890_123;
        let round_trip = to_measure(to_render(value));
        assert!((round_trip - value).abs() < 0.001, "{round_trip}");
    }
}
