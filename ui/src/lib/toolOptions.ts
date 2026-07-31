export interface CheckboxOption {
  type: "checkbox";
  key: string;
  label: string;
  default: boolean;
}

export type OptionSpec = CheckboxOption;

export const TOOL_OPTIONS: Record<string, OptionSpec[]> = {
  "json-format": [{ type: "checkbox", key: "minify", label: "压缩输出", default: false }],
};

export function defaultOptions(toolId: string): Record<string, boolean> {
  return Object.fromEntries((TOOL_OPTIONS[toolId] ?? []).map((s) => [s.key, s.default]));
}
