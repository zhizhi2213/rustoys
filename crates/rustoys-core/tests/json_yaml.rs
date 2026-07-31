use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::json_yaml::JsonYaml;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    JsonYaml
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn json_to_yaml_basic() {
    let out = run(r#"{"name":"rustoys","count":2}"#, serde_json::Value::Null).unwrap();
    assert_eq!(out, "name: rustoys\ncount: 2\n");
}

#[test]
fn json_to_yaml_preserves_key_order() {
    let out = run(r#"{"z":1,"a":2,"m":3}"#, serde_json::Value::Null).unwrap();
    assert_eq!(out, "z: 1\na: 2\nm: 3\n");
}

#[test]
fn yaml_to_json_basic() {
    let out = run("name: rustoys\ncount: 2\n", json!({"yamlToJson": true})).unwrap();
    assert_eq!(out, "{\n  \"name\": \"rustoys\",\n  \"count\": 2\n}");
}

#[test]
fn yaml_to_json_nested_list() {
    let out = run("items:\n  - 1\n  - 2\n", json!({"yamlToJson": true})).unwrap();
    assert_eq!(out, "{\n  \"items\": [\n    1,\n    2\n  ]\n}");
}

#[test]
fn invalid_json_is_invalid_input() {
    let err = run("{broken", serde_json::Value::Null).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn invalid_yaml_is_invalid_input() {
    let err = run("a: [unclosed", json!({"yamlToJson": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
