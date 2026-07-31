use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use serde::Deserialize;
use sqlformat::{FormatOptions, QueryParams};

pub struct SqlFormat;

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Options {
    uppercase: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { uppercase: true }
    }
}

impl Tool for SqlFormat {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "sql-format",
            name: "SQL 格式化",
            category: Category::Formatter,
            description: "格式化 SQL 语句",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let format_options = FormatOptions {
            uppercase: Some(opts.uppercase),
            ..FormatOptions::default()
        };
        let text = sqlformat::format(&input.text, &QueryParams::None, &format_options);
        Ok(ToolOutput { text })
    }
}
