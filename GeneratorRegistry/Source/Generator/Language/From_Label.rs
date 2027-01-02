//! # GeneratorRegistry::Generator::Language::From_Label: From_Label of Language
//!
//! ## Contract
//!
//! - `From_Label`: implementation leaf of `GeneratorRegistry::Generator::Language::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator::Language`; the parent owns the enum contract.

impl super::Enum {
	/// Parses the wire spelling of a language.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"Rust" => Some(Self::Rust),

			"TypeScript" => Some(Self::TypeScript),

			"Proto" => Some(Self::Proto),

			"Other" => Some(Self::Other),

			_ => None,
		}
	}
}
