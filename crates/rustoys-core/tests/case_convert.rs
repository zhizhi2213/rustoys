use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::case_convert::CaseConvert;

fn run(text: &str) -> Result<String, ToolError> {
    CaseConvert
        .run(ToolInput { text: text.into(), options: serde_json::Value::Null })
        .map(|o| o.text)
}

#[test]
fn phrase_all_styles() {
    let out = run("hello world example").unwrap();
    assert_eq!(
        out,
        "camelCase: helloWorldExample\n\
         PascalCase: HelloWorldExample\n\
         snake_case: hello_world_example\n\
         SCREAMING_SNAKE: HELLO_WORLD_EXAMPLE\n\
         kebab-case: hello-world-example\n\
         Title Case: Hello World Example"
    );
}

#[test]
fn from_snake_case() {
    let out = run("user_login_count").unwrap();
    assert!(out.contains("camelCase: userLoginCount"));
    assert!(out.contains("kebab-case: user-login-count"));
}

#[test]
fn from_pascal_case() {
    let out = run("HttpServerError").unwrap();
    assert!(out.contains("snake_case: http_server_error"));
}

#[test]
fn whitespace_trimmed() {
    let out = run("  hello world  ").unwrap();
    assert!(out.contains("camelCase: helloWorld"));
}

#[test]
fn empty_is_invalid_input() {
    let err = run("   ").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn symbols_only_is_invalid_input() {
    let err = run("!!! ---").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn multiline_treated_as_single_phrase() {
    let out = run("hello world\nfoo bar").unwrap();
    assert!(out.contains("camelCase: helloWorldFooBar"));
}

#[test]
fn digits_mixed_with_words() {
    let out = run("user2 name").unwrap();
    assert!(out.contains("snake_case: user2_name"));
}
