# rustoys M5 生成器批次设计

日期：2026-07-31
状态：已批准
关联：总规格 `2026-07-31-rustoys-design.md`（工具清单·生成器 5 个）

## 目标

实现生成器批次 5 个工具：Hash（MD5/SHA1/SHA256/SHA512 + CRC32 校验和）、UUID（v4/v7）、Lorem Ipsum、密码生成、QR Code 生成。

本批次与前几批的关键差异：UUID/Lorem/密码无需输入，而现有 ToolPage 是输入驱动（空输入不调用后端）；QR 输出是图像，而管线是纯文本。

## 决策记录

- **无输入生成器触发**：打开工具页即自动生成一次，并提供「重新生成」按钮；选项变化也重新生成。
- **QR 图像输出**：后端生成 PNG 并编码为 `data:image/png;base64,...` 放入 `ToolOutput.text`；前端检测 `data:image/` 前缀改用 `<img>` 展示。管线保持纯文本。
- **选项框架扩展**：toolOptions 从仅 checkbox 扩展为 checkbox / select / number 三种控件。
- **Hash 输入源**：仅文本；文件 Hash（文件选择器、流式读取）后置到图形/文件类批次。
- **架构方案**：方案 A —— `ToolMeta` 增加 `requires_input` 元数据字段，前端据此分流；否决 B（前端硬编码 ID 列表，信息重复）与 C（独立 GeneratorPage，复制模板逻辑）。

## 架构改动

### 后端（rustoys-core）

`ToolMeta` 增加字段：

```rust
pub struct ToolMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub description: &'static str,
    pub requires_input: bool,
}
```

- 13 个现有工具的 `meta()` 全部补 `requires_input: true`。
- 序列化保持 camelCase（`requiresInput`）传给前端。
- 新工具中 hash、qrcode 为 `true`；uuid、lorem、password 为 `false`。
- `requires_input: false` 的工具 `run()` 忽略 `input.text`。

### 前端

**ToolPage.svelte** 按 `tool.requiresInput` 分支：

- `false`：隐藏输入 textarea（单栏输出）、`onMount` 无条件调用 `run()`（text 传空串）、header 下显示「重新生成」按钮、选项变化触发重新生成；`run()` 的空输入短路仅对 `requiresInput=true` 生效。
- 输出展示：`output.startsWith("data:image/")` 时渲染 `<img src={output}>` 替代只读 textarea。

**toolOptions.ts** 控件类型扩展：

```ts
type OptionSpec =
  | { type: "checkbox"; key: string; label: string; default: boolean }
  | { type: "select"; key: string; label: string; default: string;
      choices: { value: string; label: string }[] }
  | { type: "number"; key: string; label: string; default: number;
      min: number; max: number };
```

- 选项值类型放宽：`Record<string, boolean | string | number>`。
- `defaultOptions(toolId)` 按 spec 的 `default` 生成初始值。

**utils.ts** 的 `ToolMeta` 接口增加 `requiresInput: boolean`。

## 工具清单

| id | 名称 | 需输入 | 选项 | 输出 |
|----|------|--------|------|------|
| hash | Hash 计算 | 是 | 大写 checkbox（默认关） | `MD5: …` `SHA1: …` `SHA256: …` `SHA512: …` `CRC32: …` 五行 |
| uuid | UUID 生成 | 否 | 版本 select（v4/v7，默认 v4）、数量 number（1-100，默认 5）、大写 checkbox、去连字符 checkbox | 每行一个 UUID |
| lorem | Lorem Ipsum | 否 | 单位 select（段落/句子/单词，默认段落）、数量 number（1-100，默认 3） | 生成文本（段落间空行） |
| password | 密码生成 | 否 | 长度 number（4-128，默认 16）、数量 number（1-50，默认 5）、大写/小写/数字/符号 4 个 checkbox（默认全开） | 每行一个密码 |
| qrcode | QR Code 生成 | 是 | 容错级别 select（L/M/Q/H，默认 M） | PNG data URI |

注册顺序：追加到 TOOLS 末尾，顺序 hash、uuid、lorem、password、qrcode。

## 依赖（rustoys-core/Cargo.toml 新增）

- `md-5`、`sha1`、`sha2`、`crc32fast` — Hash
- `uuid`（features: v4, v7）— UUID
- `lipsum` — Lorem Ipsum
- `rand` — 密码（OS 随机源，非密码学审计场景够用）
- `qrcode`、`image`（PNG 编码）— QR；base64 已有

## 错误处理

- 密码 4 个字符集 checkbox 全关 → `InvalidInput("至少选择一种字符集")`。
- QR 输入超出容量（qrcode crate 返回错误）→ `InvalidInput`（中文提示）。
- number 选项越界：后端夹紧（clamp）到 [min, max]，不报错。
- select 收到未知值 → `InvalidInput`。
- 遵循既有约定：用户输入错误一律 `InvalidInput` 中文消息，序列化失败 `Internal`，绝不 panic。

## 测试

- **cargo**（rustoys-core 单测）：每工具覆盖正常/边界/非法三类。要点：hash 已知向量（如空串、"abc" 的标准摘要）；uuid 数量与格式（正则/长度、v7 时间有序性不强求）；lorem 单位与数量；password 长度、字符集约束、全关报错；qrcode data URI 前缀与 base64 可解码、超容量报错、clamp 行为。
- **vitest**：defaultOptions 对三种控件的初始值；data URI 检测逻辑（若抽为纯函数 `isImageOutput`）。
- **冒烟**：打开 uuid 自动生成、点「重新生成」变化、改选项重新生成、qrcode 输入文本出图、hash 空输入不调用。

## 里程碑衔接

M5 完成后剩余：M6（测试器 4 + 文本 4 + 图形 3 + Base64 图片/文件类载荷）、M7（智能检测、⌘K、CI 发布）。
