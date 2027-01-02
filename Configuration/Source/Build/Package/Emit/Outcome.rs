//! # Build::Package::Emit::Outcome::Struct: the result of emitting and writing one package manifest
//!
//! ## Contract
//!
//! - `Struct`: written manifest, uppercase SHA-256 of `BUILD.json`, uppercase
//!   SHA-256 of `SHA256SUMS.txt` and the number of checksum rows written.
//!
//! ## Limits
//!
//! - Data row only; `Write_Manifest::Fn` writes and builds it.

/// The result of emitting and writing one package manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
	/// The written manifest.
	pub Manifest: super::super::Schema::Package_Manifest,

	/// Uppercase SHA-256 of the written `BUILD.json` bytes.
	pub Manifest_SHA256: String,

	/// Uppercase SHA-256 of the written `SHA256SUMS.txt` bytes.
	pub Sums_SHA256: String,

	/// Number of checksum rows written.
	pub Sums_Entries: usize,
}

