//! # StateAuthority::Support::Source::Sha256: lowercase SHA-256 hex digest of text

/// Lowercase SHA-256 hex digest of text.
pub(crate) fn Fn(Text: &str) -> String { Hosted::Digest::Bytes::Fn(Text.as_bytes()) }
