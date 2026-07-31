use chrono::{TimeZone, Utc};
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::cron_parse::{upcoming, CronParse};

#[test]
fn six_field_daily_noon() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 0 12 * * *", from, 3).unwrap();
    assert_eq!(runs.len(), 3);
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 7, 31, 12, 0, 0).unwrap());
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 8, 1, 12, 0, 0).unwrap());
}

#[test]
fn five_field_gets_seconds_prepended() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("*/15 * * * *", from, 2).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 7, 31, 0, 15, 0).unwrap());
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 7, 31, 0, 30, 0).unwrap());
}

#[test]
fn invalid_expression_error() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let err = upcoming("not a cron", from, 5).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn too_many_fields_error() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let err = upcoming("0 0 12 * * * 2026 extra", from, 5).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn run_end_to_end_lists_five() {
    let out = CronParse
        .run(ToolInput { text: "0 0 12 * * *".into(), options: serde_json::Value::Null })
        .unwrap()
        .text;
    assert!(out.starts_with("表达式: 0 0 12 * * *"));
    assert_eq!(out.lines().count(), 7); // 表达式 + 标题 + 5 次时间
}

#[test]
fn never_firing_returns_empty() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 0 0 30 2 *", from, 5).unwrap();
    assert!(runs.is_empty());
}

#[test]
fn never_firing_run_shows_hint() {
    let out = CronParse
        .run(ToolInput { text: "0 0 0 30 2 *".into(), options: serde_json::Value::Null })
        .unwrap()
        .text;
    assert!(out.contains("不会触发"));
}
