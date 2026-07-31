# Rustoys 设计文档

日期：2026-07-31
状态：已获用户批准

## 概述

Rustoys 是 DevToys（https://github.com/DevToys-app/DevToys）的 Rust 复刻版，仅面向 macOS 的本地开发者工具箱。完整对齐 DevToys 约 30 个内置工具，全部逻辑离线运行，不依赖网络。

- GitHub 仓库：`rustoys`，公开
- 技术栈：Tauri 2（Rust）+ Svelte 5（前端）
- 视觉风格：macOS 原生风（Apple HIG：毛玻璃侧边栏、系统字体、原生控件感）
- 特色需求：Clash Verge 式轻量模式（关窗销毁 WebView 释放内存，进程驻留菜单栏）

## 架构（方案 A：分层 Workspace + 静态工具注册表）

### 目录结构

```
rustoys/
├── crates/
│   ├── rustoys-core/          # 纯 Rust 工具逻辑，零 Tauri 依赖
│   │   ├── src/
│   │   │   ├── registry.rs    # Tool trait + 静态注册表
│   │   │   └── tools/         # 每个工具一个模块（json_format.rs、base64.rs …）
│   │   └── tests/             # 每个工具的单元测试
│   └── rustoys-app/           # Tauri 2 壳
│       └── src/
│           ├── commands.rs    # 统一入口：invoke_tool(tool_id, input, options)
│           ├── tray.rs        # 菜单栏图标 + 轻量模式窗口管理
│           └── main.rs
├── ui/                        # Svelte 5 前端
│   └── src/
│       ├── lib/components/    # 通用组件（双栏编辑器、选项面板等）
│       └── routes/tools/      # 每个工具一个页面
└── docs/
```

### 核心抽象

```rust
trait Tool {
    fn meta(&self) -> ToolMeta;   // id、名称、分类、图标
    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError>;
}
```

- 每个工具实现 `Tool` trait，编译期注册到静态注册表
- 前端按注册表元数据渲染工具列表与分类

### 数据流

前端工具页 → `invoke_tool(id, input, options)` 单一 Tauri command → 注册表分发到具体工具 → 返回 JSON 结果。

- 前端不写业务逻辑，只做展示和交互；业务逻辑只有 Rust 一份
- 实时转换（输入即转）由前端防抖后调用后端
- 大文件场景（图片压缩等）走文件路径传递，不经 JSON 序列化

### 被否决的备选方案

- 方案 B（单体 Tauri 命令）：30 个工具后难维护，逻辑无法脱离 Tauri 测试
- 方案 C（WASM/动态库插件系统）：MVP 阶段过度设计；待有真实需求再引入

## 工具清单（30 个）

| 分类 | 工具 |
|------|------|
| 转换器（5） | JSON ⇄ YAML、时间戳/日期转换、进制转换（2/8/10/16）、Cron 表达式解析、大小写/命名风格转换 |
| 编解码器（6） | HTML 实体、URL、Base64 文本、Base64 图片、GZip 压缩/解压、JWT 解析 |
| 格式化器（3） | JSON、SQL、XML |
| 生成器（5） | Hash（MD5/SHA1/SHA256/SHA512）+ 校验和、UUID（v4/v7）、Lorem Ipsum、密码生成、QR Code 生成 |
| 测试器（4） | 正则测试、JSONPath、XML/XSD 校验、Markdown 预览 |
| 文本工具（4） | 文本 Diff、文本统计分析、转义/反转义、行排序去重 |
| 图形工具（3） | PNG/JPEG 压缩、图片格式转换、颜色选择器与对比度检查 |

色盲模拟器放二期。所有工具均有成熟 Rust crate 支撑（serde_json、serde_yaml、base64、jsonwebtoken、regex、similar、image、oxipng、qrcode 等），不自研算法。

## 前端设计

- **主窗口**：左侧毛玻璃侧边栏（分类树 + 搜索），右侧工具区；⌘K 全局搜索
- **智能检测**：首页粘贴任意内容，自动识别类型（JSON/JWT/Base64/时间戳…）并推荐工具
- **工具页模板**：统一「选项区 + 输入/输出双栏」布局；30 个工具复用同一套组件，仅 Diff、颜色、图片类工具使用自定义布局

## 轻量模式（Clash Verge 式）

- 关闭主窗口 = 销毁 `WebviewWindow`（非隐藏），WebView 进程退出，内存约从 200MB 降至 20MB
- 进程驻留菜单栏（tray 图标），点击图标或全局快捷键重建窗口
- 设置项：「关闭窗口时保持后台驻留」开关；Dock 图标显隐（`ActivationPolicy::Accessory`）
- 窗口销毁前将当前工具与输入内容持久化到磁盘，重开时恢复

## 错误处理

- `rustoys-core` 用 thiserror 定义统一 `ToolError`：`InvalidInput`（附位置信息，如 JSON 出错行号）、`Internal`
- 前端约定：输入错误在输出栏内联红字显示，不弹窗；内部错误 toast 提示
- 所有工具入口返回 `Result`，绝不 panic

## 测试

- **核心**：`rustoys-core` 每个工具单元测试，覆盖正常/边界/非法输入三类用例；不依赖 Tauri，`cargo test` 秒级完成
- **前端**：Vitest 测组件逻辑（防抖、智能检测路由）
- **冒烟**：手动验证清单（窗口销毁重建、tray、全局快捷键）

## CI / 发布（GitHub Actions）

- PR：`cargo test` + `cargo clippy` + 前端 lint/test
- 发版：tag 触发，构建 universal binary（aarch64 + x86_64）DMG
- 暂不做签名公证；后续公开分发时再加 Apple Developer 签名

## 里程碑

1. **M1 骨架**：Tauri 2 + Svelte 5 跑通，Tool trait + 注册表 + JSON 格式化工具端到端
2. **M2 外壳**：侧边栏 + 搜索 + 工具页模板 + 轻量模式
3. **M3-M6 工具**：按分类分批实现 30 个工具（每批 5-8 个）
4. **M7 打磨**：智能检测、⌘K、CI 发布
