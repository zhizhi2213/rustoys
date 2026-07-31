use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::json_format::JsonFormat;
use serde_json::json;

fn input(text: &str, options: serde_json::Value) -> ToolInput {
    ToolInput { text: text.to_string(), options }
}

#[test]
fn pretty_prints_json() {
    let out = JsonFormat.run(input(r#"{"a":1,"b":[2,3]}"#, json!({}))).unwrap();
    assert_eq!(out.text, "{\n  \"a\": 1,\n  \"b\": [\n    2,\n    3\n  ]\n}");
}

#[test]
fn minifies_json_when_option_set() {
    let out = JsonFormat.run(input("{ \"a\" : 1 }", json!({"minify": true}))).unwrap();
    assert_eq!(out.text, r#"{"a":1}"#);
}

#[test]
fn preserves_object_key_order() {
    let out = JsonFormat.run(input(r#"{"b":1,"a":2}"#, json!({"minify": true}))).unwrap();
    assert_eq!(out.text, r#"{"b":1,"a":2}"#);
}

#[test]
fn null_options_use_defaults() {
    let out = JsonFormat.run(input("[1]", serde_json::Value::Null)).unwrap();
    assert_eq!(out.text, "[\n  1\n]");
}

#[test]
fn rejects_wrongly_typed_option() {
    let err = JsonFormat.run(input("[1]", json!({"minify": "yes"}))).unwrap_err();
    match err {
        ToolError::InvalidInput(msg) => assert!(msg.contains("invalid options"), "msg: {msg}"),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn rejects_unknown_option_key() {
    let err = JsonFormat.run(input("[1]", json!({"minfy": true}))).unwrap_err();
    match err {
        ToolError::InvalidInput(msg) => assert!(msg.contains("invalid options"), "msg: {msg}"),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn reports_error_position_for_invalid_json() {
    let err = JsonFormat.run(input("{ \"a\": }", json!({}))).unwrap_err();
    match err {
        ToolError::InvalidInput(msg) => assert!(msg.contains("line 1"), "msg: {msg}"),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
