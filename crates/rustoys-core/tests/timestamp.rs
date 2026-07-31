use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::timestamp::Timestamp;

fn run(text: &str) -> Result<String, ToolError> {
    Timestamp
        .run(ToolInput { text: text.into(), options: serde_json::Value::Null })
        .map(|o| o.text)
}

#[test]
fn seconds_to_date() {
    let out = run("1700000000").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
    assert!(out.contains("Unix 毫秒: 1700000000000"));
    assert!(out.contains("UTC: 2023-11-14 22:13:20"));
}

#[test]
fn milliseconds_detected() {
    let out = run("1700000000000").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
    assert!(out.contains("UTC: 2023-11-14 22:13:20"));
}

#[test]
fn negative_seconds_before_epoch() {
    let out = run("-86400").unwrap();
    assert!(out.contains("UTC: 1969-12-31 00:00:00"));
}

#[test]
fn rfc3339_to_timestamp() {
    let out = run("2023-11-14T22:13:20+00:00").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
}

#[test]
fn rfc3339_with_offset() {
    let out = run("2023-11-15T06:13:20+08:00").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
}

#[test]
fn unparseable_is_invalid_input() {
    let err = run("not a date").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn out_of_range_is_invalid_input() {
    let err = run("99999999999999999").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn i64_min_does_not_panic() {
    let err = run("-9223372036854775808").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn local_datetime_format_parses() {
    let out = run("2023-11-14 22:13:20").unwrap();
    assert!(out.contains("Unix 秒: "));
}

#[test]
fn date_only_format_parses() {
    let out = run("2023-11-14").unwrap();
    assert!(out.contains("Unix 秒: "));
}

#[test]
fn threshold_below_is_seconds() {
    let out = run("999999999999").unwrap();
    assert!(out.contains("Unix 秒: 999999999999"));
}

#[test]
fn threshold_at_is_milliseconds() {
    let out = run("1000000000000").unwrap();
    assert!(out.contains("Unix 秒: 1000000000"));
}
