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
pub enum ModelFormat {
    /// Private container; only the magic prefix is known to this crate.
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

/// Magic prefix of the private container (`COGA`).
pub const COGARITH_MAGIC: [u8; 4] = *b"COGA";
/// Magic prefix of GGUF.
pub const GGUF_MAGIC: [u8; 4] = *b"GGUF";

/// Detect the format of `path`.
pub fn detect_format(path: impl AsRef<Path>) -> Result<ModelFormat, LoadError> {
    let path = path.as_ref();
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

    if read >= 4 {
        if magic[..4] == COGARITH_MAGIC {
            return Ok(ModelFormat::Cogarith);
        }
        if magic[..4] == GGUF_MAGIC {
            return Ok(ModelFormat::Gguf);
        }
    }

    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase());

    match extension.as_deref() {
        Some("safetensors") => Ok(ModelFormat::SafeTensors),
        Some("gguf") => Err(LoadError::malformed(
            ModelFormat::Gguf,
            "file is too short to contain the GGUF magic prefix",
        )),
        Some("cogarith") => Err(LoadError::malformed(
            ModelFormat::Cogarith,
            "file is too short to contain the container magic prefix",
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
    fn detects_cogarith_magic() {
        let path = write_temp("a.cogarith", b"COGA\x02\x00\x00\x00rest");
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
