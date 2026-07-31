# 时间戳实时工具条 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 在时间戳工具页顶部增加实时刷新的当前 Unix 时间戳工具条（秒/毫秒切换、暂停/继续、复制），纯前端实现，后端零改动。

**Architecture:** 新组件 `TimestampNow.svelte`（自治，`Date.now()` + `setInterval` 每秒 tick），由 `ToolPage.svelte` 在 `tool.id === "timestamp"` 时条件挂载。换算逻辑抽为 `utils.ts` 纯函数 `formatTimestamp`，Vitest 覆盖。

**Tech Stack:** Svelte 5 (runes: `$state`/`$derived`/`onDestroy`), TypeScript, Vitest。规格：`docs/superpowers/specs/2026-07-31-timestamp-now-design.md`。

---

## 文件结构

- `ui/src/lib/utils.ts` — 追加纯函数 `formatTimestamp(ms, unit)`（职责：毫秒时间戳 → 显示字符串）
- `ui/src/lib/utils.test.ts` — 追加 `formatTimestamp` 的 4 个用例
- `ui/src/lib/components/TimestampNow.svelte` — 新建，实时工具条（tick/暂停/复制/单位切换全部内聚于此）
- `ui/src/lib/components/ToolPage.svelte` — 仅加 import + 一处条件挂载

后端（crates/）不改。

---

### Task 1: formatTimestamp 纯函数

**Files:**
- Modify: `ui/src/lib/utils.ts`（文件末尾追加）
- Test: `ui/src/lib/utils.test.ts`（文件末尾追加）

- [ ] **Step 1: 写失败测试**

在 `ui/src/lib/utils.test.ts` 末尾追加（并把顶部 import 行的 `filterTools` 前加上 `formatTimestamp, `）：

```ts
describe("formatTimestamp", () => {
  it("floors to seconds in s mode", () => {
    expect(formatTimestamp(1753948800999, "s")).toBe("1753948800");
  });
  it("returns milliseconds verbatim in ms mode", () => {
    expect(formatTimestamp(1753948800999, "ms")).toBe("1753948800999");
  });
  it("handles zero", () => {
    expect(formatTimestamp(0, "s")).toBe("0");
  });
  it("floors negative values toward minus infinity", () => {
    expect(formatTimestamp(-1500, "s")).toBe("-2");
  });
});
```

import 行改为：

```ts
import { CATEGORY_LABELS, debounce, filterTools, formatTimestamp, groupByCategory, type ToolMeta } from "./utils";
```

- [ ] **Step 2: 确认失败**

Run: `cd /Users/zhao/Public/github/agent-workspace/rustoys/ui && npm test -- --run`
Expected: FAIL（`formatTimestamp` 未导出，模块解析报错）

- [ ] **Step 3: 最小实现**

在 `ui/src/lib/utils.ts` 末尾追加：

```ts
export function formatTimestamp(ms: number, unit: "s" | "ms"): string {
  return unit === "s" ? String(Math.floor(ms / 1000)) : String(ms);
}
```

- [ ] **Step 4: 确认通过**

Run: `cd /Users/zhao/Public/github/agent-workspace/rustoys/ui && npm test -- --run`
Expected: PASS，9 个测试（原 5 + 新 4）

- [ ] **Step 5: 提交**

```bash
git add ui/src/lib/utils.ts ui/src/lib/utils.test.ts
git commit -m "feat: add formatTimestamp helper for live timestamp bar"
```

---

### Task 2: TimestampNow 组件 + ToolPage 挂载

**Files:**
- Create: `ui/src/lib/components/TimestampNow.svelte`
- Modify: `ui/src/lib/components/ToolPage.svelte`

- [ ] **Step 1: 创建组件**

`ui/src/lib/components/TimestampNow.svelte` 完整内容：

```svelte
<script lang="ts">
  import { onDestroy } from "svelte";
  import { formatTimestamp } from "../utils";

  let now = $state(Date.now());
  let unit = $state<"s" | "ms">("s");
  let paused = $state(false);
  let copied = $state(false);

  const display = $derived(formatTimestamp(now, unit));

  let timer: ReturnType<typeof setInterval> | undefined = setInterval(tick, 1000);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  function tick() {
    now = Date.now();
  }

  function togglePause() {
    paused = !paused;
    if (paused) {
      clearInterval(timer);
      timer = undefined;
    } else {
      tick();
      timer = setInterval(tick, 1000);
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(display);
      copied = true;
      clearTimeout(copyTimer);
      copyTimer = setTimeout(() => (copied = false), 1500);
    } catch {
      // 本地环境剪贴板几乎不会失败，失败时静默忽略
    }
  }

  onDestroy(() => {
    clearInterval(timer);
    clearTimeout(copyTimer);
  });
</script>

<div class="now-bar">
  <span>当前时间戳:</span>
  <span class="value">{display}</span>
  <span class="units">
    <button class:active={unit === "s"} onclick={() => (unit = "s")}>秒</button>
    <button class:active={unit === "ms"} onclick={() => (unit = "ms")}>毫秒</button>
  </span>
  <button onclick={togglePause}>{paused ? "继续" : "暂停"}</button>
  <button onclick={copy}>{copied ? "已复制" : "复制"}</button>
</div>

<style>
  .now-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    font-size: 13px;
  }
  .value {
    font-family: ui-monospace, "SF Mono", monospace;
    min-width: 13ch;
  }
  button {
    font-size: 12px;
    padding: 2px 8px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: transparent;
    cursor: pointer;
  }
  .units {
    display: inline-flex;
  }
  .units button {
    border-radius: 0;
  }
  .units button:first-child {
    border-radius: 4px 0 0 4px;
    border-right: none;
  }
  .units button:last-child {
    border-radius: 0 4px 4px 0;
  }
  .units button.active {
    background: var(--border);
  }
</style>
```

说明：interval 在组件创建时直接启动（模块顶层 `setInterval`），`{#key tool.id}` 保证切换工具时组件销毁并触发 `onDestroy` 清理。

- [ ] **Step 2: ToolPage 挂载**

修改 `ui/src/lib/components/ToolPage.svelte`：

script 区 import 部分（第 6 行 `import { debounce... }` 之后）加：

```ts
  import TimestampNow from "./TimestampNow.svelte";
```

模板中 `</header>` 之后、`{#if specs.length > 0}` 之前插入：

```svelte
{#if tool.id === "timestamp"}
  <TimestampNow />
{/if}
```

- [ ] **Step 3: 验证**

Run: `cd /Users/zhao/Public/github/agent-workspace/rustoys/ui && npm test -- --run && npm run check && npm run build`
Expected: 测试 9 通过；svelte-check 0 errors 0 warnings；构建成功

- [ ] **Step 4: 提交**

```bash
git add ui/src/lib/components/TimestampNow.svelte ui/src/lib/components/ToolPage.svelte
git commit -m "feat: add live current timestamp bar to timestamp tool"
```

---

### Task 3: 冒烟验证

**Files:** 无代码改动（如冒烟发现问题则修复并单独提交）

- [ ] **Step 1: 启动**

Run: `cd /Users/zhao/Public/github/agent-workspace/rustoys && npm run tauri dev`

- [ ] **Step 2: 按规格清单人工验证**

1. 打开时间戳工具，工具条出现且数值每秒 +1（秒模式）
2. 切「毫秒」数值变 13 位且持续刷新；切回「秒」正常
3. 「暂停」冻结数值、按钮变「继续」；「继续」恢复刷新
4. 「复制」后剪贴板得到当前显示值，按钮短暂显示「已复制」
5. 切到其他工具再切回，工具条重新刷新（无泄漏、无控制台报错）
6. 转换区输入/输出行为与之前一致（回归）

- [ ] **Step 3: 如有修复，提交修复 commit；无问题则任务结束（不推送）**
