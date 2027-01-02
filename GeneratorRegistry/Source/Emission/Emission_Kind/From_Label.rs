//! # GeneratorRegistry::Emission::Emission_Kind::From_Label: From_Label of Emission_Kind
//!
//! ## Contract
//!
//! - `From_Label`: implementation leaf of `GeneratorRegistry::Emission::Emission_Kind::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Kind`; the parent owns the enum contract.

impl super::Enum {
	/// Parses the wire spelling of an exemption kind.
	pub fn From_Label(Text: &str) -> Option<Self> {
		match Text {
			"RefusalText" => Some(Self::RefusalText),

			"Path" => Some(Self::Path),

			"RowLookup" => Some(Self::RowLookup),

			"Report" => Some(Self::Report),

			"Config" => Some(Self::Config),

			"Doc" => Some(Self::Doc),

			"Test" => Some(Self::Test),

			"ShellTemplate" => Some(Self::ShellTemplate),

			"PrinterInternals" => Some(Self::PrinterInternals),

			_ => None,
		}
	}
}
