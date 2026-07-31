export interface CheckboxOption {
  type: "checkbox";
  key: string;
  label: string;
  default: boolean;
}

export type OptionSpec = CheckboxOption;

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
};

export function defaultOptions(toolId: string): Record<string, boolean> {
  return Object.fromEntries((TOOL_OPTIONS[toolId] ?? []).map((s) => [s.key, s.default]));
}
