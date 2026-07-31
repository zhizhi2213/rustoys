use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::html_entity::HtmlEntity;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    HtmlEntity
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn encode_five_special_characters() {
    assert_eq!(
        run(r#"<div class="a">&'"#, serde_json::Value::Null).unwrap(),
        "&lt;div class=&quot;a&quot;&gt;&amp;&#39;"
    );
}

#[test]
fn encode_ampersand_first_no_double_escape() {
    assert_eq!(run("&lt;", serde_json::Value::Null).unwrap(), "&amp;lt;");
}

#[test]
fn encode_plain_text_unchanged() {
    assert_eq!(
        run("普通文本 plain text 123", serde_json::Value::Null).unwrap(),
        "普通文本 plain text 123"
    );
}

#[test]
fn decode_named_entities() {
    assert_eq!(
        run("&lt;div&gt;&amp;&quot;&#39;", json!({"decode": true})).unwrap(),
        r#"<div>&"'"#
    );
}

#[test]
fn decode_numeric_entities() {
    assert_eq!(run("&#20320;&#x597D;", json!({"decode": true})).unwrap(), "你好");
}

#[test]
fn decode_nbsp() {
    assert_eq!(run("a&nbsp;b", json!({"decode": true})).unwrap(), "a\u{a0}b");
}

#[test]
fn decode_unknown_entity_kept() {
    assert_eq!(run("&xyz;", json!({"decode": true})).unwrap(), "&xyz;");
}

#[test]
fn roundtrip() {
    let original = r#"<a href="x?a=1&b=2">it's 中文</a>"#;
    let encoded = run(original, serde_json::Value::Null).unwrap();
    assert_eq!(run(&encoded, json!({"decode": true})).unwrap(), original);
}
