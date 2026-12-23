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
    let targets: Vec<&str> = patch.ops.iter().filter_map(Op::target).collect();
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

#[test]
fn the_new_ops_round_trip() {
    let original = patch(serde_json::json!({"version": 1, "ops": [
        {"op": "insert", "name": "caption", "kind": "text", "x": 0, "y": 0,
         "width": 200, "height": 20, "text": "Hi", "style": "body/m", "color": "text/primary"},
        {"op": "duplicate", "target": "card", "name": "card 2", "dx": 360, "dy": 0},
        {"op": "hide", "target": "card"},
        {"op": "show", "target": "card"},
        {"op": "set-image", "target": "card", "image": "b.png"},
        {"op": "align", "targets": ["a", "b"], "edge": "center-y"},
        {"op": "group", "targets": ["a", "b"], "name": "row"}
    ]}));
    let again = Patch::parse(&original.to_json().to_string()).expect("parses");
    assert_eq!(again, original);
    assert_eq!(again.ops.len(), 7);
}

#[test]
fn a_created_layer_is_not_a_target_but_a_set_is() {
    let ops = patch(serde_json::json!({"ops": [
        {"op": "insert", "name": "x", "kind": "rect", "x": 0, "y": 0, "width": 1, "height": 1},
        {"op": "align", "targets": ["a", "b"], "edge": "left"}
    ]}))
    .ops;
    assert!(ops[0].target().is_none());
    assert!(ops[0].creates());
    assert_eq!(ops[1].targets(), vec!["a", "b"]);
    assert!(!ops[1].creates());
}

#[test]
fn an_insert_must_describe_a_layer_it_can_draw() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "insert", "name": "", "kind": "rect", "x": 0, "y": 0, "width": 10, "height": 10},
        {"op": "insert", "name": "t", "kind": "text", "x": 0, "y": 0, "width": 10, "height": 10},
        {"op": "insert", "name": "i", "kind": "image", "x": 0, "y": 0, "width": 10, "height": 10},
        {"op": "insert", "name": "z", "kind": "rect", "x": 0, "y": 0, "width": 0, "height": 10}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert!(errors.iter().any(|e| e.contains("no name")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("no text")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("no path")), "{errors:?}");
    assert!(
        errors.iter().any(|e| e.contains("non-positive")),
        "{errors:?}"
    );
}

#[test]
fn a_token_a_new_layer_names_is_checked_too() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "insert", "name": "plate", "kind": "rect", "x": 0, "y": 0,
         "width": 10, "height": 10, "fill": "ghost/ink"},
        {"op": "insert", "name": "cap", "kind": "text", "x": 0, "y": 0,
         "width": 10, "height": 10, "text": "x", "style": "ghost/body", "color": "text/primary"}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert!(errors.iter().any(|e| e.contains("ghost/ink")), "{errors:?}");
    assert!(
        errors.iter().any(|e| e.contains("ghost/body")),
        "{errors:?}"
    );
}

#[test]
fn a_set_op_with_no_members_is_refused() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "align", "targets": [], "edge": "top"},
        {"op": "group", "targets": ["a"], "name": ""}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("names no layer")),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|e| e.contains("empty name")),
        "{errors:?}"
    );
}

#[test]
fn reparenting_and_ungrouping_round_trip() {
    let original = patch(serde_json::json!({"ops": [
        {"op": "reparent", "target": "cap", "parent": "row"},
        {"op": "ungroup", "target": "row"}
    ]}));
    let again = Patch::parse(&original.to_json().to_string()).expect("parses");
    assert_eq!(again, original);
    assert_eq!(again.ops[0].target(), Some("cap"));
    assert_eq!(again.ops[1].target(), Some("row"));
}

#[test]
fn a_reparent_into_an_unnamed_group_is_refused() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "reparent", "target": "cap", "parent": "  "}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("unnamed group")),
        "{errors:?}"
    );
}

#[test]
fn distribute_and_swap_round_trip() {
    let original = patch(serde_json::json!({"ops": [
        {"op": "distribute", "targets": ["a", "b", "c"], "axis": "y", "gap": 16},
        {"op": "swap", "a": "card", "b": "caption"}
    ]}));
    let again = Patch::parse(&original.to_json().to_string()).expect("parses");
    assert_eq!(again, original);
    assert_eq!(again.ops[0].targets(), vec!["a", "b", "c"]);
    assert_eq!(again.ops[1].targets(), vec!["card", "caption"]);
    assert!(again.ops[0].target().is_none());
}

#[test]
fn distributing_fewer_than_two_layers_is_refused() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "distribute", "targets": ["a"], "axis": "x", "gap": 8}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("fewer than two")),
        "{errors:?}"
    );
}

#[test]
fn swapping_a_layer_with_itself_is_refused() {
    let errors = patch(serde_json::json!({"ops": [
        {"op": "swap", "a": "card", "b": "card"}
    ]}))
    .validate(&system())
    .unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("with itself")),
        "{errors:?}"
    );
}

#[test]
fn a_patch_may_state_the_layout_it_applies_to() {
    let raw = r#"{"version": 1, "layout": {"columns": 2, "gutter": 24},
                  "ops": [{"op": "move", "target": "card", "dx": 0, "dy": 8}]}"#;
    let parsed = Patch::parse(raw).expect("a patch with a layout parses");
    let layout = parsed.layout.expect("the layout survives");
    assert_eq!(layout.columns, Some(2));
    assert_eq!(layout.gutter, Some(24.0));
    assert_eq!(layout.margin, None, "unstated fields stay unstated");
    // And it round-trips: a patch is data that replays.
    let again = Patch::parse(&serde_json::to_string(&parsed).unwrap()).expect("re-parses");
    assert_eq!(again.layout, parsed.layout);
}

#[test]
fn a_layout_that_is_not_a_layout_is_refused() {
    let errors = patch(serde_json::json!({
        "layout": {"columns": 0},
        "ops": [{"op": "move", "target": "card", "dx": 0, "dy": 1}]
    }))
    .validate(&system())
    .unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("zero columns")),
        "{errors:?}"
    );

    let errors = patch(serde_json::json!({
        "layout": {"gutter": -4},
        "ops": [{"op": "move", "target": "card", "dx": 0, "dy": 1}]
    }))
    .validate(&system())
    .unwrap_err();
    assert!(errors.iter().any(|e| e.contains("gutter")), "{errors:?}");
}

#[test]
fn a_split_names_both_halves() {
    // The break word and the new layer's name are both required: one says where the
    // line breaks, the other is how every later patch addresses the second line.
    let ok = patch(serde_json::json!({
        "ops": [{"op": "split", "target": "title", "at": "Collection", "name": "title/2", "leading": 25}]
    }));
    assert!(
        ok.validate(&system()).is_ok(),
        "{:?}",
        ok.validate(&system())
    );
    assert!(ok.ops[0].creates(), "a split brings a layer into being");

    let nameless = patch(serde_json::json!({
        "ops": [{"op": "split", "target": "title", "at": "Collection", "name": "", "leading": 25}]
    }));
    let errors = nameless.validate(&system()).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("does not name")),
        "{errors:?}"
    );

    let at_nothing = patch(serde_json::json!({
        "ops": [{"op": "split", "target": "title", "at": " ", "name": "title/2", "leading": 25}]
    }));
    let errors = at_nothing.validate(&system()).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("splits at nothing")),
        "{errors:?}"
    );

    // The second line needs a distance: the tool has no metrics to invent one.
    let no_leading = patch(serde_json::json!({
        "ops": [{"op": "split", "target": "title", "at": "Collection", "name": "title/2", "leading": 0}]
    }));
    let errors = no_leading.validate(&system()).unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("at no distance")),
        "{errors:?}"
    );
}

#[test]
fn a_join_may_not_join_a_layer_to_itself() {
    let errors = patch(serde_json::json!({
        "ops": [{"op": "join", "target": "title", "other": "title"}]
    }))
    .validate(&system())
    .unwrap_err();
    assert!(errors.iter().any(|e| e.contains("to itself")), "{errors:?}");
}
