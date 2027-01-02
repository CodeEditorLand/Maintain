//! # GeneratorRegistry::Emission::Emission_Kind::Label: Label of Emission_Kind
//!
//! ## Contract
//!
//! - `Label`: implementation leaf of `GeneratorRegistry::Emission::Emission_Kind::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Kind`; the parent owns the enum contract.

impl super::Enum {
	/// The wire spelling of this exemption kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::RefusalText => "RefusalText",

			Self::Path => "Path",

			Self::RowLookup => "RowLookup",

			Self::Report => "Report",

			Self::Config => "Config",

			Self::Doc => "Doc",

			Self::Test => "Test",

			Self::ShellTemplate => "ShellTemplate",

			Self::PrinterInternals => "PrinterInternals",
		}
	}
}
