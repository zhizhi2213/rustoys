export interface ToolMeta {
  id: string;
  name: string;
  category: string;
  description: string;
  requiresInput: boolean;
}

export function debounce<T extends (...args: never[]) => void>(
  fn: T,
  delay: number,
): (...args: Parameters<T>) => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  return (...args) => {
    clearTimeout(timer);
    timer = setTimeout(() => fn(...args), delay);
  };
}

export function filterTools(tools: ToolMeta[], query: string): ToolMeta[] {
  const q = query.trim().toLowerCase();
  if (!q) return tools;
  return tools.filter(
    (t) =>
      t.name.toLowerCase().includes(q) ||
      t.id.toLowerCase().includes(q) ||
      t.description.toLowerCase().includes(q),
  );
}

export const CATEGORY_LABELS: Record<string, string> = {
  converter: "转换器",
  codec: "编解码器",
  formatter: "格式化器",
  generator: "生成器",
  tester: "测试器",
  text: "文本工具",
  graphic: "图形工具",
};

export function groupByCategory(tools: ToolMeta[]): [string, ToolMeta[]][] {
  const order = Object.keys(CATEGORY_LABELS);
  const groups = new Map<string, ToolMeta[]>();
  for (const t of tools) {
    const list = groups.get(t.category) ?? [];
    list.push(t);
    groups.set(t.category, list);
  }
  return order.filter((c) => groups.has(c)).map((c) => [c, groups.get(c)!]);
}

export function formatTimestamp(ms: number, unit: "s" | "ms"): string {
  return unit === "s" ? String(Math.floor(ms / 1000)) : String(ms);
}

export function isImageOutput(text: string): boolean {
  return text.startsWith("data:image/");
}
