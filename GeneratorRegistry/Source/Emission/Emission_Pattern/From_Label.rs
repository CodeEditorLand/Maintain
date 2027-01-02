//! # GeneratorRegistry::Emission::Emission_Pattern::From_Label: From_Label of Emission_Pattern
//!
//! ## Contract
//!
//! - `From_Label`: implementation leaf of `GeneratorRegistry::Emission::Emission_Pattern::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Pattern`; the parent owns the enum contract.

impl super::Enum {
	/// Parses the wire spelling of a pattern.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"Fmt" => Some(Self::Fmt),

			"PushStr" => Some(Self::PushStr),

			"Replace" => Some(Self::Replace),

			"Find" => Some(Self::Find),

			"Write" => Some(Self::Write),

			"Template" => Some(Self::Template),

			_ => None,
		}
	}
}
