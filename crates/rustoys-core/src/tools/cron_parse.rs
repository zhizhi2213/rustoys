use std::str::FromStr;

use crate::registry::{Category, NoOptions, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use chrono::{DateTime, Local, Utc};
use cron::Schedule;

pub struct CronParse;

/// 从 `from` 时刻起计算 cron 表达式接下来 `n` 次运行时间。
///
/// 接受 5 字段（标准 cron，自动补秒位 `0`）或 6/7 字段（含秒）表达式。
pub fn upcoming(expr: &str, from: DateTime<Utc>, n: usize) -> Result<Vec<DateTime<Utc>>, ToolError> {
    let expr = expr.trim();
    let fields = expr.split_whitespace().count();
    if !(5..=7).contains(&fields) {
        return Err(ToolError::InvalidInput(format!(
            "cron 表达式应为 5-7 个字段，实际 {fields} 个"
        )));
    }
    let normalized = if fields == 5 { format!("0 {expr}") } else { expr.to_string() };
    let schedule = Schedule::from_str(&normalized).map_err(|e| ToolError::InvalidInput(e.to_string()))?;
    Ok(schedule.after(&from).take(n).collect())
}

impl Tool for CronParse {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "cron-parse",
            name: "Cron 解析",
            category: Category::Converter,
            description: "解析 cron 表达式并列出接下来的运行时间",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let _: NoOptions = crate::registry::parse_options(input.options)?;
        let expr = input.text.trim();
        let runs = upcoming(expr, Utc::now(), 5)?;
        let mut lines = vec![format!("表达式: {expr}"), "接下来 5 次（本地时间）:".to_string()];
        lines.extend(
            runs.iter()
                .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S %:z").to_string()),
        );
        Ok(ToolOutput { text: lines.join("\n") })
    }
}
