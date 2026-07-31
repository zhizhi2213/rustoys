# 时间戳工具增强：实时当前时间戳 设计文档

日期：2026-07-31
状态：已获用户批准（方案 A：纯前端组件）
参考：https://tool.lu/timestamp

## 背景与目标

时间戳转换工具（`timestamp`）目前只有"输入 → 转换输出"单向流程。参考 tool.lu/timestamp，
增加一个实时显示当前 Unix 时间戳的工具条，支持秒/毫秒单位切换、暂停/继续、复制。

范围界定（用户已确认）：
- 单位切换只作用于当前时间戳显示；转换区保持现有自动识别（按位数判断秒/毫秒），输出继续同时列出秒和毫秒。
- 交互 = 每秒刷新 + 暂停/继续 + 复制 + 秒/毫秒切换。不做"填入输入框"按钮。

## 方案选择

- **A（选定）纯前端组件**：`Date.now()` 本地 tick，零 IPC、零后端改动，时钟与后端同机一致。
- B 后端每秒 invoke 拉取：每秒一次 IPC 纯浪费，无收益，否决。
- C 扩展 toolOptions.ts 声明式框架加 "liveNow" 控件类型：仅一个工具需要，过度抽象（YAGNI），否决。

## 组件与集成

- 新建 `ui/src/lib/components/TimestampNow.svelte`，无 props、完全自治。
- `ui/src/lib/components/ToolPage.svelte` 在 header 与选项区之间加：
  `{#if tool.id === "timestamp"}<TimestampNow />{/if}`
- 后端（crates/）零改动。

## UI 布局

单行工具条：

```
当前时间戳: 1753948800  [秒|毫秒]  [暂停]  [复制]
```

- 数值使用等宽字体（与 textarea 相同的 `ui-monospace` 栈）。
- 单位切换为两个分段按钮，高亮当前选中，默认「秒」。
- 「暂停」点击后文案变「继续」；「复制」点击后短暂显示「已复制」（约 1.5 秒后还原）。
- 样式沿用现有 CSS 变量（`--border` 等），与 `.options` 区字号一致（13px）。

## 行为

- `setInterval` 每 1000ms 更新 `now = Date.now()`。
- 显示值：秒模式 `Math.floor(now / 1000)`，毫秒模式 `now`。
- 暂停 = 清除 interval，数值冻结；继续 = 重建 interval 并立即刷新一次。
- 切换单位不影响运行/暂停状态，只改显示换算。
- 复制：`navigator.clipboard.writeText(当前显示值)`；失败静默忽略（本地 Tauri 环境几乎不发生）。
- `onDestroy` 清理 interval（切换工具时 `{#key tool.id}` 令组件销毁重建）。

## 测试

- 换算逻辑抽为纯函数放 `ui/src/lib/utils.ts`：
  `formatTimestamp(ms: number, unit: "s" | "ms"): string`
- Vitest 用例（`utils.test.ts`）：秒向下取整、毫秒原样、0、负值（1970 前）向下取整。
- 组件交互（tick/暂停/复制/单位切换）不写自动化测试，靠 `npm run tauri dev` 冒烟验证。

## 验证清单（冒烟）

1. 打开时间戳工具，工具条出现且数值每秒 +1（秒模式）。
2. 切「毫秒」后数值变 13 位且持续刷新；切回「秒」正常。
3. 「暂停」冻结数值、按钮变「继续」；「继续」恢复刷新。
4. 「复制」后系统剪贴板得到当前显示值，按钮短暂显示「已复制」。
5. 切换到其他工具再切回，工具条重新开始刷新（无泄漏、无报错）。
6. 转换区输入/输出行为与之前完全一致（回归）。
