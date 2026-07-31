use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", content = "message")]
pub enum ToolError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Converter,
    Codec,
    Formatter,
    Generator,
    Tester,
    Text,
    Graphic,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub description: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct ToolInput {
    pub text: String,
    #[serde(default)]
    pub options: Value,
}

#[derive(Debug, Serialize)]
pub struct ToolOutput {
    pub text: String,
}

pub trait Tool: Sync {
    fn meta(&self) -> ToolMeta;
    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError>;
}

static TOOLS: &[&dyn Tool] = &[];

pub fn all_tools() -> &'static [&'static dyn Tool] {
    TOOLS
}

pub fn find_tool(id: &str) -> Option<&'static dyn Tool> {
    all_tools().iter().copied().find(|t| t.meta().id == id)
}
