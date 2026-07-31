use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::Deserialize;
use std::io::{Read, Write};

/// 解压结果上限，防止解压炸弹导致 OOM。
const MAX_DECOMPRESSED: u64 = 64 * 1024 * 1024;

pub struct Gzip;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    decompress: bool,
}

impl Tool for Gzip {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "gzip",
            name: "GZip 压缩/解压",
            category: Category::Codec,
            description: "文本 GZip 压缩（Base64 输出）与解压",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        let text = if opts.decompress {
            decompress(&input.text)?
        } else {
            compress(&input.text)?
        };
        Ok(ToolOutput { text })
    }
}

fn compress(text: &str) -> Result<String, ToolError> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(text.as_bytes())
        .map_err(|e| ToolError::Internal(format!("GZip 压缩写入失败: {e}")))?;
    let bytes = encoder
        .finish()
        .map_err(|e| ToolError::Internal(format!("GZip 压缩结束失败: {e}")))?;
    Ok(STANDARD.encode(bytes))
}

fn decompress(text: &str) -> Result<String, ToolError> {
    let cleaned: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let bytes = STANDARD
        .decode(&cleaned)
        .map_err(|_| ToolError::InvalidInput("输入不是合法的 Base64 编码".into()))?;
    let mut buf = Vec::new();
    GzDecoder::new(bytes.as_slice())
        .take(MAX_DECOMPRESSED + 1)
        .read_to_end(&mut buf)
        .map_err(|e| ToolError::InvalidInput(format!("GZip 解压失败: {e}")))?;
    if buf.len() as u64 > MAX_DECOMPRESSED {
        return Err(ToolError::InvalidInput("解压结果超过 64 MiB 上限".into()));
    }
    String::from_utf8(buf).map_err(|_| ToolError::InvalidInput("解压结果不是合法 UTF-8 文本".into()))
}
