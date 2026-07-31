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
];

pub fn all_tools() -> &'static [&'static dyn Tool] {
    TOOLS
}

pub fn find_tool(id: &str) -> Option<&'static dyn Tool> {
    all_tools().iter().copied().find(|t| t.meta().id == id)
}
