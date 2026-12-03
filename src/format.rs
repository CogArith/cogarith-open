//! Format detection.
//!
//! Detection reads at most eight bytes and never parses the body. A recognised
//! magic prefix wins; otherwise the file extension decides. A file whose
//! extension claims a format but whose magic is missing is reported as
//! [`LoadError::MalformedFile`] rather than "unknown", because the caller
//! clearly intended a specific format.

use std::{
    fmt,
    io::Read,
    path::{Path, PathBuf},
};

use crate::error::LoadError;

/// Container format of a model artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ModelFormat {
    /// Private container; this crate knows only the `.cogarith` extension.
    /// Recognition of the container's own magic happens in the injected adapter.
    Cogarith,
    /// GGUF, as used by llama.cpp and candle.
    Gguf,
    /// SafeTensors, as used by HuggingFace.
    SafeTensors,
}

impl ModelFormat {
    /// Short lowercase name, used in messages and CLI flags.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cogarith => "cogarith",
            Self::Gguf => "gguf",
            Self::SafeTensors => "safetensors",
        }
    }

    /// Parse a CLI-style format name.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "cogarith" => Some(Self::Cogarith),
            "gguf" => Some(Self::Gguf),
            "safetensors" => Some(Self::SafeTensors),
            _ => None,
        }
    }
}

impl fmt::Display for ModelFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// Magic prefix of GGUF.
///
/// 这是**公开格式**的魔数，写在这里不构成泄漏。
///
/// 私有容器的魔数**不在本 crate 中出现**（连常量都没有）：
/// 格式判定在插入的 [`crate::CogarithAdapter::probe`] 里完成，
/// 本 crate 只知道“有这么一种格式”。
pub const GGUF_MAGIC: [u8; 4] = *b"GGUF";

/// Detect the format of `path` from the **extension** and, for GGUF, its magic.
///
/// # 为什么不看私有容器的魔数
///
/// 看魔数就要在本 crate 里写下那个魔数。那是一条“如何快速识别 `.cogarith`”的
/// 公开规则——魔数不是密钥，但没必要主动公开。
///
/// 因此 `.cogarith` **只看扩展名**，不读一个字节；真假由插入的 adapter
/// 在 [`crate::CogarithAdapter::load_model`] 里完整校验。扩展名不对但内容确实是
/// 私有容器的情形，由 [`crate::Loader`] 调 adapter 的 `probe` 补救（见 `Loader::resolve_format`）。
///
/// 这个函数**不知道 adapter 是否存在**，因此不能做 probe。需要 probe 时用
/// [`crate::Loader::detect`]。
pub fn detect_format(path: impl AsRef<Path>) -> Result<ModelFormat, LoadError> {
    let path = path.as_ref();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase());

    // 快路径：不读任何字节。私有容器的完整校验在 adapter 里。
    if extension.as_deref() == Some("cogarith") {
        return Ok(ModelFormat::Cogarith);
    }

    // GGUF 有公开魔数，用它做“魔数优先于扩展名”的判定。
    let mut magic = [0u8; 8];
    let read = {
        let mut file = std::fs::File::open(path)?;
        let mut filled = 0usize;
        while filled < magic.len() {
            match file.read(&mut magic[filled..])? {
                0 => break,
                n => filled += n,
            }
        }
        filled
    };
    if read >= 4 && magic[..4] == GGUF_MAGIC {
        return Ok(ModelFormat::Gguf);
    }

    match extension.as_deref() {
        Some("safetensors") => Ok(ModelFormat::SafeTensors),
        Some("gguf") => Err(LoadError::malformed(
            ModelFormat::Gguf,
            "file is too short or lacks the GGUF magic prefix",
        )),
        _ => Err(LoadError::UnknownFormat {
            path: PathBuf::from(path),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "cogarith-open-format-{}-{}-{name}",
            std::process::id(),
            rand_suffix()
        ));
        let mut file = std::fs::File::create(&path).unwrap();
        file.write_all(bytes).unwrap();
        path
    }

    fn rand_suffix() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    }

    #[test]
    fn cogarith_is_detected_by_extension_without_reading_the_file() {
        // 不论内容是什么，.cogarith 扩展名直接判定为 Cogarith。
        // 本 crate 不读、也不知道私有容器的魔数；真假由 adapter 校验。
        let path = write_temp("a.cogarith", b"anything at all");
        assert_eq!(detect_format(&path).unwrap(), ModelFormat::Cogarith);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn detects_gguf_magic() {
        let path = write_temp("a.gguf", b"GGUF\x03\x00\x00\x00rest");
        assert_eq!(detect_format(&path).unwrap(), ModelFormat::Gguf);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn detects_safetensors_by_extension() {
        // SafeTensors has no magic; the first eight bytes are a header length.
        let path = write_temp("a.safetensors", &[0x10, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(detect_format(&path).unwrap(), ModelFormat::SafeTensors);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn magic_wins_over_extension() {
        let path = write_temp("mislabelled.safetensors", b"GGUF\x03\x00\x00\x00");
        assert_eq!(detect_format(&path).unwrap(), ModelFormat::Gguf);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn truncated_gguf_is_malformed_not_unknown() {
        let path = write_temp("truncated.gguf", b"GG");
        match detect_format(&path) {
            Err(LoadError::MalformedFile { format, .. }) => {
                assert_eq!(format, ModelFormat::Gguf)
            }
            other => panic!("expected MalformedFile, got {other:?}"),
        }
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn unknown_format_is_reported() {
        let path = write_temp("a.bin", b"not a model at all");
        assert!(matches!(
            detect_format(&path),
            Err(LoadError::UnknownFormat { .. })
        ));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn missing_file_is_an_io_error() {
        let path = std::env::temp_dir().join("cogarith-open-does-not-exist.gguf");
        assert!(matches!(detect_format(&path), Err(LoadError::Io(_))));
    }
}
