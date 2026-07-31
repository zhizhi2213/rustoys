use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::Deserialize;

pub struct UrlCodec;

/// RFC 3986 非保留字符（字母数字 - _ . ~）之外全部编码。
const STRICT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Options {
    decode: bool,
}

impl Tool for UrlCodec {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "url-codec",
            name: "URL 编解码",
            category: Category::Codec,
            description: "URL 百分号编码与解码",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let text = if opts.decode {
            percent_decode_str(&input.text)
                .decode_utf8()
                .map_err(|_| ToolError::InvalidInput("解码结果不是合法 UTF-8 文本".into()))?
                .into_owned()
        } else {
            utf8_percent_encode(&input.text, STRICT).to_string()
        };
        Ok(ToolOutput { text })
    }
}
