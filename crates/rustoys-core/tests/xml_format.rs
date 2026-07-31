use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::xml_format::XmlFormat;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    XmlFormat
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn pretty_formats_nested() {
    let out = run("<a><b>x</b><c/></a>", serde_json::Value::Null).unwrap();
    assert_eq!(out, "<a>\n  <b>x</b>\n  <c/>\n</a>");
}

#[test]
fn minify_collapses_whitespace() {
    let out = run("<a>\n  <b>x</b>\n</a>", json!({"minify": true})).unwrap();
    assert_eq!(out, "<a><b>x</b></a>");
}

#[test]
fn preserves_attributes() {
    let out = run(r#"<a id="1"><b k="v"/></a>"#, serde_json::Value::Null).unwrap();
    assert!(out.contains(r#"<a id="1">"#));
    assert!(out.contains(r#"<b k="v"/>"#));
}

#[test]
fn preserves_declaration() {
    let out = run(r#"<?xml version="1.0"?><a/>"#, serde_json::Value::Null).unwrap();
    assert!(out.starts_with(r#"<?xml version="1.0"?>"#));
}

#[test]
fn mismatched_tag_is_invalid_input() {
    let err = run("<a><b></a>", serde_json::Value::Null).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn entity_spacing_preserved() {
    let out = run("<a>Tom &amp; Jerry</a>", serde_json::Value::Null).unwrap();
    assert!(out.contains("Tom &amp; Jerry"));
}

#[test]
fn unclosed_tag_is_invalid_input() {
    let err = run("<a><b>", serde_json::Value::Null).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn deeply_nested_rejected() {
    let input = "<a>".repeat(10_000);
    let err = run(&input, serde_json::Value::Null).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn cdata_preserved() {
    let out = run("<a><![CDATA[x < y]]></a>", serde_json::Value::Null).unwrap();
    assert!(out.contains("<![CDATA[x < y]]>"));
}
