//! # DeriveFactKeys::FactKeys::SHA256: hex SHA-256 of UTF-8 text
//!
//! ## Contract
//!
//! - `Fn(Text) -> String`: lowercase hex SHA-256 of the UTF-8 bytes of `Text`.
//!
//! ## Limits
//!
//! - Delegates to `Hosted::Digest::Bytes`; no local hash implementation.

/// Hex SHA-256 of UTF-8 text.
pub fn Fn(Text: &str) -> String { Hosted::Digest::Bytes::Fn(Text.as_bytes()) }
