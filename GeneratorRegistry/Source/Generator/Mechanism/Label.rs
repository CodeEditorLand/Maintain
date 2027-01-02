//! # GeneratorRegistry::Generator::Mechanism::Label: Label of Mechanism
//!
//! ## Contract
//!
//! - `Label`: implementation leaf of `GeneratorRegistry::Generator::Mechanism::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator::Mechanism`; the parent owns the enum contract.

impl super::Enum {
	/// The wire spelling of this mechanism.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Quote => "Quote",

			Self::Syntactic => "Syntactic",

			Self::Macro => "Macro",

			Self::TemplateExempt => "TemplateExempt",

			Self::Report => "Report",

			Self::Config => "Config",
		}
	}
}
