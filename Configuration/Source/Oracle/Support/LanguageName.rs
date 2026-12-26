//! # Oracle::Support::LanguageName: the language name a report carries
//!
//! ## Contract
//!
//! - `Fn(FilePath:&str) -> String`: the language name a report carries.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Support`; the parent module owns the shared contract.

/// The language name a report carries.
pub(crate) fn Fn(FilePath:&str) -> String {

	match Syntactic::TypeScript::SourceType::Fn::Fn(Path::new(FilePath)) {
		Some(Kind) if Kind.is_typescript() => "typescript".to_string(),

		_ => "javascript".to_string(),
	}
}

use std::path::Path;
