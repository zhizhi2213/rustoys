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
