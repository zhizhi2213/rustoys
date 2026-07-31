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

fn reformat(text: &str, minify: bool) -> Result<String, ToolError> {
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(true);
    let mut writer = if minify {
        Writer::new(Vec::new())
    } else {
        Writer::new_with_indent(Vec::new(), b' ', 2)
    };
    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(event) => writer
                .write_event(event)
                .map_err(|e| ToolError::Internal(e.to_string()))?,
            Err(e) => {
                return Err(ToolError::InvalidInput(format!(
                    "{e}（字节位置 {}）",
                    reader.buffer_position()
                )))
            }
        }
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
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        Ok(ToolOutput { text: reformat(&input.text, opts.minify)? })
    }
}
