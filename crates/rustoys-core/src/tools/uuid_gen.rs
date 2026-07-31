use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use uuid::Uuid;

pub struct UuidGen;

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    version: String,
    count: u32,
    uppercase: bool,
    no_hyphens: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { version: "v4".into(), count: 5, uppercase: false, no_hyphens: false }
    }
}

impl Tool for UuidGen {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "uuid",
            name: "UUID 生成",
            category: Category::Generator,
            description: "生成 UUID v4 / v7",
            requires_input: false,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let count = opts.count.clamp(1, 100);
        let make = match opts.version.as_str() {
            "v4" => Uuid::new_v4 as fn() -> Uuid,
            "v7" => Uuid::now_v7 as fn() -> Uuid,
            other => {
                return Err(ToolError::InvalidInput(format!("未知 UUID 版本: {other}")));
            }
        };
        let lines: Vec<String> = (0..count)
            .map(|_| {
                let u = make();
                let s = if opts.no_hyphens {
                    u.simple().to_string()
                } else {
                    u.hyphenated().to_string()
                };
                if opts.uppercase { s.to_uppercase() } else { s }
            })
            .collect();
        Ok(ToolOutput { text: lines.join("\n") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(options: serde_json::Value) -> Result<String, ToolError> {
        UuidGen.run(ToolInput { text: String::new(), options }).map(|o| o.text)
    }

    #[test]
    fn default_generates_five_hyphenated_v4() {
        let out = run(serde_json::Value::Null).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 5);
        for l in lines {
            assert_eq!(l.len(), 36);
            assert_eq!(l.chars().nth(14), Some('4'));
        }
    }

    #[test]
    fn v7_no_hyphens_uppercase() {
        let out = run(json!({ "version": "v7", "count": 2, "noHyphens": true, "uppercase": true }))
            .unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 2);
        for l in lines {
            assert_eq!(l.len(), 32);
            assert_eq!(l.to_uppercase(), *l);
            assert_eq!(l.chars().nth(12), Some('7'));
        }
    }

    #[test]
    fn count_is_clamped() {
        let out = run(json!({ "count": 1000 })).unwrap();
        assert_eq!(out.lines().count(), 100);
        let out = run(json!({ "count": 0 })).unwrap();
        assert_eq!(out.lines().count(), 1);
    }

    #[test]
    fn unknown_version_is_invalid() {
        assert!(matches!(run(json!({ "version": "v9" })), Err(ToolError::InvalidInput(_))));
    }
}
