use rustoys_core::registry;

#[test]
fn find_tool_returns_none_for_unknown_id() {
    assert!(registry::find_tool("no-such-tool").is_none());
}
