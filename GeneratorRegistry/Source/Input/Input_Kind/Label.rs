//! # GeneratorRegistry::Input::Input_Kind::Label: Label of Input_Kind
//!
//! ## Contract
//!
//! - `Label`: implementation leaf of `GeneratorRegistry::Input::Input_Kind::Enum`.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Input::Input_Kind`; the parent owns the enum contract.

impl super::Enum {
	/// The wire spelling of this input kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::File => "file",

			Self::Owner => "owner",

			Self::Digest => "digest",
		}
	}
}
