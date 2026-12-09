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
    if !path.exists() {
        return;
    }
    System::load(&path).expect("the real token file parses");
}
