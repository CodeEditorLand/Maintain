//! # Derive::Editor::Extract::Type::Fingerprint: Hex SHA-256 of the exact bytes that were parsed.
//!
//! ## Contract
//!
//! - `Fn`: Hex SHA-256 of the exact bytes that were parsed.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the
//!   shared contract.

/// Hex SHA-256 of the exact bytes that were parsed.
pub(crate) fn Fn(Text:&str) -> String {

	use sha2::{Digest, Sha256};

	Hosted::Hex::Fn(&Sha256::digest(Text.as_bytes()))
}
