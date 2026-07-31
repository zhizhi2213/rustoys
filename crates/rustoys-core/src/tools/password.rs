use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use rand::Rng;

pub struct Password;

const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.<>?";

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    length: u32,
    count: u32,
    uppercase: bool,
    lowercase: bool,
    digits: bool,
    symbols: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { length: 16, count: 5, uppercase: true, lowercase: true, digits: true, symbols: true }
    }
}

impl Tool for Password {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "password",
            name: "密码生成",
            category: Category::Generator,
            description: "生成随机密码",
            requires_input: false,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let mut pool = String::new();
        if opts.uppercase {
            pool.push_str(UPPER);
        }
        if opts.lowercase {
            pool.push_str(LOWER);
        }
        if opts.digits {
            pool.push_str(DIGITS);
        }
        if opts.symbols {
            pool.push_str(SYMBOLS);
        }
        if pool.is_empty() {
            return Err(ToolError::InvalidInput("至少选择一种字符集".into()));
        }
        let chars: Vec<char> = pool.chars().collect();
        let length = opts.length.clamp(4, 128) as usize;
        let count = opts.count.clamp(1, 50);
        let mut rng = rand::rng();
        let lines: Vec<String> = (0..count)
            .map(|_| (0..length).map(|_| chars[rng.random_range(0..chars.len())]).collect())
            .collect();
        Ok(ToolOutput { text: lines.join("\n") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(options: serde_json::Value) -> Result<String, ToolError> {
        Password.run(ToolInput { text: String::new(), options }).map(|o| o.text)
    }

    #[test]
    fn default_five_passwords_of_length_16() {
        let out = run(serde_json::Value::Null).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 5);
        for l in lines {
            assert_eq!(l.chars().count(), 16);
        }
    }

    #[test]
    fn digits_only_pool_is_respected() {
        let out = run(json!({
            "uppercase": false, "lowercase": false, "symbols": false,
            "length": 32, "count": 3
        }))
        .unwrap();
        for l in out.lines() {
            assert!(l.chars().all(|c| c.is_ascii_digit()), "非数字字符: {l}");
        }
    }

    #[test]
    fn all_charsets_off_is_invalid() {
        let res = run(json!({
            "uppercase": false, "lowercase": false, "digits": false, "symbols": false
        }));
        assert!(matches!(res, Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn length_and_count_clamped() {
        let out = run(json!({ "length": 1, "count": 999 })).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 50);
        assert_eq!(lines[0].chars().count(), 4);
    }
}
