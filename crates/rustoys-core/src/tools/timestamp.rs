use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};

pub struct Timestamp;

fn render(dt: DateTime<Utc>) -> String {
    format!(
        "Unix 秒: {}\nUnix 毫秒: {}\nUTC: {}\n本地: {}",
        dt.timestamp(),
        dt.timestamp_millis(),
        dt.format("%Y-%m-%d %H:%M:%S"),
        dt.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S %:z"),
    )
}

fn parse(text: &str) -> Result<DateTime<Utc>, ToolError> {
    let s = text.trim();
    if s.is_empty() {
        return Err(ToolError::InvalidInput("输入为空".into()));
    }
    let digits = s.strip_prefix('-').unwrap_or(s);
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        let n: i64 = s
            .parse()
            .map_err(|_| ToolError::InvalidInput("时间戳超出 i64 范围".into()))?;
        let dt = if n.unsigned_abs() >= 1_000_000_000_000 {
            DateTime::from_timestamp_millis(n)
        } else {
            DateTime::from_timestamp(n, 0)
        };
        return dt.ok_or_else(|| ToolError::InvalidInput("时间戳超出可表示范围".into()));
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
        if let Some(dt) = Local.from_local_datetime(&naive).single() {
            return Ok(dt.with_timezone(&Utc));
        }
    }
    if let Ok(date) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        let naive = date.and_hms_opt(0, 0, 0).expect("00:00:00 always valid");
        if let Some(dt) = Local.from_local_datetime(&naive).single() {
            return Ok(dt.with_timezone(&Utc));
        }
    }
    Err(ToolError::InvalidInput(
        "无法识别：支持 Unix 时间戳（秒/毫秒）、RFC3339、YYYY-MM-DD [HH:MM:SS]".into(),
    ))
}

impl Tool for Timestamp {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "timestamp",
            name: "时间戳转换",
            category: Category::Converter,
            description: "Unix 时间戳与日期互转",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let _: crate::registry::NoOptions = crate::registry::parse_options(input.options)?;
        Ok(ToolOutput { text: render(parse(&input.text)?) })
    }
}
