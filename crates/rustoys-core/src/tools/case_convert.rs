use crate::registry::{Category, NoOptions, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use heck::{
    ToKebabCase, ToLowerCamelCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase, ToUpperCamelCase,
};

pub struct CaseConvert;

impl Tool for CaseConvert {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "case-convert",
            name: "命名风格转换",
            category: Category::Converter,
            description: "camelCase/snake_case/kebab-case 等命名风格互转",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let _: NoOptions = crate::registry::parse_options(input.options)?;
        let s = input.text.trim();
        if s.is_empty() {
            return Err(ToolError::InvalidInput("输入为空".into()));
        }
        if s.to_snake_case().is_empty() {
            return Err(ToolError::InvalidInput("输入不含可转换的字母或数字".into()));
        }
        Ok(ToolOutput {
            text: format!(
                "camelCase: {}\nPascalCase: {}\nsnake_case: {}\nSCREAMING_SNAKE: {}\nkebab-case: {}\nTitle Case: {}",
                s.to_lower_camel_case(),
                s.to_upper_camel_case(),
                s.to_snake_case(),
                s.to_shouty_snake_case(),
                s.to_kebab_case(),
                s.to_title_case(),
            ),
        })
    }
}
