//! # GeneratorRegistry::Generator::Mechanism::From_Label: From_Label of Mechanism
//!
//! ## Contract
//!
//! - `From_Label`: implementation leaf of `GeneratorRegistry::Generator::Mechanism::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator::Mechanism`; the parent owns the enum contract.

impl super::Enum {
	/// Parses the wire spelling of a mechanism.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"Quote" => Some(Self::Quote),

			"Syntactic" => Some(Self::Syntactic),

			"Macro" => Some(Self::Macro),

			"TemplateExempt" => Some(Self::TemplateExempt),

			"Report" => Some(Self::Report),

			"Config" => Some(Self::Config),

			_ => None,
		}
	}
}
