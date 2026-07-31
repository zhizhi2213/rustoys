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
    let normalized = if fields == 5 {
        // 仅 5 字段视为 crontab 惯例；6/7 字段视为 cron crate（Quartz）原生格式，不做转换。
        let parts: Vec<&str> = expr.split_whitespace().collect();
        format!("0 {} {} {} {} {}", parts[0], parts[1], parts[2], parts[3], remap_dow(parts[4]))
    } else {
        expr.to_string()
    };
    let schedule = Schedule::from_str(&normalized)
        .map_err(|e| ToolError::InvalidInput(format!("cron 表达式无效: {expr}\n{e}")))?;
    Ok(schedule.after(&from).take(n).collect())
}

/// 将星期字段的数字从 crontab 语义（0/7=周日，1=周一…6=周六）转为星期名。
///
/// cron crate 采用 Quartz 语义（1=周日…7=周六，拒绝 0），直接透传数字会导致
/// `0 9 * * 1` 落在周日、`0 9 * * 0` 报错；星期名在两种语义下含义一致，故以名代数。
fn remap_dow(field: &str) -> String {
    const NAMES: [&str; 8] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
    field
        .split(',')
        .map(|part| {
            // `/` 之后是步长分母而非星期值，保持原样。
            let (value, step) = match part.split_once('/') {
                Some((v, s)) => (v, Some(s)),
                None => (part, None),
            };
            // `a-7`（crontab 7=周日）逐值展开为星期名列表：直接换名会得到
            // `SUN-SUN`（0-7 被静默缩窄为仅周日）或 `FRI-SUN` 这类回绕名字区间
            // （cron crate 拒绝解析），展开成显式列表可完全绕开这两个问题。
            if let Some(expanded) = expand_range_ending_in_seven(value, step) {
                return expanded;
            }
            // 星期值只有单个数字 0-7（多位数字本就非法，交给库报错）；名字与 `*`/`?` 不含数字。
            let mapped: String = value
                .chars()
                .map(|c| match c.to_digit(10) {
                    Some(d) if d <= 7 => NAMES[d as usize].to_string(),
                    _ => c.to_string(),
                })
                .collect();
            match step {
                Some(s) => format!("{mapped}/{s}"),
                None => mapped,
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// 将 `a-7`（0<=a<7，可带步长）的数字星期区间展开为去重后的星期名列表。
///
/// 返回 `None` 表示该 token 不属于此形态（或步长非法），交由常规换名路径处理，
/// 无法解析的输入最终由 cron 库报错，不会 panic。
fn expand_range_ending_in_seven(value: &str, step: Option<&str>) -> Option<String> {
    const NAMES: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
    let (start, end) = value.split_once('-')?;
    if end != "7" {
        return None;
    }
    let start: u32 = start.parse().ok().filter(|&s| s < 7)?;
    let step: u32 = match step {
        Some(s) => s.parse().ok().filter(|&s| s > 0)?,
        None => 1,
    };
    // 0 与 7 都是周日，按模 7 归一后去重（如 0-7 展开时首尾的 SUN 只保留一个）。
    let mut names: Vec<&str> = Vec::new();
    let mut day = start;
    while day <= 7 {
        let name = NAMES[(day % 7) as usize];
        if !names.contains(&name) {
            names.push(name);
        }
        day += step;
    }
    Some(names.join(","))
}

impl Tool for CronParse {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "cron-parse",
            name: "Cron 解析",
            category: Category::Converter,
            description: "解析 cron 表达式并列出接下来的运行时间",
            requires_input: true,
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
