use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use serde::Deserialize;
use sqlformat::{FormatOptions, QueryParams};

pub struct SqlFormat;

/// sqlformat 对每层未闭合括号都会给后续行增加缩进，深嵌套输入会导致
/// O(n²) 的输出膨胀乃至 OOM。合法 SQL 的括号嵌套通常只有几十层，
/// 超过该阈值的输入直接拒绝。
const MAX_PAREN_DEPTH: usize = 500;

/// 扫描输入的最大未闭合括号嵌套深度：`(` +1、`)` -1（不低于 0），返回峰值。
fn max_paren_depth(text: &str) -> usize {
    let mut depth: usize = 0;
    let mut max_depth: usize = 0;
    for ch in text.chars() {
        match ch {
            '(' => {
                depth += 1;
                max_depth = max_depth.max(depth);
            }
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    max_depth
}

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
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        if max_paren_depth(&input.text) > MAX_PAREN_DEPTH {
            return Err(ToolError::InvalidInput(
                "括号嵌套过深（超过 500 层），无法格式化".into(),
            ));
        }
        let format_options = FormatOptions {
            uppercase: Some(opts.uppercase),
            ..FormatOptions::default()
        };
        let text = sqlformat::format(&input.text, &QueryParams::None, &format_options);
        Ok(ToolOutput { text })
    }
}
