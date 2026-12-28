//! # Oracle::Support::LanguageOf: the source type a path's extension names
//!
//! ## Contract
//!
//! - `Fn(FilePath:&str) -> Result<SourceType, String>`: the source type a
//!   path's extension names, or a refusal.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Support`; the parent module owns the shared contract.

/// The source type a path's extension names, or a refusal.
pub(crate) fn Fn(FilePath:&str) -> Result<SourceType, String> {

	Syntactic::TypeScript::SourceType::Fn::Fn(Path::new(FilePath))
		.ok_or_else(|| format!("{}: unsupported extension", FilePath))
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::SourceType;
