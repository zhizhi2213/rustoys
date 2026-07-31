import { describe, expect, it, vi } from "vitest";
import { CATEGORY_LABELS, debounce, filterTools, groupByCategory, type ToolMeta } from "./utils";

const tools: ToolMeta[] = [
  { id: "json-format", name: "JSON 格式化", category: "formatter", description: "格式化或压缩 JSON" },
  { id: "base64-text", name: "Base64 文本", category: "codec", description: "Base64 编解码" },
];

describe("filterTools", () => {
  it("returns all tools for empty query", () => {
    expect(filterTools(tools, "")).toEqual(tools);
  });
  it("matches by id substring case-insensitively", () => {
    expect(filterTools(tools, "JSON").map((t) => t.id)).toEqual(["json-format"]);
  });
  it("matches by name", () => {
    expect(filterTools(tools, "文本").map((t) => t.id)).toEqual(["base64-text"]);
  });
});

describe("groupByCategory", () => {
  it("groups tools in fixed category order", () => {
    const groups = groupByCategory(tools);
    expect(groups.map(([c]) => c)).toEqual(["codec", "formatter"]);
    expect(CATEGORY_LABELS["codec"]).toBe("编解码器");
  });
});

describe("debounce", () => {
  it("only fires once after the delay", () => {
    vi.useFakeTimers();
    const fn = vi.fn();
    const d = debounce(fn, 300);
    d();
    d();
    d();
    vi.advanceTimersByTime(299);
    expect(fn).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(fn).toHaveBeenCalledTimes(1);
    vi.useRealTimers();
  });
});
