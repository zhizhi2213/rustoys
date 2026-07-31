use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};

pub struct Lorem;

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    unit: String,
    count: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self { unit: "paragraphs".into(), count: 3 }
    }
}

/// 生成一个以大写开头、以句号结尾的句子（约 12 词）。
fn sentence() -> String {
    let raw = lipsum::lipsum_words(12);
    let trimmed = raw.trim_end_matches(|c: char| !c.is_alphanumeric());
    let mut chars = trimmed.chars();
    let capitalized = match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };
    format!("{capitalized}.")
}

fn paragraph() -> String {
    (0..4).map(|_| sentence()).collect::<Vec<_>>().join(" ")
}

impl Tool for Lorem {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "lorem",
            name: "Lorem Ipsum",
            category: Category::Generator,
            description: "生成 Lorem Ipsum 占位文本",
            requires_input: false,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let count = opts.count.clamp(1, 100) as usize;
        let text = match opts.unit.as_str() {
            "words" => lipsum::lipsum(count),
            "sentences" => (0..count).map(|_| sentence()).collect::<Vec<_>>().join(" "),
            "paragraphs" => (0..count).map(|_| paragraph()).collect::<Vec<_>>().join("\n\n"),
            other => {
                return Err(ToolError::InvalidInput(format!("未知单位: {other}")));
            }
        };
        Ok(ToolOutput { text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(options: serde_json::Value) -> Result<String, ToolError> {
        Lorem.run(ToolInput { text: String::new(), options }).map(|o| o.text)
    }

    #[test]
    fn default_three_paragraphs() {
        let out = run(serde_json::Value::Null).unwrap();
        assert_eq!(out.split("\n\n").count(), 3);
        assert!(out.ends_with('.'));
    }

    #[test]
    fn words_unit_returns_exact_word_count() {
        let out = run(json!({ "unit": "words", "count": 7 })).unwrap();
        assert_eq!(out.split_whitespace().count(), 7);
    }

    #[test]
    fn sentences_end_with_period_and_start_uppercase() {
        let out = run(json!({ "unit": "sentences", "count": 2 })).unwrap();
        assert!(out.ends_with('.'));
        assert!(out.chars().next().unwrap().is_uppercase());
    }

    #[test]
    fn count_clamped_and_unknown_unit_invalid() {
        let out = run(json!({ "unit": "paragraphs", "count": 0 })).unwrap();
        assert_eq!(out.split("\n\n").count(), 1);
        assert!(matches!(run(json!({ "unit": "pages" })), Err(ToolError::InvalidInput(_))));
    }
}
