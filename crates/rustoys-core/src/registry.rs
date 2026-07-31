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
#[serde(rename_all = "camelCase")]
pub struct ToolMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub description: &'static str,
    pub requires_input: bool,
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

/// Parse tool options into a typed struct.
///
/// `Null` options fall back to `T::default()`; wrongly typed fields produce
/// an `InvalidInput` error instead of being silently ignored.
pub fn parse_options<T: serde::de::DeserializeOwned + Default>(options: Value) -> Result<T, ToolError> {
    if options.is_null() {
        return Ok(T::default());
    }
    serde_json::from_value(options).map_err(|e| ToolError::InvalidInput(format!("invalid options: {e}")))
}

/// 无选项工具共用的空选项类型：拒绝任何未知字段。
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NoOptions {}

static TOOLS: &[&dyn Tool] = &[
    &crate::tools::json_format::JsonFormat,
    &crate::tools::json_yaml::JsonYaml,
    &crate::tools::timestamp::Timestamp,
    &crate::tools::number_base::NumberBase,
    &crate::tools::cron_parse::CronParse,
    &crate::tools::case_convert::CaseConvert,
    &crate::tools::sql_format::SqlFormat,
    &crate::tools::xml_format::XmlFormat,
    &crate::tools::base64_text::Base64Text,
    &crate::tools::url_codec::UrlCodec,
    &crate::tools::html_entity::HtmlEntity,
    &crate::tools::jwt_decode::JwtDecode,
    &crate::tools::gzip::Gzip,
    &crate::tools::hash::Hash,
    &crate::tools::uuid_gen::UuidGen,
    &crate::tools::lorem::Lorem,
    &crate::tools::password::Password,
    &crate::tools::qr_code::QrCodeGen,
];

pub fn all_tools() -> &'static [&'static dyn Tool] {
    TOOLS
}

pub fn find_tool(id: &str) -> Option<&'static dyn Tool> {
    all_tools().iter().copied().find(|t| t.meta().id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_meta_serializes_requires_input_as_camel_case() {
        let meta = find_tool("json-format").unwrap().meta();
        let v = serde_json::to_value(&meta).unwrap();
        assert_eq!(v["requiresInput"], serde_json::Value::Bool(true));
    }

    #[test]
    fn input_driven_tools_require_input() {
        const INPUT_TOOLS: &[&str] = &[
            "json-format", "json-yaml", "timestamp", "number-base", "cron-parse",
            "case-convert", "sql-format", "xml-format", "base64-text", "url-codec",
            "html-entity", "jwt-decode", "gzip", "hash", "qrcode",
        ];
        for id in INPUT_TOOLS {
            assert!(find_tool(id).unwrap().meta().requires_input, "{id} 应为 requires_input=true");
        }
    }
}
