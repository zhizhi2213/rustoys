use std::path::PathBuf;

use rustoys_core::registry::{self, ToolError, ToolInput, ToolMeta, ToolOutput};
use tauri::{AppHandle, Manager};

use crate::settings::{self, Settings};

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

pub fn settings_path(app: &AppHandle) -> Result<PathBuf, ToolError> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|e| ToolError::Internal(format!("app config dir unavailable: {e}")))?
        .join("settings.json"))
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<Settings, ToolError> {
    Ok(settings::load(&settings_path(&app)?))
}

#[tauri::command]
pub fn set_settings(app: AppHandle, settings: Settings) -> Result<(), ToolError> {
    settings::save(&settings_path(&app)?, settings)
        .map_err(|e| ToolError::Internal(e.to_string()))
}
