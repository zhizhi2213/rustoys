use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::jwt_decode::JwtDecode;

const SAMPLE: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";

fn run(text: &str) -> Result<String, ToolError> {
    JwtDecode
        .run(ToolInput { text: text.into(), options: serde_json::Value::Null })
        .map(|o| o.text)
}

#[test]
fn decodes_sample_token_header_and_payload() {
    let out = run(SAMPLE).unwrap();
    assert!(out.starts_with("Header:"), "output was: {out}");
    assert!(out.contains("\"alg\": \"HS256\""), "output was: {out}");
    assert!(out.contains("John Doe"), "output was: {out}");
}

#[test]
fn shows_time_claims() {
    let out = run(SAMPLE).unwrap();
    assert!(out.contains("iat: 2018-01-18 01:30:22 UTC"), "output was: {out}");
}

#[test]
fn signature_present_note() {
    let out = run(SAMPLE).unwrap();
    assert!(out.contains("签名: 已附带（未验证）"), "output was: {out}");
}

#[test]
fn empty_signature_note() {
    let mut parts = SAMPLE.split('.');
    let h = parts.next().unwrap();
    let p = parts.next().unwrap();
    let token = format!("{h}.{p}.");
    let out = run(&token).unwrap();
    assert!(out.contains("签名: 空（未验证）"), "output was: {out}");
}

#[test]
fn wrong_segment_count_rejected() {
    let err = run("onlyonepart").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
    let err = run("a.b.c.d").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn invalid_base64_rejected() {
    let err = run("!!!.???.sig").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn non_json_payload_rejected() {
    // "aGVsbG8" 解码为 "hello"，不是合法 JSON
    let err = run("aGVsbG8.aGVsbG8.sig").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn trims_surrounding_whitespace() {
    let token = format!("  \n{SAMPLE}\n  ");
    let out = run(&token).unwrap();
    assert!(out.contains("John Doe"), "output was: {out}");
}
