use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use serde::Deserialize;

pub struct HtmlEntity;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    decode: bool,
}

/// 转义 HTML 特殊字符。`&` 必须最先替换，避免对已转义结果二次转义。
fn encode(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

impl Tool for HtmlEntity {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "html-entity",
            name: "HTML 实体",
            category: Category::Codec,
            description: "HTML 实体转义与反转义",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let text = if opts.decode {
            html_escape::decode_html_entities(&input.text).into_owned()
        } else {
            encode(&input.text)
        };
        Ok(ToolOutput { text })
    }
}
