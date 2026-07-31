use crate::registry::{Category, NoOptions, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};

pub struct NumberBase;

fn parse(text: &str) -> Result<u128, ToolError> {
    let s = text.trim();
    if s.is_empty() {
        return Err(ToolError::InvalidInput("输入为空".into()));
    }
    let lower = s.to_ascii_lowercase();
    let (digits, radix) = if let Some(rest) = lower.strip_prefix("0x") {
        (rest, 16)
    } else if let Some(rest) = lower.strip_prefix("0o") {
        (rest, 8)
    } else if let Some(rest) = lower.strip_prefix("0b") {
        (rest, 2)
    } else {
        (lower.as_str(), 10)
    };
    u128::from_str_radix(digits, radix)
        .map_err(|e| ToolError::InvalidInput(format!("无法按 {radix} 进制解析：{e}")))
}

impl Tool for NumberBase {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "number-base",
            name: "进制转换",
            category: Category::Converter,
            description: "2/8/10/16 进制互转",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let _: NoOptions = crate::registry::parse_options(input.options)?;
        let n = parse(&input.text)?;
        Ok(ToolOutput {
            text: format!("十进制: {n}\n十六进制: {n:#X}\n八进制: {n:#o}\n二进制: {n:#b}"),
        })
    }
}
