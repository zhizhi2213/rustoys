use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use quick_xml::events::Event;
use quick_xml::{Reader, Writer};
use serde::Deserialize;

pub struct XmlFormat;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Options {
    minify: bool,
}

/// 最大允许的标签嵌套深度，超过则拒绝格式化（pretty 缩进随深度线性增长，
/// 深嵌套会导致输出体积 O(n²) 膨胀）。
const MAX_NESTING_DEPTH: usize = 500;

fn reformat(text: &str, minify: bool) -> Result<String, ToolError> {
    let mut reader = Reader::from_str(text);
    let mut writer = if minify {
        Writer::new(Vec::new())
    } else {
        Writer::new_with_indent(Vec::new(), b' ', 2)
    };
    let mut depth: usize = 0;
    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            // 跳过纯空白文本（标签间的缩进/换行），实体前后的文本片段原样保留
            Ok(Event::Text(t)) if t.iter().all(|b| b.is_ascii_whitespace()) => {}
            Ok(event) => {
                match event {
                    Event::Start(_) => {
                        depth += 1;
                        if depth > MAX_NESTING_DEPTH {
                            return Err(ToolError::InvalidInput(format!(
                                "嵌套过深（超过 {MAX_NESTING_DEPTH} 层），无法格式化"
                            )));
                        }
                    }
                    Event::End(_) => depth = depth.saturating_sub(1),
                    _ => {}
                }
                writer
                    .write_event(event)
                    .map_err(|e| ToolError::Internal(e.to_string()))?;
            }
            Err(e) => {
                return Err(ToolError::InvalidInput(format!(
                    "{e}（字节位置 {}）",
                    reader.buffer_position()
                )))
            }
        }
    }
    if depth > 0 {
        return Err(ToolError::InvalidInput(format!(
            "存在未闭合的标签（{depth} 个）"
        )));
    }
    String::from_utf8(writer.into_inner()).map_err(|e| ToolError::Internal(e.to_string()))
}

impl Tool for XmlFormat {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "xml-format",
            name: "XML 格式化",
            category: Category::Formatter,
            description: "格式化或压缩 XML",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        Ok(ToolOutput { text: reformat(&input.text, opts.minify)? })
    }
}
