use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use flate2::write::GzEncoder;
use flate2::Compression;
use rustoys_core::registry::{Tool, ToolError, ToolInput};
use rustoys_core::tools::gzip::Gzip;
use serde_json::json;
use std::io::Write;

fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
    Gzip.run(ToolInput { text: text.into(), options }).map(|o| o.text)
}

/// 用 flate2 + base64 生成已知的 GZip Base64 载荷。
fn gzip_base64(data: &[u8]) -> String {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    STANDARD.encode(encoder.finish().unwrap())
}

#[test]
fn compress_produces_gzip_base64() {
    let out = run("hello world", serde_json::Value::Null).unwrap();
    let bytes = STANDARD.decode(&out).unwrap();
    assert_eq!(&bytes[..2], &[0x1f, 0x8b], "输出应以 gzip 魔数开头");
}

#[test]
fn roundtrip_compress_then_decompress() {
    let original = "hello 你好，世界！GZip roundtrip.";
    let compressed = run(original, serde_json::Value::Null).unwrap();
    let restored = run(&compressed, json!({"decompress": true})).unwrap();
    assert_eq!(restored, original);
}

#[test]
fn decompress_known_payload() {
    let payload = gzip_base64(b"hello");
    let out = run(&payload, json!({"decompress": true})).unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn decompress_strips_whitespace() {
    let payload = gzip_base64(b"hello");
    let mid = payload.len() / 2;
    let noisy = format!("  {}\n {}\t\r\n", &payload[..mid], &payload[mid..]);
    let out = run(&noisy, json!({"decompress": true})).unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn decompress_invalid_base64_rejected() {
    let err = run("!!!", json!({"decompress": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn decompress_not_gzip_rejected() {
    let payload = STANDARD.encode(b"plain text");
    let err = run(&payload, json!({"decompress": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn decompress_non_utf8_rejected() {
    let payload = gzip_base64(&[0xff, 0xfe, 0x00]);
    let err = run(&payload, json!({"decompress": true})).unwrap_err();
    assert!(matches!(err, ToolError::InvalidInput(_)));
}

#[test]
fn decompression_bomb_rejected() {
    let payload = gzip_base64(&vec![b'0'; 80 * 1024 * 1024]);
    let err = run(&payload, json!({"decompress": true})).unwrap_err();
    match err {
        ToolError::InvalidInput(msg) => assert!(msg.contains("上限"), "错误消息应包含“上限”：{msg}"),
        other => panic!("期望 InvalidInput，实际为 {other:?}"),
    }
}
