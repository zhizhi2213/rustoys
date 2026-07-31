use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use serde::Deserialize;

pub struct JsonFormat;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Options {
    minify: bool,
}

impl Tool for JsonFormat {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "json-format",
            name: "JSON 格式化",
            category: Category::Formatter,
            description: "格式化或压缩 JSON",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let value: serde_json::Value = serde_json::from_str(&input.text)
            .map_err(|e| ToolError::InvalidInput(e.to_string()))?;
        let text = if opts.minify {
            serde_json::to_string(&value)
        } else {
            serde_json::to_string_pretty(&value)
        }
        .map_err(|e| ToolError::Internal(e.to_string()))?;
        Ok(ToolOutput { text })
    }
}
