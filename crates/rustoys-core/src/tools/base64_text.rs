use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use serde::Deserialize;

pub struct Base64Text;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    decode: bool,
    url_safe: bool,
}

impl Tool for Base64Text {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "base64-text",
            name: "Base64 文本",
            category: Category::Codec,
            description: "文本与 Base64 互相转换",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let text = if opts.decode {
            let cleaned: String = input.text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
            let bytes = if opts.url_safe {
                URL_SAFE_NO_PAD.decode(&cleaned)
            } else {
                STANDARD.decode(&cleaned)
            }
            .map_err(|e| ToolError::InvalidInput(format!("Base64 解码失败：{e}")))?;
            String::from_utf8(bytes)
                .map_err(|_| ToolError::InvalidInput("解码结果不是合法 UTF-8 文本".into()))?
        } else if opts.url_safe {
            URL_SAFE_NO_PAD.encode(input.text.as_bytes())
        } else {
            STANDARD.encode(input.text.as_bytes())
        };
        Ok(ToolOutput { text })
    }
}
