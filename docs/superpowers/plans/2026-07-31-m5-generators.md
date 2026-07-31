# M5 生成器批次 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 实现 5 个生成器工具（hash / uuid / lorem / password / qrcode），并让管线支持无输入工具与图像（data URI）输出。

**Architecture:** 后端 `ToolMeta` 新增 `requires_input` 元数据（serde camelCase 序列化为 `requiresInput`），前端 ToolPage 据此分流：无输入工具隐藏输入框、打开即生成、提供「重新生成」按钮。toolOptions 框架从仅 checkbox 扩展为 checkbox/select/number 三种控件。QR 输出 PNG data URI，前端检测 `data:image/` 前缀用 `<img>` 展示。

**Tech Stack:** Rust（md-5、sha1、sha2、crc32fast、uuid、lipsum、rand、qrcode、image、base64）+ Svelte 5 runes + Vitest。

**分支：** 从 main 创建 `feat/m5-generators`。

**规格：** `docs/superpowers/specs/2026-07-31-m5-generators-design.md`

**既有约定（必须遵守）：**
- 用户输入错误 → `ToolError::InvalidInput(中文消息)`；序列化失败 → `Internal`；绝不 panic。
- Options 结构体：`#[derive(Debug, Default, Deserialize)] #[serde(default, deny_unknown_fields, rename_all = "camelCase")]`（有非零默认值时手写 `impl Default`）。
- 单测写在工具文件内 `#[cfg(test)] mod tests`，覆盖正常/边界/非法三类。
- 新工具追加到 `registry.rs` 的 `TOOLS` 数组末尾，`tools/mod.rs` 按字母序插入 `pub mod`。

---

### Task 1: ToolMeta 增加 requires_input

**Files:**
- Modify: `crates/rustoys-core/src/registry.rs`
- Modify: `crates/rustoys-core/src/tools/` 下全部 13 个工具文件的 `meta()`

- [ ] **Step 1: 写失败测试**

在 `crates/rustoys-core/src/registry.rs` 文件末尾追加：

```rust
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
    fn all_existing_tools_require_input() {
        for tool in all_tools() {
            assert!(tool.meta().requires_input, "{} 应为 requires_input=true", tool.meta().id);
        }
    }
}
```

- [ ] **Step 2: 运行确认编译失败**

Run: `cargo test -p rustoys-core registry 2>&1 | tail -5`
Expected: 编译错误 `struct ToolMeta has no field named requires_input`（各工具 meta() 缺字段）。

- [ ] **Step 3: 实现**

`registry.rs` 中 `ToolMeta` 改为：

```rust
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub description: &'static str,
    pub requires_input: bool,
}
```

然后在全部 13 个工具文件（`base64_text.rs`、`case_convert.rs`、`cron_parse.rs`、`gzip.rs`、`html_entity.rs`、`json_format.rs`、`json_yaml.rs`、`jwt_decode.rs`、`number_base.rs`、`sql_format.rs`、`timestamp.rs`、`url_codec.rs`、`xml_format.rs`）的 `meta()` 返回结构体字面量中追加一行 `requires_input: true,`（放在 `description` 之后）。

- [ ] **Step 4: 运行全部测试确认通过**

Run: `cargo test -p rustoys-core 2>&1 | tail -3`
Expected: 全部通过（原 133 + 新 2 = 135 个）。

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core/src/registry.rs crates/rustoys-core/src/tools/
git commit -m "feat(core): add requires_input to ToolMeta, serialize camelCase"
```

---

### Task 2: hash 工具

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`（新增依赖）
- Create: `crates/rustoys-core/src/tools/hash.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`、`crates/rustoys-core/src/registry.rs`（注册）

- [ ] **Step 1: 加依赖**

`crates/rustoys-core/Cargo.toml` `[dependencies]` 中按字母序插入：

```toml
crc32fast = "1"
md-5 = "0.10"
sha1 = "0.10"
sha2 = "0.10"
```

- [ ] **Step 2: 写失败测试与实现骨架**

创建 `crates/rustoys-core/src/tools/hash.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

pub struct Hash;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    uppercase: bool,
}

fn hex(bytes: &[u8], upper: bool) -> String {
    let s: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    if upper { s.to_uppercase() } else { s }
}

impl Tool for Hash {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "hash",
            name: "Hash 计算",
            category: Category::Generator,
            description: "计算文本的 MD5/SHA1/SHA256/SHA512 与 CRC32 校验和",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        if input.text.is_empty() {
            return Err(ToolError::InvalidInput("输入为空".into()));
        }
        let bytes = input.text.as_bytes();
        let crc = crc32fast::hash(bytes);
        let crc_hex = format!("{crc:08x}");
        let text = format!(
            "MD5: {}\nSHA1: {}\nSHA256: {}\nSHA512: {}\nCRC32: {}",
            hex(&Md5::digest(bytes), opts.uppercase),
            hex(&Sha1::digest(bytes), opts.uppercase),
            hex(&Sha256::digest(bytes), opts.uppercase),
            hex(&Sha512::digest(bytes), opts.uppercase),
            if opts.uppercase { crc_hex.to_uppercase() } else { crc_hex },
        );
        Ok(ToolOutput { text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
        Hash.run(ToolInput { text: text.into(), options }).map(|o| o.text)
    }

    #[test]
    fn known_vectors_for_abc() {
        let out = run("abc", serde_json::Value::Null).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "MD5: 900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(lines[1], "SHA1: a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            lines[2],
            "SHA256: ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(lines[3], "SHA512: ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
        assert_eq!(lines[4], "CRC32: 352441c2");
    }

    #[test]
    fn uppercase_option() {
        let out = run("abc", json!({ "uppercase": true })).unwrap();
        assert!(out.contains("MD5: 900150983CD24FB0D6963F7D28E17F72"));
        assert!(out.contains("CRC32: 352441C2"));
    }

    #[test]
    fn empty_input_is_invalid() {
        assert!(matches!(run("", serde_json::Value::Null), Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn unknown_option_rejected() {
        assert!(matches!(
            run("abc", json!({ "bogus": true })),
            Err(ToolError::InvalidInput(_))
        ));
    }
}
```

- [ ] **Step 3: 注册前运行确认失败**

Run: `cargo test -p rustoys-core hash 2>&1 | tail -5`
Expected: 编译错误（`tools/mod.rs` 尚未声明 `hash` 模块时测试不参与编译）——因此先注册再看测试：此步允许直接进 Step 4。

- [ ] **Step 4: 注册**

`crates/rustoys-core/src/tools/mod.rs` 按字母序插入 `pub mod hash;`（在 `pub mod gzip;` 之后）。
`registry.rs` 的 `TOOLS` 数组末尾追加 `&crate::tools::hash::Hash,`。

- [ ] **Step 5: 运行测试确认通过**

Run: `cargo test -p rustoys-core hash 2>&1 | tail -3`
Expected: 4 个测试通过。

- [ ] **Step 6: Commit**

```bash
git add crates/rustoys-core/Cargo.toml Cargo.lock crates/rustoys-core/src/tools/hash.rs crates/rustoys-core/src/tools/mod.rs crates/rustoys-core/src/registry.rs
git commit -m "feat(core): add hash tool (MD5/SHA1/SHA256/SHA512/CRC32)"
```

---

### Task 3: uuid 工具

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/uuid_gen.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`、`crates/rustoys-core/src/registry.rs`

- [ ] **Step 1: 加依赖**

`crates/rustoys-core/Cargo.toml` `[dependencies]` 按字母序插入：

```toml
uuid = { version = "1", features = ["v4", "v7"] }
```

- [ ] **Step 2: 创建工具（含测试）**

创建 `crates/rustoys-core/src/tools/uuid_gen.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use uuid::Uuid;

pub struct UuidGen;

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    version: String,
    count: u32,
    uppercase: bool,
    no_hyphens: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { version: "v4".into(), count: 5, uppercase: false, no_hyphens: false }
    }
}

impl Tool for UuidGen {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "uuid",
            name: "UUID 生成",
            category: Category::Generator,
            description: "生成 UUID v4 / v7",
            requires_input: false,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let count = opts.count.clamp(1, 100);
        let make = match opts.version.as_str() {
            "v4" => Uuid::new_v4 as fn() -> Uuid,
            "v7" => Uuid::now_v7 as fn() -> Uuid,
            other => {
                return Err(ToolError::InvalidInput(format!("未知 UUID 版本: {other}")));
            }
        };
        let lines: Vec<String> = (0..count)
            .map(|_| {
                let u = make();
                let s = if opts.no_hyphens {
                    u.simple().to_string()
                } else {
                    u.hyphenated().to_string()
                };
                if opts.uppercase { s.to_uppercase() } else { s }
            })
            .collect();
        Ok(ToolOutput { text: lines.join("\n") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(options: serde_json::Value) -> Result<String, ToolError> {
        UuidGen.run(ToolInput { text: String::new(), options }).map(|o| o.text)
    }

    #[test]
    fn default_generates_five_hyphenated_v4() {
        let out = run(serde_json::Value::Null).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 5);
        for l in lines {
            assert_eq!(l.len(), 36);
            assert_eq!(l.chars().nth(14), Some('4'));
        }
    }

    #[test]
    fn v7_no_hyphens_uppercase() {
        let out = run(json!({ "version": "v7", "count": 2, "noHyphens": true, "uppercase": true }))
            .unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 2);
        for l in lines {
            assert_eq!(l.len(), 32);
            assert_eq!(l.to_uppercase(), *l);
            assert_eq!(l.chars().nth(12), Some('7'));
        }
    }

    #[test]
    fn count_is_clamped() {
        let out = run(json!({ "count": 1000 })).unwrap();
        assert_eq!(out.lines().count(), 100);
        let out = run(json!({ "count": 0 })).unwrap();
        assert_eq!(out.lines().count(), 1);
    }

    #[test]
    fn unknown_version_is_invalid() {
        assert!(matches!(run(json!({ "version": "v9" })), Err(ToolError::InvalidInput(_))));
    }
}
```

- [ ] **Step 3: 注册**

`tools/mod.rs` 按字母序插入 `pub mod uuid_gen;`（在 `pub mod url_codec;` 之后）。
`registry.rs` 的 `TOOLS` 末尾追加 `&crate::tools::uuid_gen::UuidGen,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core uuid 2>&1 | tail -3`
Expected: 4 个测试通过。

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core/Cargo.toml Cargo.lock crates/rustoys-core/src/tools/uuid_gen.rs crates/rustoys-core/src/tools/mod.rs crates/rustoys-core/src/registry.rs
git commit -m "feat(core): add uuid generator (v4/v7)"
```

---

### Task 4: lorem 工具

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/lorem.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`、`crates/rustoys-core/src/registry.rs`

- [ ] **Step 1: 加依赖**

`crates/rustoys-core/Cargo.toml` `[dependencies]` 按字母序插入：

```toml
lipsum = "0.9"
```

- [ ] **Step 2: 创建工具（含测试）**

创建 `crates/rustoys-core/src/tools/lorem.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};

pub struct Lorem;

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    unit: String,
    count: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self { unit: "paragraphs".into(), count: 3 }
    }
}

/// 生成一个以大写开头、以句号结尾的句子（约 12 词）。
fn sentence() -> String {
    let raw = lipsum::lipsum_words(12);
    let trimmed = raw.trim_end_matches(|c: char| !c.is_alphanumeric());
    let mut chars = trimmed.chars();
    let capitalized = match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };
    format!("{capitalized}.")
}

fn paragraph() -> String {
    (0..4).map(|_| sentence()).collect::<Vec<_>>().join(" ")
}

impl Tool for Lorem {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "lorem",
            name: "Lorem Ipsum",
            category: Category::Generator,
            description: "生成 Lorem Ipsum 占位文本",
            requires_input: false,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let count = opts.count.clamp(1, 100) as usize;
        let text = match opts.unit.as_str() {
            "words" => lipsum::lipsum(count),
            "sentences" => (0..count).map(|_| sentence()).collect::<Vec<_>>().join(" "),
            "paragraphs" => (0..count).map(|_| paragraph()).collect::<Vec<_>>().join("\n\n"),
            other => {
                return Err(ToolError::InvalidInput(format!("未知单位: {other}")));
            }
        };
        Ok(ToolOutput { text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(options: serde_json::Value) -> Result<String, ToolError> {
        Lorem.run(ToolInput { text: String::new(), options }).map(|o| o.text)
    }

    #[test]
    fn default_three_paragraphs() {
        let out = run(serde_json::Value::Null).unwrap();
        assert_eq!(out.split("\n\n").count(), 3);
        assert!(out.ends_with('.'));
    }

    #[test]
    fn words_unit_returns_exact_word_count() {
        let out = run(json!({ "unit": "words", "count": 7 })).unwrap();
        assert_eq!(out.split_whitespace().count(), 7);
    }

    #[test]
    fn sentences_end_with_period_and_start_uppercase() {
        let out = run(json!({ "unit": "sentences", "count": 2 })).unwrap();
        assert!(out.ends_with('.'));
        assert!(out.chars().next().unwrap().is_uppercase());
    }

    #[test]
    fn count_clamped_and_unknown_unit_invalid() {
        let out = run(json!({ "unit": "paragraphs", "count": 0 })).unwrap();
        assert_eq!(out.split("\n\n").count(), 1);
        assert!(matches!(run(json!({ "unit": "pages" })), Err(ToolError::InvalidInput(_))));
    }
}
```

- [ ] **Step 3: 注册**

`tools/mod.rs` 按字母序插入 `pub mod lorem;`（在 `pub mod jwt_decode;` 之后）。
`registry.rs` 的 `TOOLS` 末尾追加 `&crate::tools::lorem::Lorem,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core lorem 2>&1 | tail -3`
Expected: 4 个测试通过。

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core/Cargo.toml Cargo.lock crates/rustoys-core/src/tools/lorem.rs crates/rustoys-core/src/tools/mod.rs crates/rustoys-core/src/registry.rs
git commit -m "feat(core): add lorem ipsum generator"
```

---

### Task 5: password 工具

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/password.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`、`crates/rustoys-core/src/registry.rs`

- [ ] **Step 1: 加依赖**

`crates/rustoys-core/Cargo.toml` `[dependencies]` 按字母序插入：

```toml
rand = "0.9"
```

- [ ] **Step 2: 创建工具（含测试）**

创建 `crates/rustoys-core/src/tools/password.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use rand::Rng;

pub struct Password;

const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.<>?";

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    length: u32,
    count: u32,
    uppercase: bool,
    lowercase: bool,
    digits: bool,
    symbols: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { length: 16, count: 5, uppercase: true, lowercase: true, digits: true, symbols: true }
    }
}

impl Tool for Password {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "password",
            name: "密码生成",
            category: Category::Generator,
            description: "生成随机密码",
            requires_input: false,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let mut pool = String::new();
        if opts.uppercase {
            pool.push_str(UPPER);
        }
        if opts.lowercase {
            pool.push_str(LOWER);
        }
        if opts.digits {
            pool.push_str(DIGITS);
        }
        if opts.symbols {
            pool.push_str(SYMBOLS);
        }
        if pool.is_empty() {
            return Err(ToolError::InvalidInput("至少选择一种字符集".into()));
        }
        let chars: Vec<char> = pool.chars().collect();
        let length = opts.length.clamp(4, 128) as usize;
        let count = opts.count.clamp(1, 50);
        let mut rng = rand::rng();
        let lines: Vec<String> = (0..count)
            .map(|_| (0..length).map(|_| chars[rng.random_range(0..chars.len())]).collect())
            .collect();
        Ok(ToolOutput { text: lines.join("\n") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(options: serde_json::Value) -> Result<String, ToolError> {
        Password.run(ToolInput { text: String::new(), options }).map(|o| o.text)
    }

    #[test]
    fn default_five_passwords_of_length_16() {
        let out = run(serde_json::Value::Null).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 5);
        for l in lines {
            assert_eq!(l.chars().count(), 16);
        }
    }

    #[test]
    fn digits_only_pool_is_respected() {
        let out = run(json!({
            "uppercase": false, "lowercase": false, "symbols": false,
            "length": 32, "count": 3
        }))
        .unwrap();
        for l in out.lines() {
            assert!(l.chars().all(|c| c.is_ascii_digit()), "非数字字符: {l}");
        }
    }

    #[test]
    fn all_charsets_off_is_invalid() {
        let res = run(json!({
            "uppercase": false, "lowercase": false, "digits": false, "symbols": false
        }));
        assert!(matches!(res, Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn length_and_count_clamped() {
        let out = run(json!({ "length": 1, "count": 999 })).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 50);
        assert_eq!(lines[0].chars().count(), 4);
    }
}
```

- [ ] **Step 3: 注册**

`tools/mod.rs` 按字母序插入 `pub mod password;`（在 `pub mod number_base;` 之后）。
`registry.rs` 的 `TOOLS` 末尾追加 `&crate::tools::password::Password,`。

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test -p rustoys-core password 2>&1 | tail -3`
Expected: 4 个测试通过。

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core/Cargo.toml Cargo.lock crates/rustoys-core/src/tools/password.rs crates/rustoys-core/src/tools/mod.rs crates/rustoys-core/src/registry.rs
git commit -m "feat(core): add password generator"
```

---

### Task 6: qrcode 工具

**Files:**
- Modify: `crates/rustoys-core/Cargo.toml`
- Create: `crates/rustoys-core/src/tools/qr_code.rs`
- Modify: `crates/rustoys-core/src/tools/mod.rs`、`crates/rustoys-core/src/registry.rs`

- [ ] **Step 1: 加依赖**

`crates/rustoys-core/Cargo.toml` `[dependencies]` 按字母序插入：

```toml
image = { version = "0.25", default-features = false, features = ["png"] }
qrcode = "0.14"
```

（base64 已存在，无需新增。）

- [ ] **Step 2: 创建工具（含测试）**

创建 `crates/rustoys-core/src/tools/qr_code.rs`：

```rust
use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use base64::Engine;
use qrcode::{EcLevel, QrCode};
use std::io::Cursor;

pub struct QrCodeGen;

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    level: String,
}

impl Default for Options {
    fn default() -> Self {
        Self { level: "M".into() }
    }
}

impl Tool for QrCodeGen {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "qrcode",
            name: "QR Code 生成",
            category: Category::Generator,
            description: "将文本生成二维码图片",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        if input.text.is_empty() {
            return Err(ToolError::InvalidInput("输入为空".into()));
        }
        let level = match opts.level.as_str() {
            "L" => EcLevel::L,
            "M" => EcLevel::M,
            "Q" => EcLevel::Q,
            "H" => EcLevel::H,
            other => {
                return Err(ToolError::InvalidInput(format!("未知容错级别: {other}")));
            }
        };
        let code = QrCode::with_error_correction_level(input.text.as_bytes(), level)
            .map_err(|e| ToolError::InvalidInput(format!("无法生成二维码（内容可能过长）: {e}")))?;
        let img = code.render::<image::Luma<u8>>().min_dimensions(240, 240).build();
        let mut buf = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
            .map_err(|e| ToolError::Internal(format!("PNG 编码失败: {e}")))?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&buf);
        Ok(ToolOutput { text: format!("data:image/png;base64,{b64}") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
        QrCodeGen.run(ToolInput { text: text.into(), options }).map(|o| o.text)
    }

    #[test]
    fn outputs_png_data_uri_with_decodable_base64() {
        let out = run("https://example.com", serde_json::Value::Null).unwrap();
        let b64 = out.strip_prefix("data:image/png;base64,").expect("应为 PNG data URI");
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn all_levels_accepted_unknown_rejected() {
        for lv in ["L", "M", "Q", "H"] {
            assert!(run("hi", json!({ "level": lv })).is_ok());
        }
        assert!(matches!(run("hi", json!({ "level": "X" })), Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn empty_input_is_invalid() {
        assert!(matches!(run("", serde_json::Value::Null), Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn oversized_input_is_invalid() {
        let big = "a".repeat(8000);
        assert!(matches!(run(&big, serde_json::Value::Null), Err(ToolError::InvalidInput(_))));
    }
}
```

- [ ] **Step 3: 注册**

`tools/mod.rs` 按字母序插入 `pub mod qr_code;`（在 `pub mod password;` 之后）。
`registry.rs` 的 `TOOLS` 末尾追加 `&crate::tools::qr_code::QrCodeGen,`。

- [ ] **Step 4: 运行全部核心测试与 clippy**

Run: `cargo test -p rustoys-core 2>&1 | tail -3 && cargo clippy -p rustoys-core -- -D warnings 2>&1 | tail -3`
Expected: 全部测试通过（135 + 4x5 = 155 个左右），clippy 无警告。

- [ ] **Step 5: Commit**

```bash
git add crates/rustoys-core/Cargo.toml Cargo.lock crates/rustoys-core/src/tools/qr_code.rs crates/rustoys-core/src/tools/mod.rs crates/rustoys-core/src/registry.rs
git commit -m "feat(core): add qr code generator (PNG data URI)"
```

---

### Task 7: 前端选项框架扩展（select/number）

**Files:**
- Modify: `ui/src/lib/toolOptions.ts`
- Modify: `ui/src/lib/utils.ts`
- Modify: `ui/src/lib/utils.test.ts`
- Create: `ui/src/lib/toolOptions.test.ts`

- [ ] **Step 1: 写失败测试**

创建 `ui/src/lib/toolOptions.test.ts`：

```ts
import { describe, expect, it } from "vitest";
import { TOOL_OPTIONS, defaultOptions } from "./toolOptions";

describe("defaultOptions", () => {
  it("returns mixed-type defaults for uuid", () => {
    expect(defaultOptions("uuid")).toEqual({
      version: "v4",
      count: 5,
      uppercase: false,
      noHyphens: false,
    });
  });
  it("returns empty object for tools without options", () => {
    expect(defaultOptions("jwt-decode")).toEqual({});
  });
  it("declares generator entries", () => {
    for (const id of ["hash", "uuid", "lorem", "password", "qrcode"]) {
      expect(TOOL_OPTIONS[id]?.length, id).toBeGreaterThan(0);
    }
  });
});
```

在 `ui/src/lib/utils.test.ts` 顶部 import 中加入 `isImageOutput`，并在文件末尾追加：

```ts
describe("isImageOutput", () => {
  it("detects image data URI", () => {
    expect(isImageOutput("data:image/png;base64,AAAA")).toBe(true);
  });
  it("rejects plain text and non-image URIs", () => {
    expect(isImageOutput("hello")).toBe(false);
    expect(isImageOutput("data:text/plain;base64,AAAA")).toBe(false);
  });
});
```

同时把 `utils.test.ts` 顶部 `tools` 数组的两个对象各补上 `requiresInput: true`（ToolMeta 接口新增字段后类型才通过）。

- [ ] **Step 2: 运行确认失败**

Run: `cd ui && npx vitest run 2>&1 | tail -5`
Expected: FAIL（`isImageOutput` 未导出、uuid 选项不存在）。

- [ ] **Step 3: 实现**

`ui/src/lib/utils.ts`：`ToolMeta` 接口增加 `requiresInput: boolean;`，并追加：

```ts
export function isImageOutput(text: string): boolean {
  return text.startsWith("data:image/");
}
```

`ui/src/lib/toolOptions.ts` 整体替换为：

```ts
export interface CheckboxOption {
  type: "checkbox";
  key: string;
  label: string;
  default: boolean;
}

export interface SelectOption {
  type: "select";
  key: string;
  label: string;
  default: string;
  choices: { value: string; label: string }[];
}

export interface NumberOption {
  type: "number";
  key: string;
  label: string;
  default: number;
  min: number;
  max: number;
}

export type OptionSpec = CheckboxOption | SelectOption | NumberOption;
export type OptionValue = boolean | string | number;

export const TOOL_OPTIONS: Record<string, OptionSpec[]> = {
  "json-format": [{ type: "checkbox", key: "minify", label: "压缩输出", default: false }],
  "json-yaml": [{ type: "checkbox", key: "yamlToJson", label: "YAML → JSON", default: false }],
  "sql-format": [{ type: "checkbox", key: "uppercase", label: "关键字大写", default: true }],
  "xml-format": [{ type: "checkbox", key: "minify", label: "压缩输出", default: false }],
  "base64-text": [
    { type: "checkbox", key: "decode", label: "解码", default: false },
    { type: "checkbox", key: "urlSafe", label: "URL 安全字母表", default: false },
  ],
  "url-codec": [{ type: "checkbox", key: "decode", label: "解码", default: false }],
  "html-entity": [{ type: "checkbox", key: "decode", label: "反转义", default: false }],
  "gzip": [{ type: "checkbox", key: "decompress", label: "解压", default: false }],
  "hash": [{ type: "checkbox", key: "uppercase", label: "大写", default: false }],
  "uuid": [
    {
      type: "select", key: "version", label: "版本", default: "v4",
      choices: [
        { value: "v4", label: "v4（随机）" },
        { value: "v7", label: "v7（时间有序）" },
      ],
    },
    { type: "number", key: "count", label: "数量", default: 5, min: 1, max: 100 },
    { type: "checkbox", key: "uppercase", label: "大写", default: false },
    { type: "checkbox", key: "noHyphens", label: "去连字符", default: false },
  ],
  "lorem": [
    {
      type: "select", key: "unit", label: "单位", default: "paragraphs",
      choices: [
        { value: "paragraphs", label: "段落" },
        { value: "sentences", label: "句子" },
        { value: "words", label: "单词" },
      ],
    },
    { type: "number", key: "count", label: "数量", default: 3, min: 1, max: 100 },
  ],
  "password": [
    { type: "number", key: "length", label: "长度", default: 16, min: 4, max: 128 },
    { type: "number", key: "count", label: "数量", default: 5, min: 1, max: 50 },
    { type: "checkbox", key: "uppercase", label: "大写字母", default: true },
    { type: "checkbox", key: "lowercase", label: "小写字母", default: true },
    { type: "checkbox", key: "digits", label: "数字", default: true },
    { type: "checkbox", key: "symbols", label: "符号", default: true },
  ],
  "qrcode": [
    {
      type: "select", key: "level", label: "容错级别", default: "M",
      choices: [
        { value: "L", label: "L（7%）" },
        { value: "M", label: "M（15%）" },
        { value: "Q", label: "Q（25%）" },
        { value: "H", label: "H（30%）" },
      ],
    },
  ],
};

export function defaultOptions(toolId: string): Record<string, OptionValue> {
  return Object.fromEntries((TOOL_OPTIONS[toolId] ?? []).map((s) => [s.key, s.default]));
}
```

- [ ] **Step 4: 运行测试确认通过**

Run: `cd ui && npx vitest run 2>&1 | tail -5`
Expected: 全部通过（原 9 + 新 5 = 14 个）。

- [ ] **Step 5: Commit**

```bash
git add ui/src/lib/toolOptions.ts ui/src/lib/toolOptions.test.ts ui/src/lib/utils.ts ui/src/lib/utils.test.ts
git commit -m "feat(ui): extend tool options with select/number, add isImageOutput"
```

---

### Task 8: ToolPage 无输入分支与图片展示

**Files:**
- Modify: `ui/src/lib/components/ToolPage.svelte`

- [ ] **Step 1: 实现**

`ui/src/lib/components/ToolPage.svelte` 整体替换为：

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { appState, persist } from "../state.svelte";
  import { TOOL_OPTIONS, defaultOptions, type OptionValue } from "../toolOptions";
  import TimestampNow from "./TimestampNow.svelte";
  import { debounce, isImageOutput, type ToolMeta } from "../utils";

  let { tool }: { tool: ToolMeta } = $props();

  // App.svelte 用 {#key tool.id} 包裹本组件：切换工具即整组件重建，
  // 因此初始化只需在创建时执行一次，不能用 $effect（会因读取
  // appState.inputs 在每次输入时重跑并重置 options）。
  // svelte-ignore state_referenced_locally -- 初始值即可，切换工具时组件重建
  let options = $state<Record<string, OptionValue>>(defaultOptions(tool.id));
  // svelte-ignore state_referenced_locally -- 同上
  let input = $state(appState.inputs[tool.id] ?? "");
  let output = $state("");
  let error = $state("");

  const specs = $derived(TOOL_OPTIONS[tool.id] ?? []);

  onMount(() => {
    if (!tool.requiresInput || input.trim()) run();
  });

  async function run() {
    error = "";
    if (tool.requiresInput && !input.trim()) {
      output = "";
      return;
    }
    try {
      const res = await invoke<{ text: string }>("invoke_tool", {
        toolId: tool.id,
        input: { text: input, options: $state.snapshot(options) },
      });
      output = res.text;
    } catch (e) {
      const err = e as { kind?: string; message?: string };
      error = err.message ?? String(e);
      output = "";
    }
  }

  const debouncedRun = debounce(run, 300);

  function onInput() {
    appState.inputs[tool.id] = input;
    persist();
    debouncedRun();
  }
</script>

<header>
  <h1>{tool.name}</h1>
  <p>{tool.description}</p>
</header>

{#if tool.id === "timestamp"}
  <TimestampNow />
{/if}

{#if specs.length > 0 || !tool.requiresInput}
  <div class="options">
    {#each specs as spec (spec.key)}
      {#if spec.type === "checkbox"}
        <label>
          <input type="checkbox" bind:checked={options[spec.key] as boolean} onchange={run} />
          {spec.label}
        </label>
      {:else if spec.type === "select"}
        <label>
          {spec.label}
          <select bind:value={options[spec.key]} onchange={run}>
            {#each spec.choices as c (c.value)}
              <option value={c.value}>{c.label}</option>
            {/each}
          </select>
        </label>
      {:else if spec.type === "number"}
        <label>
          {spec.label}
          <input
            type="number"
            min={spec.min}
            max={spec.max}
            bind:value={options[spec.key] as number}
            onchange={run}
          />
        </label>
      {/if}
    {/each}
    {#if !tool.requiresInput}
      <button type="button" class="regen" onclick={run}>重新生成</button>
    {/if}
  </div>
{/if}

<div class="panes">
  {#if tool.requiresInput}
    <textarea bind:value={input} oninput={onInput} placeholder="输入"></textarea>
  {/if}
  {#if isImageOutput(output)}
    <div class="image-output">
      <img src={output} alt="生成结果" />
    </div>
  {:else}
    <textarea readonly value={output} placeholder="输出"></textarea>
  {/if}
</div>
{#if error}<p class="error">{error}</p>{/if}

<style>
  header {
    margin-bottom: 12px;
  }
  .options {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 16px;
    margin-bottom: 12px;
    font-size: 13px;
  }
  .options select,
  .options input[type="number"] {
    margin-left: 4px;
    padding: 2px 6px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    font-size: 13px;
  }
  .options input[type="number"] {
    width: 64px;
  }
  .regen {
    padding: 4px 12px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    font-size: 13px;
    cursor: pointer;
  }
  .panes {
    display: flex;
    gap: 12px;
    flex: 1;
    min-height: 0;
  }
  .panes textarea {
    flex: 1;
    resize: none;
    font-family: ui-monospace, "SF Mono", monospace;
    font-size: 13px;
    padding: 8px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
  }
  .image-output {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: auto;
  }
  .image-output img {
    image-rendering: pixelated;
    background: #fff;
    padding: 8px;
    border-radius: 4px;
  }
  .error {
    color: var(--error);
    margin: 8px 0 0;
    font-size: 13px;
  }
</style>
```

- [ ] **Step 2: 类型检查与全部前端测试**

Run: `cd ui && npx svelte-check --threshold error 2>&1 | tail -3 && npx vitest run 2>&1 | tail -3`
Expected: svelte-check 0 errors；vitest 14 个全部通过。

- [ ] **Step 3: Commit**

```bash
git add ui/src/lib/components/ToolPage.svelte
git commit -m "feat(ui): no-input generator mode, regenerate button, image output"
```

---

### Task 9: 全量验证与冒烟

**Files:** 无新改动（只验证）。

- [ ] **Step 1: 全量后端验证**

Run: `cargo test 2>&1 | tail -3 && cargo clippy --workspace -- -D warnings 2>&1 | tail -3`
Expected: 全部通过、clippy 无警告。

- [ ] **Step 2: 全量前端验证**

Run: `cd ui && npx vitest run 2>&1 | tail -3 && npx svelte-check --threshold error 2>&1 | tail -3`
Expected: 全部通过、0 errors。

- [ ] **Step 3: 启动应用人工冒烟**

Run: `cargo tauri dev`（或项目既有 dev 命令）
清单：
1. 侧边栏出现「生成器」分类，含 5 个工具。
2. 打开 UUID：无输入框，自动生成 5 个 v4；点「重新生成」内容变化；版本切 v7、数量改 10 立即重新生成。
3. 打开密码：默认 5 个 16 位；4 个字符集全关 → 输出栏内联红字报错。
4. 打开 Lorem：默认 3 段；切「单词」数量 7 → 7 个单词。
5. 打开 Hash：输入 abc → 五行摘要与已知向量一致；空输入不调用（输出为空）。
6. 打开 QR Code：输入 URL → 显示二维码图片；清空输入 → 输出清空；超长文本（粘贴 8000 字符）→ 内联报错。
7. 回归：JSON 格式化、Base64、时间戳工具条正常。

- [ ] **Step 4: 提交冒烟修复（如有）后确认工作区干净**

Run: `git status`
Expected: clean。

---

## Self-Review 结果

- **规格覆盖**：requires_input（Task 1）、5 工具（Task 2-6）、select/number（Task 7）、ToolPage 分流+重新生成+图片展示（Task 8）、错误处理（各工具代码内）、测试（各任务 + Task 9）。无缺口。
- **占位符**：无。
- **类型一致性**：`OptionValue` 在 Task 7 定义、Task 8 引用；`isImageOutput` 在 Task 7 定义、Task 8 引用；后端选项 key 与 toolOptions key 逐一对应（camelCase：noHyphens ↔ no_hyphens 经 rename_all 映射）。
