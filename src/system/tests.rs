use super::*;

fn system(json: &str) -> Result<System, String> {
    System::parse(json)
}

#[test]
fn a_minimal_system_parses() {
    let system = system(r##"{"colors": {"text/primary": "#111111"}}"##).expect("parses");
    assert!(system.has_color("text/primary"));
    assert!(!system.has_style("text/primary"));
}

#[test]
fn colours_are_validated_with_the_shared_parser() {
    for value in [
        "#fff",
        "#ffffff",
        "#ffffff80",
        "rgb(0, 0, 0)",
        "rebeccapurple",
    ] {
        let json = format!(r##"{{"colors": {{"a/b": "{value}"}}}}"##);
        assert!(system(&json).is_ok(), "{value} should be accepted");
    }
    for value in ["#fffff", "notacolour", "#zzzzzz"] {
        let json = format!(r##"{{"colors": {{"a/b": "{value}"}}}}"##);
        let err = system(&json).unwrap_err();
        assert!(err.contains("is not a colour"), "{value}: {err}");
    }
}

#[test]
fn every_problem_is_reported_at_once() {
    let json = r##"{
        "colors": {"bad": "nope", "": "#fff"},
        "typography": {"t": {"font_family": "", "font_size": 0}},
        "space": {"4": -1},
        "motion": {"duration": 0, "easing": "wobble"},
        "components": {"card": {"states": [""], "variants": []}}
    }"##;
    let errors = System::parse(json).unwrap_err();
    for needle in [
        "is not a colour",
        "empty name",
        "no font_family",
        "non-positive",
        "negative",
        "duration",
        "easing",
        "empty state",
    ] {
        assert!(errors.contains(needle), "missing `{needle}` in: {errors}");
    }
}

#[test]
fn motion_and_components_are_optional() {
    let system = system(r#"{"colors": {}}"#).expect("parses");
    assert!(system.motion.is_none());
    assert!(system.components.is_empty());
}

#[test]
fn the_repository_token_file_parses() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tokens.json");
    assert!(path.exists(), "missing fixture {}", path.display());
    System::load(&path).expect("the real token file parses");
}

#[test]
fn a_malformed_system_is_a_parse_error() {
    let err = System::parse("{not json").unwrap_err();
    assert!(err.contains("parse system"), "{err}");
}

#[test]
fn loading_a_missing_file_reports_the_path() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/absent.json");
    let err = System::load(&path).unwrap_err();
    assert!(err.contains("read "), "{err}");
    assert!(err.contains("absent.json"), "{err}");
}

#[test]
fn rejected_system_rules_are_named_one_case_per_rule() {
    let cases = [
        (
            "colour with an empty name",
            r##"{"colors": {"": "#fff"}}"##,
            "colour with an empty name",
        ),
        (
            "colour with a bad value",
            r##"{"colors": {"a/b": "notacolour"}}"##,
            "is not a colour",
        ),
        (
            "typography with an empty name",
            r#"{"typography": {" ": {"font_family": "Inter", "font_size": 16}}}"#,
            "type style with an empty name",
        ),
        (
            "typography with no family",
            r#"{"typography": {"body": {"font_family": " ", "font_size": 16}}}"#,
            "has no font_family",
        ),
        (
            "typography with a zero size",
            r#"{"typography": {"body": {"font_family": "Inter", "font_size": 0}}}"#,
            "non-positive font_size",
        ),
        (
            "typography with a negative size",
            r#"{"typography": {"body": {"font_family": "Inter", "font_size": -1}}}"#,
            "non-positive font_size",
        ),
        (
            "typography with a low weight",
            r#"{"typography": {"body": {"font_family": "Inter", "font_size": 16, "font_weight": 0}}}"#,
            "font_weight",
        ),
        (
            "typography with a high weight",
            r#"{"typography": {"body": {"font_family": "Inter", "font_size": 16, "font_weight": 1001}}}"#,
            "font_weight",
        ),
        (
            "space with a negative value",
            r#"{"space": {"4": -1}}"#,
            "is negative",
        ),
        (
            "motion with a zero duration",
            r#"{"motion": {"duration": 0}}"#,
            "duration must be positive",
        ),
        (
            "motion with an unknown easing",
            r#"{"motion": {"duration": 100, "easing": "wobble"}}"#,
            "is not one of",
        ),
        (
            "component with an empty name",
            r#"{"components": {" ": {"states": [], "variants": []}}}"#,
            "component with an empty name",
        ),
        (
            "component with an empty state",
            r#"{"components": {"card": {"states": [""], "variants": []}}}"#,
            "has an empty state",
        ),
        (
            "component with an empty variant",
            r#"{"components": {"card": {"states": [], "variants": [""]}}}"#,
            "has an empty variant",
        ),
    ];
    for (case, json, needle) in cases {
        let err = System::parse(json).unwrap_err();
        assert!(err.contains(needle), "{case}: {err}");
    }
}

#[test]
fn accepted_system_boundaries_parse() {
    let accepted = [
        r#"{"typography": {"a": {"font_family": "Inter", "font_size": 16, "font_weight": 1}}}"#,
        r#"{"typography": {"a": {"font_family": "Inter", "font_size": 16, "font_weight": 1000}}}"#,
        r#"{"space": {"4": 0}}"#,
        r#"{"motion": {"duration": 1, "easing": "linear"}}"#,
        r#"{"motion": {"duration": 1, "easing": "ease-in-out"}}"#,
        r#"{"components": {"card": {"states": ["default"], "variants": ["wide"]}}}"#,
    ];
    for json in accepted {
        assert!(System::parse(json).is_ok(), "{json}");
    }
}

#[test]
fn adversarial_non_finite_system_inputs_return_without_panicking() {
    // Finding 4: these values currently slip past validation; tightening the
    // rules belongs to design-spec-0005. Here they only have to return.
    let system = System {
        colors: BTreeMap::from([("a/b".to_string(), "#fff".to_string())]),
        typography: BTreeMap::from([(
            "body".to_string(),
            TypeStyle {
                font_family: "Inter".to_string(),
                font_size: f64::INFINITY,
                line_height: Some(f64::NAN),
                font_weight: Some(f64::NAN),
                letter_spacing: Some(f64::INFINITY),
                font_style: Some(String::new()),
            },
        )]),
        space: BTreeMap::from([
            ("nan".to_string(), f64::NAN),
            ("inf".to_string(), f64::INFINITY),
            (" ".to_string(), 1.0),
        ]),
        motion: Some(Motion {
            level: None,
            duration: f64::INFINITY,
            easing: None,
            hover: None,
        }),
        components: BTreeMap::from([(
            " ".to_string(),
            ComponentDef {
                states: vec![String::new()],
                variants: vec![String::new()],
            },
        )]),
    };
    let _ = system.validate();
}
