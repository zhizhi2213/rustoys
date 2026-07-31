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

// crontab 星期语义: 0=周日, 1=周一 … 6=周六, 7=周日。
// 2026-07-31 为周五。

#[test]
fn five_field_dow_one_is_monday() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 1", from, 1).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 3, 9, 0, 0).unwrap()); // 周一
}

#[test]
fn five_field_dow_zero_is_sunday() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 0", from, 1).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 2, 9, 0, 0).unwrap()); // 周日
}

#[test]
fn five_field_dow_seven_is_sunday() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 7", from, 1).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 2, 9, 0, 0).unwrap()); // 周日
}

#[test]
fn five_field_dow_range_weekdays() {
    // 2026-08-01 为周六，1-5（周一至周五）下一次触发应为周一。
    let from = Utc.with_ymd_and_hms(2026, 8, 1, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 1-5", from, 1).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 3, 9, 0, 0).unwrap()); // 周一
}

#[test]
fn five_field_dow_list_weekend() {
    // 2026-08-05 为周三，0,6（周日、周六）下一次触发应为周六。
    let from = Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 0,6", from, 1).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 8, 9, 0, 0).unwrap()); // 周六
}

#[test]
fn five_field_dow_step_divisor_untouched() {
    // `*/2` 中的 2 是步长而非星期值，不应被重映射。
    // cron 0.15 的 `*` 从 1=SUN 起步，`*/2` 恰与 crontab 的 0,2,4,6（日、二、四、六）一致。
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * */2", from, 4).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 1, 9, 0, 0).unwrap()); // 周六
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 8, 2, 9, 0, 0).unwrap()); // 周日
    assert_eq!(runs[2], Utc.with_ymd_and_hms(2026, 8, 4, 9, 0, 0).unwrap()); // 周二
    assert_eq!(runs[3], Utc.with_ymd_and_hms(2026, 8, 6, 9, 0, 0).unwrap()); // 周四
}

#[test]
fn five_field_dow_range_zero_to_seven_is_every_day() {
    // crontab 的 0-7 覆盖所有星期，不应被误映射为 SUN-SUN（仅周日）。
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 0-7", from, 2).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 7, 31, 9, 0, 0).unwrap()); // 周五
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 8, 1, 9, 0, 0).unwrap()); // 周六（连续两天）
}

#[test]
fn five_field_dow_range_ending_in_seven() {
    // 2026-08-03 为周一，5-7（周五至周日）接下来应为周五、周六、周日。
    let from = Utc.with_ymd_and_hms(2026, 8, 3, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 5-7", from, 3).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 7, 9, 0, 0).unwrap()); // 周五
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 8, 8, 9, 0, 0).unwrap()); // 周六
    assert_eq!(runs[2], Utc.with_ymd_and_hms(2026, 8, 9, 9, 0, 0).unwrap()); // 周日
}

#[test]
fn five_field_dow_range_weekend_six_to_seven() {
    // 2026-08-05 为周三，6-7（周六、周日）接下来应为周六、周日。
    let from = Utc.with_ymd_and_hms(2026, 8, 5, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 6-7", from, 2).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 8, 9, 0, 0).unwrap()); // 周六
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 8, 9, 9, 0, 0).unwrap()); // 周日
}

#[test]
fn five_field_dow_range_zero_to_seven_with_step() {
    // 0-7/2 = 0,2,4,6 = 周日、周二、周四、周六。
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 0-7/2", from, 4).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 1, 9, 0, 0).unwrap()); // 周六
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 8, 2, 9, 0, 0).unwrap()); // 周日
    assert_eq!(runs[2], Utc.with_ymd_and_hms(2026, 8, 4, 9, 0, 0).unwrap()); // 周二
    assert_eq!(runs[3], Utc.with_ymd_and_hms(2026, 8, 6, 9, 0, 0).unwrap()); // 周四
}

#[test]
fn five_field_dow_list_with_range_ending_in_seven() {
    // 2026-08-04 为周二，1,5-7（周一、周五至周日）接下来应为周五、周六、周日、周一。
    let from = Utc.with_ymd_and_hms(2026, 8, 4, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * 1,5-7", from, 4).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 7, 9, 0, 0).unwrap()); // 周五
    assert_eq!(runs[1], Utc.with_ymd_and_hms(2026, 8, 8, 9, 0, 0).unwrap()); // 周六
    assert_eq!(runs[2], Utc.with_ymd_and_hms(2026, 8, 9, 9, 0, 0).unwrap()); // 周日
    assert_eq!(runs[3], Utc.with_ymd_and_hms(2026, 8, 10, 9, 0, 0).unwrap()); // 周一
}

#[test]
fn five_field_named_dow_untouched() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let runs = upcoming("0 9 * * MON", from, 1).unwrap();
    assert_eq!(runs[0], Utc.with_ymd_and_hms(2026, 8, 3, 9, 0, 0).unwrap()); // 周一
}

#[test]
fn invalid_five_field_error_mentions_original_expr() {
    let from = Utc.with_ymd_and_hms(2026, 7, 31, 0, 0, 0).unwrap();
    let err = upcoming("61 9 * * 1", from, 1).unwrap_err();
    match err {
        ToolError::InvalidInput(msg) => assert!(msg.contains("61 9 * * 1"), "错误信息应包含原始表达式: {msg}"),
        other => panic!("期望 InvalidInput，实际 {other:?}"),
    }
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
