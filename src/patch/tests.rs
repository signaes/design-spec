use super::*;

fn system() -> System {
    System::parse(
        r##"{"colors": {"text/primary": "#111111"}, "typography": {"body/m": {"font_family": "Inter", "font_size": 16}}}"##,
    )
    .expect("system")
}

fn patch(json: Value) -> Patch {
    Patch::parse(&json.to_string()).expect("patch parses")
}

#[test]
fn a_patch_round_trips_through_json() {
    let original = patch(serde_json::json!({"version": 1, "ops": [
        {"op": "move", "target": "card", "dx": 0, "dy": -8},
        {"op": "text", "target": "cap", "value": "B"},
        {"op": "remove", "target": "rule"}
    ]}));
    let again = Patch::parse(&original.to_json().to_string()).expect("parses");
    assert_eq!(again, original);
    assert_eq!(again.ops.len(), 3);
}

#[test]
fn ops_keep_their_order() {
    let patch = patch(serde_json::json!({"ops": [
        {"op": "move", "target": "a", "dx": 0, "dy": -8},
        {"op": "move", "target": "a", "dx": 0, "dy": -8},
        {"op": "resize", "target": "a", "width": 10}
    ]}));
    let targets: Vec<&str> = patch.ops.iter().map(Op::target).collect();
    assert_eq!(targets, vec!["a", "a", "a"]);
    assert!(matches!(patch.ops[1], Op::Move { dy, .. } if dy == -8.0));
}

#[test]
fn an_unknown_op_is_a_parse_error() {
    assert!(Patch::parse(r#"{"ops": [{"op": "explode", "target": "a"}]}"#).is_err());
}

#[test]
fn tokens_are_checked_against_the_system() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "recolor", "target": "a", "color": "nope/ink"},
        {"op": "restyle", "target": "a", "style": "nope/body"},
        {"op": "recolor", "target": "a", "color": "text/primary"}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].contains("unknown token `nope/ink`"), "{errors:?}");
    assert!(
        errors[1].contains("unknown token `nope/body`"),
        "{errors:?}"
    );
}

#[test]
fn geometry_is_checked() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "resize", "target": "a", "width": 0},
        {"op": "move", "target": "a", "dx": 0, "dy": 8},
        {"op": "resize", "target": "", "height": 4}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("non-positive")));
    assert!(errors.iter().any(|e| e.contains("empty target")));
}

#[test]
fn an_unsupported_version_is_reported() {
    let errors = patch(serde_json::json!({"version": 7, "ops": []}))
        .validate(&system())
        .unwrap_err();
    assert!(errors[0].contains("not supported"), "{errors:?}");
}
