//! # GeneratorRegistry::Generator::Language::Label: Label of Language
//!
//! ## Contract
//!
//! - `Label`: implementation leaf of `GeneratorRegistry::Generator::Language::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator::Language`; the parent owns the enum contract.

impl super::Enum {
	/// The wire spelling of this language.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Rust => "Rust",

			Self::TypeScript => "TypeScript",

			Self::Proto => "Proto",

			Self::Other => "Other",
		}
	}
}
