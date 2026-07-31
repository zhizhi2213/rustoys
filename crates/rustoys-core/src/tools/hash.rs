use crate::registry::{Category, Tool, ToolError, ToolInput, ToolMeta, ToolOutput};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

pub struct Hash;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    uppercase: bool,
}

fn hex(bytes: &[u8], upper: bool) -> String {
    let s: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    if upper { s.to_uppercase() } else { s }
}

impl Tool for Hash {
    fn meta(&self) -> ToolMeta {
        ToolMeta {
            id: "hash",
            name: "Hash 计算",
            category: Category::Generator,
            description: "计算文本的 MD5/SHA1/SHA256/SHA512 与 CRC32 校验和",
            requires_input: true,
        }
    }

    fn run(&self, input: ToolInput) -> Result<ToolOutput, ToolError> {
        let opts: Options = crate::registry::parse_options(input.options)?;
        if input.text.is_empty() {
            return Err(ToolError::InvalidInput("输入为空".into()));
        }
        let bytes = input.text.as_bytes();
        let crc = crc32fast::hash(bytes);
        let crc_hex = format!("{crc:08x}");
        let text = format!(
            "MD5: {}\nSHA1: {}\nSHA256: {}\nSHA512: {}\nCRC32: {}",
            hex(&Md5::digest(bytes), opts.uppercase),
            hex(&Sha1::digest(bytes), opts.uppercase),
            hex(&Sha256::digest(bytes), opts.uppercase),
            hex(&Sha512::digest(bytes), opts.uppercase),
            if opts.uppercase { crc_hex.to_uppercase() } else { crc_hex },
        );
        Ok(ToolOutput { text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(text: &str, options: serde_json::Value) -> Result<String, ToolError> {
        Hash.run(ToolInput { text: text.into(), options }).map(|o| o.text)
    }

    #[test]
    fn known_vectors_for_abc() {
        let out = run("abc", serde_json::Value::Null).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "MD5: 900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(lines[1], "SHA1: a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            lines[2],
            "SHA256: ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(lines[3], "SHA512: ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
        assert_eq!(lines[4], "CRC32: 352441c2");
    }

    #[test]
    fn uppercase_option() {
        let out = run("abc", json!({ "uppercase": true })).unwrap();
        assert!(out.contains("MD5: 900150983CD24FB0D6963F7D28E17F72"));
        assert!(out.contains("CRC32: 352441C2"));
    }

    #[test]
    fn empty_input_is_invalid() {
        assert!(matches!(run("", serde_json::Value::Null), Err(ToolError::InvalidInput(_))));
    }

    #[test]
    fn unknown_option_rejected() {
        assert!(matches!(
            run("abc", json!({ "bogus": true })),
            Err(ToolError::InvalidInput(_))
        ));
    }
}
