use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::DateTime;

pub struct JwtDecode;

fn decode_segment(segment: &str, part: &str) -> Result<serde_json::Value, ToolError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(segment.trim_end_matches('='))
        .map_err(|e| ToolError::InvalidInput(format!("{part} 不是合法的 Base64URL 编码：{e}")))?;
    serde_json::from_slice(&bytes)
        .map_err(|e| ToolError::InvalidInput(format!("{part} 不是合法的 JSON：{e}")))
}

impl Tool for JwtDecode {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "jwt-decode",
            name: "JWT 解析",
            category: Category::Codec,
            description: "解析 JWT 的 Header 与 Payload（不验证签名）",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        crate::registry::parse_options::<crate::registry::NoOptions>(input.options)?;
        let token = input.text.trim();
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(ToolError::InvalidInput("JWT 必须包含 3 个以点分隔的部分".into()));
        }
        let header = decode_segment(parts[0], "Header")?;
        let payload = decode_segment(parts[1], "Payload")?;

        let header_pretty = serde_json::to_string_pretty(&header)
            .map_err(|e| ToolError::Internal(format!("序列化 Header 失败：{e}")))?;
        let payload_pretty = serde_json::to_string_pretty(&payload)
            .map_err(|e| ToolError::Internal(format!("序列化 Payload 失败：{e}")))?;

        let mut out = format!("Header:\n{header_pretty}\n\nPayload:\n{payload_pretty}\n");

        if let Some(obj) = payload.as_object() {
            let claims: Vec<(&str, i64)> = ["iat", "nbf", "exp"]
                .iter()
                .filter_map(|key| obj.get(*key).and_then(|v| v.as_i64()).map(|v| (*key, v)))
                .collect();
            if !claims.is_empty() {
                out.push_str("\n时间声明:\n");
                for (key, v) in claims {
                    if let Some(dt) = DateTime::from_timestamp(v, 0) {
                        out.push_str(&format!("{key}: {} UTC\n", dt.format("%Y-%m-%d %H:%M:%S")));
                    }
                }
            }
        }

        if parts[2].is_empty() {
            out.push_str("\n签名: 空（未验证）");
        } else {
            out.push_str("\n签名: 已附带（未验证）");
        }

        Ok(ToolOutput { text: out })
    }
}
