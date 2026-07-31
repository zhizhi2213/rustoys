use rustoys_core::registry::{self, ToolError, ToolInput, ToolMeta, ToolOutput};

#[tauri::command]
pub fn list_tools() -> Vec<ToolMeta> {
    registry::all_tools().iter().map(|t| t.meta()).collect()
}

#[tauri::command]
pub async fn invoke_tool(tool_id: String, input: ToolInput) -> Result<ToolOutput, ToolError> {
    let tool = registry::find_tool(&tool_id)
        .ok_or_else(|| ToolError::Internal(format!("unknown tool: {tool_id}")))?;
    tool.run(input)
}
