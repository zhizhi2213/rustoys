import { describe, expect, it, vi } from "vitest";
import { CATEGORY_LABELS, debounce, filterTools, formatTimestamp, groupByCategory, isImageOutput, type ToolMeta } from "./utils";

const tools: ToolMeta[] = [
  { id: "json-format", name: "JSON 格式化", category: "formatter", description: "格式化或压缩 JSON", requiresInput: true },
  { id: "base64-text", name: "Base64 文本", category: "codec", description: "Base64 编解码", requiresInput: true },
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

describe("isImageOutput", () => {
  it("detects image data URI", () => {
    expect(isImageOutput("data:image/png;base64,AAAA")).toBe(true);
  });
  it("rejects plain text and non-image URIs", () => {
    expect(isImageOutput("hello")).toBe(false);
    expect(isImageOutput("data:text/plain;base64,AAAA")).toBe(false);
  });
});
