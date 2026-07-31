use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};

pub struct JsonFormat;

impl Tool for JsonFormat {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "json-format",
            name: "JSON 格式化",
            category: Category::Formatter,
            description: "格式化或压缩 JSON",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let value: serde_json::Value = serde_json::from_str(&input.text)
            .map_err(|e| ToolError::InvalidInput(e.to_string()))?;
        let minify = input
            .options
            .get("minify")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let text = if minify {
            serde_json::to_string(&value)
        } else {
            serde_json::to_string_pretty(&value)
        }
        .map_err(|e| ToolError::Internal(e.to_string()))?;
        Ok(ToolOutput { text })
    }
}
