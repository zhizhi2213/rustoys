use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::base64_text::Base64Text;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    Base64Text
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn encode_basic() {
    let out = run("hello", serde_json::Value::Null).unwrap();
    assert_eq!(out, "aGVsbG8=");
}

#[test]
fn encode_unicode() {
    let out = run("你好", serde_json::Value::Null).unwrap();
    assert_eq!(out, "5L2g5aW9");
}

#[test]
fn encode_url_safe_no_padding() {
    // "??>" 标准字母表含 '+'，URL 安全字母表用 '-' 且无填充
    assert_eq!(run("??>", serde_json::Value::Null).unwrap(), "Pz8+");
    assert_eq!(run("??>", json!({"urlSafe": true})).unwrap(), "Pz8-");
}

#[test]
fn decode_basic() {
    let out = run("aGVsbG8=", json!({"decode": true})).unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn decode_ignores_whitespace() {
    let out = run("aGVs\nbG8=\n", json!({"decode": true})).unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn decode_url_safe() {
    let out = run("Pz8-", json!({"decode": true, "urlSafe": true})).unwrap();
    assert_eq!(out, "??>");
}

#[test]
fn decode_unpadded_standard() {
    let out = run("aGVsbG8", json!({"decode": true})).unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn decode_padded_url_safe() {
    let out = run("aGVsbG8=", json!({"decode": true, "urlSafe": true})).unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn decode_ignores_tabs_and_crlf() {
    let out = run("aGV\ts\r\nbG8=", json!({"decode": true})).unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn decode_invalid_base64_is_invalid_input() {
    let err = run("!!!", json!({"decode": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn decode_non_utf8_is_invalid_input() {
    // "/w==" 解码为 0xFF，不是合法 UTF-8
    let err = run("/w==", json!({"decode": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn empty_input_encodes_to_empty() {
    assert_eq!(run("", serde_json::Value::Null).unwrap(), "");
    assert_eq!(run("", json!({"decode": true})).unwrap(), "");
}
