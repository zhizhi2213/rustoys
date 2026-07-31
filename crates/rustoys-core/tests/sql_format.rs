use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::sql_format::SqlFormat;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    SqlFormat
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn uppercases_keywords_by_default() {
    let out = run("select id from users where age > 18", serde_json::Value::Null).unwrap();
    assert!(out.contains("SELECT"));
    assert!(out.contains("FROM"));
    assert!(out.contains("WHERE"));
}

#[test]
fn multiline_indented_output() {
    let out = run("select id, name from users", serde_json::Value::Null).unwrap();
    assert!(out.contains('\n'));
}

#[test]
fn uppercase_false_keeps_lowercase() {
    let out = run("select id from users", json!({"uppercase": false})).unwrap();
    assert!(out.contains("select"));
    assert!(!out.contains("SELECT"));
}

#[test]
fn wrong_option_type_is_invalid_input() {
    let err = run("select 1", json!({"uppercase": "yes"})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
