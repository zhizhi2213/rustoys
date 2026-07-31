use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use serde::Deserialize;

pub struct JsonYaml;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    yaml_to_json: bool,
}

impl Tool for JsonYaml {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "json-yaml",
            name: "JSON ⇄ YAML",
            category: Category::Converter,
            description: "JSON 与 YAML 互相转换",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let text = if opts.yaml_to_json {
            let value: serde_json::Value = serde_norway::from_str(&input.text)
                .map_err(|e| ToolError::InvalidInput(e.to_string()))?;
            serde_json::to_string_pretty(&value).map_err(|e| ToolError::Internal(e.to_string()))?
        } else {
            let value: serde_json::Value = serde_json::from_str(&input.text)
                .map_err(|e| ToolError::InvalidInput(e.to_string()))?;
            serde_norway::to_string(&value).map_err(|e| ToolError::Internal(e.to_string()))?
        };
        Ok(ToolOutput { text })
    }
}
