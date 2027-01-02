//! # GeneratorRegistry::Emission::Emission_Pattern::Label: Label of Emission_Pattern
//!
//! ## Contract
//!
//! - `Label`: implementation leaf of `GeneratorRegistry::Emission::Emission_Pattern::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Pattern`; the parent owns the enum contract.

impl super::Enum {
	/// The wire spelling of this pattern.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Fmt => "Fmt",

			Self::PushStr => "PushStr",

			Self::Replace => "Replace",

			Self::Find => "Find",

			Self::Write => "Write",

			Self::Template => "Template",
		}
	}
}
