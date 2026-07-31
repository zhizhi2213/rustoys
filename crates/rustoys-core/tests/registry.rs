use rustoys_core::registry::{self, ToolInput};
use serde_json::json;
use std::collections::HashSet;

#[test]
fn find_tool_returns_none_for_unknown_id() {
    assert!(registry::find_tool("no-such-tool").is_none());
}

#[test]
fn find_tool_returns_json_format() {
    let tool = registry::find_tool("json-format").expect("json-format should be registered");
    assert_eq!(tool.meta().name, "JSON 格式化");
}

#[test]
fn registry_runs_tool_end_to_end() {
    let tool = registry::find_tool("json-format").unwrap();
    let out = tool
        .run(ToolInput { text: "[1]".to_string(), options: json!({"minify": true}) })
        .unwrap();
    assert_eq!(out.text, "[1]");
}

#[test]
fn tool_ids_are_unique() {
    let ids: Vec<&str> = registry::all_tools().iter().map(|t| t.meta().id).collect();
    let set: HashSet<&str> = ids.iter().copied().collect();
    assert_eq!(ids.len(), set.len(), "duplicate tool ids: {ids:?}");
}
