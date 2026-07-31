use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::url_codec::UrlCodec;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    UrlCodec
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn encode_space_as_percent20() {
    assert_eq!(run("hello world", serde_json::Value::Null).unwrap(), "hello%20world");
}

#[test]
fn encode_keeps_unreserved() {
    assert_eq!(run("a-b_c.d~e", serde_json::Value::Null).unwrap(), "a-b_c.d~e");
}

#[test]
fn encode_reserved_characters() {
    assert_eq!(
        run("a/b?c=d&e", serde_json::Value::Null).unwrap(),
        "a%2Fb%3Fc%3Dd%26e"
    );
}

#[test]
fn encode_unicode() {
    assert_eq!(run("你好", serde_json::Value::Null).unwrap(), "%E4%BD%A0%E5%A5%BD");
}

#[test]
fn decode_basic() {
    assert_eq!(run("hello%20world", json!({"decode": true})).unwrap(), "hello world");
}

#[test]
fn decode_unicode() {
    assert_eq!(run("%E4%BD%A0%E5%A5%BD", json!({"decode": true})).unwrap(), "你好");
}

#[test]
fn decode_keeps_plus_sign() {
    assert_eq!(run("a+b", json!({"decode": true})).unwrap(), "a+b");
}

#[test]
fn decode_invalid_utf8_is_invalid_input() {
    let err = run("%FF", json!({"decode": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn roundtrip() {
    let original = "中文 path/to?q=1&x=~";
    let encoded = run(original, serde_json::Value::Null).unwrap();
    assert_eq!(run(&encoded, json!({"decode": true})).unwrap(), original);
}
