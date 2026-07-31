use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::number_base::NumberBase;

fn run(text: &str) -> Result<String, ToolError> {
    NumberBase
        .run(ToolInput { text: text.into(), options: serde_json::Value::Null })
        .map(|o| o.text)
}

#[test]
fn decimal_input() {
    let out = run("255").unwrap();
    assert_eq!(out, "十进制: 255\n十六进制: 0xFF\n八进制: 0o377\n二进制: 0b11111111");
}

#[test]
fn hex_input_with_prefix() {
    let out = run("0xff").unwrap();
    assert!(out.contains("十进制: 255"));
}

#[test]
fn binary_input() {
    let out = run("0b1010").unwrap();
    assert!(out.contains("十进制: 10"));
}

#[test]
fn octal_input() {
    let out = run("0o17").unwrap();
    assert!(out.contains("十进制: 15"));
}

#[test]
fn zero_works() {
    let out = run("0").unwrap();
    assert!(out.contains("二进制: 0b0"));
}

#[test]
fn invalid_digits_error() {
    let err = run("12abc").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn negative_is_invalid_input() {
    let err = run("-5").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
