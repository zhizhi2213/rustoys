use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use base64::Engine;
use qrcode::{EcLevel, QrCode};
use std::io::Cursor;

pub struct QrCodeGen;

#[derive(Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    level: String,
}

impl Default for Options {
    fn default() -> Self {
        Self { level: "M".into() }
    }
}

impl Tool for QrCodeGen {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "qrcode",
            name: "QR Code 生成",
            category: Category::Generator,
            description: "将文本生成二维码图片",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        if input.text.is_empty() {
            return Err(ToolError::InvalidInput("输入为空".into()));
        }
        let level = match opts.level.as_str() {
            "L" => EcLevel::L,
            "M" => EcLevel::M,
            "Q" => EcLevel::Q,
            "H" => EcLevel::H,
            other => {
                return Err(ToolError::InvalidInput(format!("未知容错级别: {other}")));
            }
        };
        let code = QrCode::with_error_correction_level(input.text.as_bytes(), level)
            .map_err(|e| ToolError::InvalidInput(format!("无法生成二维码（内容可能过长）: {e}")))?;
        let img = code.render::<image::Luma<u8>>().min_dimensions(240, 240).build();
        let mut buf = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
            .map_err(|e| ToolError::Internal(format!("PNG 编码失败: {e}")))?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&buf);
        Ok(ToolOutput { text: format!("data:image/png;base64,{b64}") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
        QrCodeGen.run(ToolInput { text: text.into(), options }).map(|o| o.text)
    }

    #[test]
    fn outputs_png_data_uri_with_decodable_base64() {
        let out = run("https://example.com", serde_json::Value::Null).unwrap();
        let b64 = out.strip_prefix("data:image/png;base64,").expect("应为 PNG data URI");
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn all_levels_accepted_unknown_rejected() {
        for lv in ["L", "M", "Q", "H"] {
            assert!(run("hi", json!({ "level": lv })).is_ok());
        }
        assert!(matches!(run("hi", json!({ "level": "X" })), Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn empty_input_is_invalid() {
        assert!(matches!(run("", serde_json::Value::Null), Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn oversized_input_is_invalid() {
        let big = "a".repeat(8000);
        assert!(matches!(run(&big, serde_json::Value::Null), Err(ToolError::InvalidInput(_))));
    }
}
