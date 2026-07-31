use std::str::FromStr;

use crate::registry::{Category, NoOptions, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use chrono::{DateTime, Local};
use cron::Schedule;

pub struct CronParse;

/// `run()` 列出的运行次数。
const NEXT_RUNS: usize = 5;

/// 从 `from` 时刻起计算 cron 表达式接下来 `n` 次运行时间。
///
/// 接受 5 字段（标准 cron，自动补秒位 `0`）或 6/7 字段（含秒）表达式。
/// 在 `from` 所属时区的时间线上求值（crontab 惯例为本地时区）。
pub fn upcoming<Tz: chrono::TimeZone>(
    expr: &str,
    from: DateTime<Tz>,
    n: usize,
) -> Result<Vec<DateTime<Tz>>, ToolError> {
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
        let runs = upcoming(expr, Local::now(), NEXT_RUNS)?;
        let mut lines = vec![format!("表达式: {expr}")];
        if runs.is_empty() {
            lines.push("该表达式在可预测范围内不会触发".to_string());
        } else {
            lines.push(format!("接下来 {NEXT_RUNS} 次（本地时间）:"));
            lines.extend(runs.iter().map(|dt| dt.format("%Y-%m-%d %H:%M:%S %:z").to_string()));
        }
        Ok(ToolOutput { text: lines.join("\n") })
    }
}
