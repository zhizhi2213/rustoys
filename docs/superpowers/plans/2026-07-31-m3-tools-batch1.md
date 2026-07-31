# Rustoys M3 工具批次 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 实现 7 个纯文本工具：JSON ⇄ YAML、时间戳转换、进制转换、Cron 解析、命名风格转换、SQL 格式化、XML 格式化，全部复用 M2 的 ToolPage 模板。

**Architecture:** 每个工具是 `crates/rustoys-core/src/tools/` 下一个独立模块，实现 `Tool` trait，在 `registry.rs` 的 `TOOLS` 静态数组注册一行；每个工具配一个 `tests/` 集成测试文件（正常/边界/非法输入）。前端唯一改动是 `ui/src/lib/toolOptions.ts` 为带选项的 3 个工具补声明式规格——侧边栏/搜索/⌘K 自动从 `list_tools` 拿到新工具。

**Tech Stack:** serde_yaml 0.9、chrono 0.4、cron 0.15、heck 0.5、sqlformat 0.3、quick-xml 0.38（全部成熟 crate，不自研算法）。

**工作目录：** 仓库根 `/Users/zhao/Public/github/agent-workspace/rustoys`。执行前从 main 创建分支 `feat/m3-tools-batch1`。

**现状要点（M2 已完成）：**
- `Tool` trait：`fn meta(&self) -> ToolMeta; fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError>`；`ToolInput { text: String, options: Value }`、`ToolOutput { text: String }`
- `registry::parse_options::<T>(options)`：Null → `T::default()`，类型错误 → `InvalidInput`；各工具 Options 结构体统一 `#[serde(default, deny_unknown_fields)]`
- 注册方式：`tools/mod.rs` 加 `pub mod xxx;`，`registry.rs` 的 `TOOLS` 数组加 `&crate::tools::xxx::Xxx`
- `Category` 枚举 snake_case 序列化：Converter/Codec/Formatter/Generator/Tester/Text/Graphic
- 前端 ToolPage 自动防抖调用 `invoke_tool`，选项全是 boolean checkbox（`TOOL_OPTIONS` 无条目 = 无选项区）
- 现有测试：core 11 + settings 3 = 14；前端 Vitest 5

**错误约定：** 解析类失败一律 `ToolError::InvalidInput`（带原始错误信息，尽量含位置）；序列化类失败 `Internal`。绝不 panic。

---

### Task 1: JSON ⇄ YAML（json-yaml）

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/json_yaml.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`
- Modify: `crates/rustoys-core/src/registry.rs`（TOOLS 数组）
- Test: `crates/rustoys-core/tests/json_yaml.rs`

- [ ] **Step 1: 写失败测试 crates/rustoys-core/tests/json_yaml.rs**

```rust
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::json_yaml::JsonYaml;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    JsonYaml
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn json_to_yaml_basic() {
    let out = run(r#"{"name":"rustoys","count":2}"#, serde_json::Value::Null).unwrap();
    assert_eq!(out, "name: rustoys\ncount: 2\n");
}

#[test]
fn json_to_yaml_preserves_key_order() {
    let out = run(r#"{"z":1,"a":2,"m":3}"#, serde_json::Value::Null).unwrap();
    assert_eq!(out, "z: 1\na: 2\nm: 3\n");
}

#[test]
fn yaml_to_json_basic() {
    let out = run("name: rustoys\ncount: 2\n", json!({"yamlToJson": true})).unwrap();
    assert_eq!(out, "{\n  \"name\": \"rustoys\",\n  \"count\": 2\n}");
}

#[test]
fn yaml_to_json_nested_list() {
    let out = run("items:\n  - 1\n  - 2\n", json!({"yamlToJson": true})).unwrap();
    assert_eq!(out, "{\n  \"items\": [\n    1,\n    2\n  ]\n}");
}

#[test]
fn invalid_json_is_invalid_input() {
    let err = run("{broken", serde_json::Value::Null).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn invalid_yaml_is_invalid_input() {
    let err = run("a: [unclosed", json!({"yamlToJson": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
```

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p rustoys-core --test json_yaml`
Expected: FAIL —— `could not find json_yaml in tools`

- [ ] **Step 3: 实现**

`crates/rustoys-core/Cargo.toml` 的 `[dependencies]` 追加：

```toml
serde_yaml = "0.9"
```

创建 `crates/rustoys-core/src/tools/json_yaml.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use serde::Deserialize;

pub struct JsonYaml;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    yaml_to_json: bool,
}

impl Tool for JsonYaml {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "json-yaml",
            name: "JSON ⇄ YAML",
            category: Category::Converter,
            description: "JSON 与 YAML 互相转换",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let text = if opts.yaml_to_json {
            let value: serde_json::Value = serde_yaml::from_str(&input.text)
                .map_err(|e| ToolError::InvalidInput(e.to_string()))?;
            serde_json::to_string_pretty(&value).map_err(|e| ToolError::Internal(e.to_string()))?
        } else {
            let value: serde_json::Value = serde_json::from_str(&input.text)
                .map_err(|e| ToolError::InvalidInput(e.to_string()))?;
            serde_yaml::to_string(&value).map_err(|e| ToolError::Internal(e.to_string()))?
        };
        Ok(ToolOutput { text })
    }
}
```

`crates/rustoys-core/src/tools/mod.rs` 追加：

```rust
pub mod json_yaml;
```

`crates/rustoys-core/src/registry.rs` 的 TOOLS 数组追加一项（保持已有项不动）：

```rust
static TOOLS: &[&dyn Tool] = &[
    &crate::tools::json_format::JsonFormat,
    &crate::tools::json_yaml::JsonYaml,
];
```

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core --test json_yaml && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 6 个测试 PASS，clippy 干净

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core Cargo.lock
git commit -m "feat: add json-yaml converter tool"
```

---

### Task 2: 时间戳转换（timestamp）

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/timestamp.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`
- Modify: `crates/rustoys-core/src/registry.rs`
- Test: `crates/rustoys-core/tests/timestamp.rs`

行为：无选项，自动识别输入——纯数字按 Unix 时间戳（绝对值 ≥ 10^12 视为毫秒，否则秒）；否则依次尝试 RFC3339、`YYYY-MM-DD HH:MM:SS`（按本地时区）、`YYYY-MM-DD`（本地零点）。输出 4 行：Unix 秒 / Unix 毫秒 / UTC / 本地。测试只断言前三行（本地行依赖机器时区）。

- [ ] **Step 1: 写失败测试 crates/rustoys-core/tests/timestamp.rs**

```rust
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::timestamp::Timestamp;

fn run(text: &str) -> Result<String, ToolError> {
    Timestamp
        .run(ToolInput { text: text.into(), options: serde_json::Value::Null })
        .map(|o| o.text)
}

#[test]
fn seconds_to_date() {
    let out = run("1700000000").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
    assert!(out.contains("Unix 毫秒: 1700000000000"));
    assert!(out.contains("UTC: 2023-11-14 22:13:20"));
}

#[test]
fn milliseconds_detected() {
    let out = run("1700000000000").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
    assert!(out.contains("UTC: 2023-11-14 22:13:20"));
}

#[test]
fn negative_seconds_before_epoch() {
    let out = run("-86400").unwrap();
    assert!(out.contains("UTC: 1969-12-31 00:00:00"));
}

#[test]
fn rfc3339_to_timestamp() {
    let out = run("2023-11-14T22:13:20+00:00").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
}

#[test]
fn rfc3339_with_offset() {
    let out = run("2023-11-15T06:13:20+08:00").unwrap();
    assert!(out.contains("Unix 秒: 1700000000"));
}

#[test]
fn unparseable_is_invalid_input() {
    let err = run("not a date").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn out_of_range_is_invalid_input() {
    let err = run("99999999999999999").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
```

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p rustoys-core --test timestamp`
Expected: FAIL —— `could not find timestamp in tools`

- [ ] **Step 3: 实现**

`crates/rustoys-core/Cargo.toml` 的 `[dependencies]` 追加：

```toml
chrono = "0.4"
```

创建 `crates/rustoys-core/src/tools/timestamp.rs`：

```rust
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
        let dt = if n.abs() >= 1_000_000_000_000 {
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
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let _: crate::registry::NoOptions = crate::registry::parse_options(input.options)?;
        Ok(ToolOutput { text: render(parse(&input.text)?) })
    }
}
```

在 `crates/rustoys-core/src/registry.rs` 中（`parse_options` 函数之后）追加无选项工具共用的空选项类型：

```rust
/// 无选项工具共用的空选项类型：拒绝任何未知字段。
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NoOptions {}
```

`crates/rustoys-core/src/tools/mod.rs` 追加：

```rust
pub mod timestamp;
```

`registry.rs` TOOLS 数组追加：

```rust
    &crate::tools::timestamp::Timestamp,
```

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core --test timestamp && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 7 个测试 PASS，clippy 干净

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core Cargo.lock
git commit -m "feat: add timestamp converter tool"
```

---

### Task 3: 进制转换（number-base）

**Files:**
- Create: `crates/rustoys-core/src/tools/number_base.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`
- Modify: `crates/rustoys-core/src/registry.rs`
- Test: `crates/rustoys-core/tests/number_base.rs`

行为：无选项。输入一个非负整数，前缀 `0x`/`0o`/`0b`（大小写均可）标识进制，无前缀按十进制；输出 4 行（十进制/十六进制/八进制/二进制）。u128 范围。

- [ ] **Step 1: 写失败测试 crates/rustoys-core/tests/number_base.rs**

```rust
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::number_base::NumberBase;

fn run(text: &str) -> Result<String, ToolError> {
    NumberBase
        .run(ToolInput { text: text.into(), options: serde_json::Value::Null })
        .map(|o| o.text)
}

#[test]
fn decimal_input() {
    let out = run("255").unwrap();
    assert_eq!(out, "十进制: 255\n十六进制: 0xFF\n八进制: 0o377\n二进制: 0b11111111");
}

#[test]
fn hex_input_with_prefix() {
    let out = run("0xff").unwrap();
    assert!(out.contains("十进制: 255"));
}

#[test]
fn binary_input() {
    let out = run("0b1010").unwrap();
    assert!(out.contains("十进制: 10"));
}

#[test]
fn octal_input() {
    let out = run("0o17").unwrap();
    assert!(out.contains("十进制: 15"));
}

#[test]
fn zero_works() {
    let out = run("0").unwrap();
    assert!(out.contains("二进制: 0b0"));
}

#[test]
fn invalid_digits_error() {
    let err = run("12abc").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn negative_is_invalid_input() {
    let err = run("-5").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
```

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p rustoys-core --test number_base`
Expected: FAIL —— `could not find number_base in tools`

- [ ] **Step 3: 实现 crates/rustoys-core/src/tools/number_base.rs**

```rust
use crate::registry::{Category, NoOptions, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};

pub struct NumberBase;

fn parse(text: &str) -> Result<u128, ToolError> {
    let s = text.trim();
    if s.is_empty() {
        return Err(ToolError::InvalidInput("输入为空".into()));
    }
    let lower = s.to_ascii_lowercase();
    let (digits, radix) = if let Some(rest) = lower.strip_prefix("0x") {
        (rest, 16)
    } else if let Some(rest) = lower.strip_prefix("0o") {
        (rest, 8)
    } else if let Some(rest) = lower.strip_prefix("0b") {
        (rest, 2)
    } else {
        (lower.as_str(), 10)
    };
    u128::from_str_radix(digits, radix)
        .map_err(|e| ToolError::InvalidInput(format!("无法按 {radix} 进制解析：{e}")))
}

impl Tool for NumberBase {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "number-base",
            name: "进制转换",
            category: Category::Converter,
            description: "2/8/10/16 进制互转",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let _: NoOptions = crate::registry::parse_options(input.options)?;
        let n = parse(&input.text)?;
        Ok(ToolOutput {
            text: format!("十进制: {n}\n十六进制: {n:#X}\n八进制: {n:#o}\n二进制: {n:#b}"),
        })
    }
}
```

注意：`{n:#X}` 输出 `0xFF`（前缀小写 x、数字大写）——与测试断言一致。

`tools/mod.rs` 追加 `pub mod number_base;`；`registry.rs` TOOLS 追加 `&crate::tools::number_base::NumberBase,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core --test number_base && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 7 个测试 PASS，clippy 干净

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core
git commit -m "feat: add number base converter tool"
```

---

### Task 4: Cron 解析（cron-parse）

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/cron_parse.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`
- Modify: `crates/rustoys-core/src/registry.rs`
- Test: `crates/rustoys-core/tests/cron_parse.rs`

行为：无选项。接受 5 字段（标准 cron，自动补秒位 `0`）或 6/7 字段（含秒）表达式，输出接下来 5 次运行时间（本地时区显示）。纯逻辑放在 `upcoming` 公开辅助函数（接受起始时间参数），保证测试确定性。

- [ ] **Step 1: 写失败测试 crates/rustoys-core/tests/cron_parse.rs**

```rust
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
```

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p rustoys-core --test cron_parse`
Expected: FAIL —— `could not find cron_parse in tools`

- [ ] **Step 3: 实现**

`crates/rustoys-core/Cargo.toml` 的 `[dependencies]` 追加：

```toml
cron = "0.15"
```

创建 `crates/rustoys-core/src/tools/cron_parse.rs`：

```rust
use std::str::FromStr;

use crate::registry::{Category, NoOptions, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use chrono::{DateTime, Local, Utc};
use cron::Schedule;

pub struct CronParse;

pub fn upcoming(expr: &str, from: DateTime<Utc>, n: usize) -> Result<Vec<DateTime<Utc>>, ToolError> {
    let expr = expr.trim();
    let fields = expr.split_whitespace().count();
    if !(5..=7).contains(&fields) {
        return Err(ToolError::InvalidInput(format!(
            "cron 表达式应为 5-7 个字段，实际 {fields} 个"
        )));
    }
    let normalized = if fields == 5 { format!("0 {expr}") } else { expr.to_string() };
    let schedule = Schedule::from_str(&normalized)
        .map_err(|e| ToolError::InvalidInput(e.to_string()))?;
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
```

`tools/mod.rs` 追加 `pub mod cron_parse;`；`registry.rs` TOOLS 追加 `&crate::tools::cron_parse::CronParse,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core --test cron_parse && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 5 个测试 PASS，clippy 干净

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core Cargo.lock
git commit -m "feat: add cron expression parser tool"
```

---

### Task 5: 命名风格转换（case-convert）

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/case_convert.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`
- Modify: `crates/rustoys-core/src/registry.rs`
- Test: `crates/rustoys-core/tests/case_convert.rs`

行为：无选项。整体输入视为一个短语，一次性输出全部 6 种风格。

- [ ] **Step 1: 写失败测试 crates/rustoys-core/tests/case_convert.rs**

```rust
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::case_convert::CaseConvert;

fn run(text: &str) -> Result<String, ToolError> {
    CaseConvert
        .run(ToolInput { text: text.into(), options: serde_json::Value::Null })
        .map(|o| o.text)
}

#[test]
fn phrase_all_styles() {
    let out = run("hello world example").unwrap();
    assert_eq!(
        out,
        "camelCase: helloWorldExample\n\
         PascalCase: HelloWorldExample\n\
         snake_case: hello_world_example\n\
         SCREAMING_SNAKE: HELLO_WORLD_EXAMPLE\n\
         kebab-case: hello-world-example\n\
         Title Case: Hello World Example"
    );
}

#[test]
fn from_snake_case() {
    let out = run("user_login_count").unwrap();
    assert!(out.contains("camelCase: userLoginCount"));
    assert!(out.contains("kebab-case: user-login-count"));
}

#[test]
fn from_pascal_case() {
    let out = run("HttpServerError").unwrap();
    assert!(out.contains("snake_case: http_server_error"));
}

#[test]
fn whitespace_trimmed() {
    let out = run("  hello world  ").unwrap();
    assert!(out.contains("camelCase: helloWorld"));
}

#[test]
fn empty_is_invalid_input() {
    let err = run("   ").unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
```

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p rustoys-core --test case_convert`
Expected: FAIL —— `could not find case_convert in tools`

- [ ] **Step 3: 实现**

`crates/rustoys-core/Cargo.toml` 的 `[dependencies]` 追加：

```toml
heck = "0.5"
```

创建 `crates/rustoys-core/src/tools/case_convert.rs`：

```rust
use crate::registry::{Category, NoOptions, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use heck::{
    ToKebabCase, ToLowerCamelCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase, ToUpperCamelCase,
};

pub struct CaseConvert;

impl Tool for CaseConvert {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "case-convert",
            name: "命名风格转换",
            category: Category::Converter,
            description: "camelCase/snake_case/kebab-case 等命名风格互转",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let _: NoOptions = crate::registry::parse_options(input.options)?;
        let s = input.text.trim();
        if s.is_empty() {
            return Err(ToolError::InvalidInput("输入为空".into()));
        }
        Ok(ToolOutput {
            text: format!(
                "camelCase: {}\nPascalCase: {}\nsnake_case: {}\nSCREAMING_SNAKE: {}\nkebab-case: {}\nTitle Case: {}",
                s.to_lower_camel_case(),
                s.to_upper_camel_case(),
                s.to_snake_case(),
                s.to_shouty_snake_case(),
                s.to_kebab_case(),
                s.to_title_case(),
            ),
        })
    }
}
```

`tools/mod.rs` 追加 `pub mod case_convert;`；`registry.rs` TOOLS 追加 `&crate::tools::case_convert::CaseConvert,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core --test case_convert && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 5 个测试 PASS，clippy 干净

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core Cargo.lock
git commit -m "feat: add case convert tool"
```

---

### Task 6: SQL 格式化（sql-format）

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/sql_format.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`
- Modify: `crates/rustoys-core/src/registry.rs`
- Test: `crates/rustoys-core/tests/sql_format.rs`

行为：选项 `uppercase`（关键字大写，默认 true）。sqlformat 不会失败，任何文本都返回 Ok。

- [ ] **Step 1: 写失败测试 crates/rustoys-core/tests/sql_format.rs**

```rust
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::sql_format::SqlFormat;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    SqlFormat
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn uppercases_keywords_by_default() {
    let out = run("select id from users where age > 18", serde_json::Value::Null).unwrap();
    assert!(out.contains("SELECT"));
    assert!(out.contains("FROM"));
    assert!(out.contains("WHERE"));
}

#[test]
fn multiline_indented_output() {
    let out = run("select id, name from users", serde_json::Value::Null).unwrap();
    assert!(out.contains('\n'));
}

#[test]
fn uppercase_false_keeps_lowercase() {
    let out = run("select id from users", json!({"uppercase": false})).unwrap();
    assert!(out.contains("select"));
    assert!(!out.contains("SELECT"));
}

#[test]
fn wrong_option_type_is_invalid_input() {
    let err = run("select 1", json!({"uppercase": "yes"})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
```

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p rustoys-core --test sql_format`
Expected: FAIL —— `could not find sql_format in tools`

- [ ] **Step 3: 实现**

`crates/rustoys-core/Cargo.toml` 的 `[dependencies]` 追加：

```toml
sqlformat = "0.3"
```

创建 `crates/rustoys-core/src/tools/sql_format.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use serde::Deserialize;
use sqlformat::{FormatOptions, QueryParams};

pub struct SqlFormat;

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
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let format_options = FormatOptions {
            uppercase: Some(opts.uppercase),
            ..FormatOptions::default()
        };
        let text = sqlformat::format(&input.text, &QueryParams::None, &format_options);
        Ok(ToolOutput { text })
    }
}
```

注意：若 sqlformat 0.3 的 `FormatOptions` 字段与上面不符（如 `uppercase` 非 `Option<bool>`），以 crate 实际 API 为准做最小适配，保持"默认大写、可关"语义。

`tools/mod.rs` 追加 `pub mod sql_format;`；`registry.rs` TOOLS 追加 `&crate::tools::sql_format::SqlFormat,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core --test sql_format && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 4 个测试 PASS，clippy 干净

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core Cargo.lock
git commit -m "feat: add sql formatter tool"
```

---

### Task 7: XML 格式化（xml-format）

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/xml_format.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`
- Modify: `crates/rustoys-core/src/registry.rs`
- Test: `crates/rustoys-core/tests/xml_format.rs`

行为：选项 `minify`（默认 false）。用 quick-xml 事件流重写：pretty 用 2 空格缩进，minify 去缩进；两种模式都丢弃元素间纯空白文本。标签不匹配等解析错误 → InvalidInput（附字节位置）。

- [ ] **Step 1: 写失败测试 crates/rustoys-core/tests/xml_format.rs**

```rust
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::xml_format::XmlFormat;
use serde_json::json;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    XmlFormat
        .run(ToolInput { text: text.into(), options })
        .map(|o| o.text)
}

#[test]
fn pretty_formats_nested() {
    let out = run("<a><b>x</b><c/></a>", serde_json::Value::Null).unwrap();
    assert_eq!(out, "<a>\n  <b>x</b>\n  <c/>\n</a>");
}

#[test]
fn minify_collapses_whitespace() {
    let out = run("<a>\n  <b>x</b>\n</a>", json!({"minify": true})).unwrap();
    assert_eq!(out, "<a><b>x</b></a>");
}

#[test]
fn preserves_attributes() {
    let out = run(r#"<a id="1"><b k="v"/></a>"#, serde_json::Value::Null).unwrap();
    assert!(out.contains(r#"<a id="1">"#));
    assert!(out.contains(r#"<b k="v"/>"#));
}

#[test]
fn preserves_declaration() {
    let out = run(r#"<?xml version="1.0"?><a/>"#, serde_json::Value::Null).unwrap();
    assert!(out.starts_with(r#"<?xml version="1.0"?>"#));
}

#[test]
fn mismatched_tag_is_invalid_input() {
    let err = run("<a><b></a>", serde_json::Value::Null).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}
```

- [ ] **Step 2: 运行确认失败**

Run: `cargo test -p rustoys-core --test xml_format`
Expected: FAIL —— `could not find xml_format in tools`

- [ ] **Step 3: 实现**

`crates/rustoys-core/Cargo.toml` 的 `[dependencies]` 追加：

```toml
quick-xml = "0.38"
```

创建 `crates/rustoys-core/src/tools/xml_format.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use quick_xml::events::Event;
use quick_xml::{Reader, Writer};
use serde::Deserialize;

pub struct XmlFormat;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Options {
    minify: bool,
}

fn reformat(text: &str, minify: bool) -> Result<String, ToolError> {
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(true);
    let mut writer = if minify {
        Writer::new(Vec::new())
    } else {
        Writer::new_with_indent(Vec::new(), b' ', 2)
    };
    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(event) => writer
                .write_event(event)
                .map_err(|e| ToolError::Internal(e.to_string()))?,
            Err(e) => {
                return Err(ToolError::InvalidInput(format!(
                    "{e}（字节位置 {}）",
                    reader.buffer_position()
                )))
            }
        }
    }
    String::from_utf8(writer.into_inner()).map_err(|e| ToolError::Internal(e.to_string()))
}

impl Tool for XmlFormat {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "xml-format",
            name: "XML 格式化",
            category: Category::Formatter,
            description: "格式化或压缩 XML",
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        Ok(ToolOutput { text: reformat(&input.text, opts.minify)? })
    }
}
```

注意：quick-xml 0.38 若 API 有差异（如 `config_mut().trim_text` 改名、`write_event` 错误类型不同），以 crate 实际 API 为准做最小适配；语义保持"丢弃纯空白文本 + 2 空格缩进/压缩"。声明后的换行行为若与测试断言不符，优先修实现而非放松断言（`preserves_declaration` 用 starts_with，pretty 模式下声明后跟换行是允许的）。

`tools/mod.rs` 追加 `pub mod xml_format;`；`registry.rs` TOOLS 追加 `&crate::tools::xml_format::XmlFormat,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core --test xml_format && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 5 个测试 PASS，clippy 干净

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core Cargo.lock
git commit -m "feat: add xml formatter tool"
```

---

### Task 8: 前端选项声明

**Files:**
- Modify: `ui/src/lib/toolOptions.ts`

无选项的 4 个工具（timestamp、number-base、cron-parse、case-convert）不需要任何前端改动；带 checkbox 的 3 个工具补充声明。

- [ ] **Step 1: 修改 ui/src/lib/toolOptions.ts 的 TOOL_OPTIONS**

```ts
export const TOOL_OPTIONS: Record<string, OptionSpec[]> = {
  "json-format": [{ type: "checkbox", key: "minify", label: "压缩输出", default: false }],
  "json-yaml": [{ type: "checkbox", key: "yamlToJson", label: "YAML → JSON", default: false }],
  "sql-format": [{ type: "checkbox", key: "uppercase", label: "关键字大写", default: true }],
  "xml-format": [{ type: "checkbox", key: "minify", label: "压缩输出", default: false }],
};
```

（文件其余部分不动。）

- [ ] **Step 2: 验证**

Run（ui 目录）: `npm run build && npm run check && npm test`
Expected: 构建成功、check 0 错误、5 测试通过

- [ ] **Step 3: Commit**

```bash
git add ui/src/lib/toolOptions.ts
git commit -m "feat: declare frontend options for m3 tools"
```

---

### Task 9: 全量验证 + 冒烟

**Files:**
- 可能微调（如冒烟暴露问题）

- [ ] **Step 1: 全量静态验证**

Run（仓库根）:
```bash
cargo test && cargo clippy --workspace --all-targets -- -D warnings
cd ui && npm test && npm run build && npm run check && cd ..
```
Expected: Rust 53 测试（core 50 + settings 3）+ 前端 5 测试全绿，clippy 干净

计数明细：core = 原 11（json_format 7 + registry 4）+ json_yaml 6 + timestamp 7 + number_base 7 + cron_parse 5 + case_convert 5 + sql_format 4 + xml_format 5 = 50。

- [ ] **Step 2: 启动 dev 冒烟**

Run（仓库根，后台）: `npm run tauri dev`

验证清单（GUI 交互项报告为待人工确认）：
1. 侧边栏出现「转换器」分组（5 个工具）与「格式化器」分组（3 个工具）
2. JSON ⇄ YAML：输入 JSON 得 YAML；勾选「YAML → JSON」反向
3. 时间戳：输入 `1700000000` 得 4 行结果
4. 进制转换：输入 `255` 得 4 行结果
5. Cron：输入 `*/15 * * * *` 得 5 次运行时间
6. 命名风格：输入 `hello world` 得 6 种风格
7. SQL：输入小写 select 语句，默认大写关键字；取消勾选保持小写
8. XML：输入 `<a><b>x</b></a>` 得缩进结果；勾选压缩得单行
9. ⌘K 搜「cron」能跳转

完成后 kill dev 进程并确认 5173 释放。

- [ ] **Step 3: 修复冒烟发现的问题（如有）并提交**

```bash
git add -u
git commit -m "fix: adjust m3 tools after smoke test"
```

- [ ] **Step 4: 最终确认**

Run: `cargo test && cargo clippy --workspace --all-targets -- -D warnings`
Expected: 全绿。不 push（走分支收尾流程）。

---

## 验收标准（对照 spec M3 批次 1）

- [ ] 转换器 5 个：json-yaml、timestamp、number-base、cron-parse、case-convert 全部可用
- [ ] 格式化器补齐：sql-format、xml-format（加上已有 json-format 共 3 个）
- [ ] 全部走 ToolPage 模板，选项声明式；解析错误内联红字（InvalidInput）
- [ ] Rust 53 测试 + 前端 5 测试全绿，clippy -D warnings 干净
